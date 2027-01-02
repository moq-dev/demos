use std::collections::{HashMap, HashSet};
use std::pin::Pin;

use demos_follower::{self as core, Action, Event, Reason};
use futures_util::{
	StreamExt,
	future::{AbortHandle, abortable},
	stream::FuturesUnordered,
};
use moq_net::{
	Identity, Path,
	announce::Event as Announcement,
	broadcast,
	origin::{self, Following},
};
use slab::Slab;
use tokio::{sync::oneshot, task::JoinSet};

/// Default upper bound on simultaneously tracked paths (active + waiting + finished)
/// when `max_viewers` is `None` (crowd-controlled games).
const DEFAULT_MAX_PATHS: usize = 1024;

/// Minimum upper bound on tracked paths when `max_viewers` is `Some(_)`, leaving room
/// for waiting viewers and finished watches without unbounded growth under a flood.
const MIN_BOUNDED_PATHS: usize = 256;

fn default_max_paths(max_viewers: Option<usize>) -> usize {
	match max_viewers {
		Some(max) => max.saturating_mul(4).max(MIN_BOUNDED_PATHS),
		None => DEFAULT_MAX_PATHS,
	}
}

/// One publishing run. `id` is the whole path relative to the follower origin.
/// Scope it to one agent to get a pilot ID. Never expose `identity` in status.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Viewer {
	pub id: String,
	pub identity: Identity,
}

/// A takeover is not proof the old publisher disconnected. Release crowd input in
/// either case, but let an exclusive lease time out on takeover. This requires
/// continuous announcements (moq-lite-07). Older peers can report a takeover
/// as a disconnect followed by a fresh announcement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Departure {
	Disconnected,
	Replaced,
}

/// Demo-specific track decoding and cleanup. A read can be cancelled at any await.
pub trait ViewerHandler: Clone + Send + Sync + 'static {
	fn accepts(&self, _path: &Path) -> bool {
		true
	}

	/// Returning frees the viewer's slot. It is not read again until another publisher takes
	/// over the path or the path is announced afresh.
	fn read(&self, viewer: &Viewer, broadcast: broadcast::Consumer) -> impl Future<Output = anyhow::Result<()>> + Send;

	/// Called exactly once for each viewer whose [`read`](Self::read) was entered, after that
	/// read stopped and before the next one at this path starts. Waiting here
	/// blocks neither the announcements nor other slots, but keeps this viewer's slot taken.
	fn left(&self, viewer: Viewer, reason: Departure) -> impl Future<Output = ()> + Send;
}

/// Follow announced paths, including changes of publisher beneath a continuous announcement.
///
/// Tracked path state (active readers, waiting queue entries, and finished-path takeover watches)
/// is strictly bounded to `1024` paths when `max_viewers` is `None`, or
/// `max(256, 4 * max_viewers)` when `Some(_)`. At the cap, the oldest finished-path watch is
/// evicted first so idle publications cannot lock out active viewers; if every tracked entry is
/// active or waiting, excess announcements are rejected in O(1) and recovered round-robin from
/// the origin once capacity frees or an active slot opens with finished watches to reclaim.
#[derive(Default)]
pub struct ViewerFollower {
	/// Maximum concurrent viewer reads. Admitted excess viewers wait first come first served;
	/// `None` allows reads up to the bounded tracked-path cap (`1024`), as for crowd-controlled
	/// games.
	pub max_viewers: Option<usize>,
}

#[cfg_attr(not(test), allow(dead_code, reason = "overflowed is inspected by viewer unit tests"))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Counts {
	ids: usize,
	bindings: usize,
	watches: usize,
	tracked: usize,
	waiting: usize,
	finished: usize,
	overflowed: bool,
}

impl ViewerFollower {
	pub async fn run(&self, origin: &origin::Consumer, handler: impl ViewerHandler) -> anyhow::Result<()> {
		self.run_with_max_paths(default_max_paths(self.max_viewers), origin, handler, |_| {})
			.await
	}

	async fn run_with_max_paths(
		&self,
		max_paths: usize,
		origin: &origin::Consumer,
		handler: impl ViewerHandler,
		mut observe: impl FnMut(Counts),
	) -> anyhow::Result<()> {
		let mut announced = origin.announced();
		let mut watches = FuturesUnordered::new();
		let mut runner = Runner {
			origin,
			handler,
			max_paths,
			scheduler: core::new(self.max_viewers, max_paths),
			tasks: JoinSet::new(),
			// A handle is stable through cleanup, including while a path is absent.
			ids: HashMap::new(),
			bindings: Slab::new(),
			sweep: Sweep::Idle { cursor: None },
		};

		let error: anyhow::Error = loop {
			let step_result: anyhow::Result<()> = tokio::select! {
				// Reap aborted/completed watches first so `watches.len() <= max_paths` holds
				// before any finished task can push a new watch, free finished tasks next,
				// drain live announcements before rescanning (coalescing burst withdrawals),
				// and run bounded overflow recovery once live events are drained.
				biased;
				Some(watched) = watches.next() => {
					// Aborted futures can outlive the binding and even its recycled ID.
					let Ok((id, available)) = watched else { continue };
					runner.bindings[id].watch = None;
					runner.apply_existing(id, Event::WatchChanged(available)).map(|_| ())
				},
				Some(ended) = runner.tasks.join_next() => match ended {
					Ok((path, following)) => {
						let id = runner.ids[&path];
						runner.bindings[id].cancel = None;
						match runner.apply_existing(id, Event::TaskEnded) {
							Ok(true) => {
								// Only a path's own follow handle sees a takeover beneath
								// a continuous announcement. No task per finished path.
								let (watch, abort) = abortable(changed(id, following));
								runner.bindings[id].watch = Some(abort);
								watches.push(watch);
								Ok(())
							}
							Ok(false) => Ok(()),
							Err(err) => Err(err),
						}
					}
					Err(err) => Err(err.into()),
				},
				announcement = announced.next() => {
					let (path, event) = match announcement {
						Some(Announcement::Present(a)) => (a.prefix, Event::Present),
						Some(Announcement::Absent(a)) => (a.prefix, Event::Absent),
						Some(_) => continue,
						None => break anyhow::anyhow!("viewer origin closed"),
					};
					if !runner.handler.accepts(&path) {
						continue;
					}
					match runner.ids.get(&path).copied() {
						Some(id) => runner.apply_existing(id, event).map(|_| ()),
						None if matches!(event, Event::Absent) => Ok(()),
						None => runner.apply_announced_new(path, event).map(|_| ()),
					}
				},
				// Recover live paths that arrived while tracked capacity was full.
				// Creating the replacement cursor before dropping the old one keeps
				// upstream origin interest continuously held and lets `reconcile` catch
				// any concurrent announcement that landed before or during the snapshot.
				() = std::future::ready(()), if core::needs_rescan(&runner.scheduler) => {
					core::clear_overflow(&mut runner.scheduler);
					let mut fresh = origin.announced();
					let result = runner.reconcile(&mut fresh, &mut announced);
					announced = fresh;
					result
				}
			};

			if let Err(err) = step_result {
				break err;
			}
			if let Err(err) = runner.admit_ready() {
				break err;
			}

			let counts = Counts {
				ids: runner.ids.len(),
				bindings: runner.bindings.len(),
				watches: watches.len(),
				tracked: core::tracked(&runner.scheduler),
				waiting: core::waiting(&runner.scheduler),
				finished: core::finished(&runner.scheduler),
				overflowed: core::overflowed(&runner.scheduler),
			};
			debug_assert_eq!(counts.ids, counts.bindings);
			debug_assert_eq!(counts.ids, counts.tracked);
			debug_assert!(counts.ids <= max_paths);
			debug_assert!(counts.waiting <= max_paths);
			debug_assert!(counts.finished <= max_paths);
			debug_assert!(counts.finished <= counts.watches);
			debug_assert!(counts.watches <= max_paths);
			observe(counts);
		};

		while let Some(end) = core::drain(&mut runner.scheduler) {
			runner.bindings.remove(end.path).stop(end.action);
		}
		// Finish every remaining task's `left()` cleanup even if one task panicked.
		let mut join_err = None;
		while let Some(ended) = runner.tasks.join_next().await {
			if let Err(err) = ended
				&& join_err.is_none()
			{
				join_err = Some(err);
			}
		}
		if let Some(err) = join_err {
			tracing::warn!(%err, "viewer task panicked during shutdown");
		}
		Err(error)
	}
}

/// Progress of the current overflow recovery sweep across the origin's sorted live paths.
/// Each overflow triggers at most one full cyclic pass starting strictly after `cursor`,
/// preventing both alphabetical starvation and infinite re-read loops on instant-failing paths.
enum Sweep {
	/// No sweep pending; `cursor` remembers where the last sweep stopped for fair resumption.
	Idle { cursor: Option<Path> },
	/// Phase 1: visit `(cursor, +∞)`, then wrap to `(-∞, end]` if `wrap_until` is `Some(end)`.
	BeforeWrap {
		cursor: Option<Path>,
		wrap_until: Option<Path>,
	},
	/// Phase 2 (already wrapped): visit `(cursor, end]`, then finish.
	AfterWrap { cursor: Option<Path>, end: Path },
}

impl Sweep {
	fn cursor(&self) -> Option<Path> {
		match self {
			Self::Idle { cursor } | Self::BeforeWrap { cursor, .. } | Self::AfterWrap { cursor, .. } => cursor.clone(),
		}
	}
}

struct Runner<'a, H> {
	origin: &'a origin::Consumer,
	handler: H,
	max_paths: usize,
	scheduler: core::Scheduler,
	tasks: JoinSet<(Path, Following)>,
	ids: HashMap<Path, usize>,
	bindings: Slab<Binding>,
	sweep: Sweep,
}

impl<H: ViewerHandler> Runner<'_, H> {
	/// Apply an event to a path already tracked in `ids` and `bindings`.
	/// Returns `true` when the caller should spawn a finished-path watch.
	fn apply_existing(&mut self, id: usize, event: Event) -> anyhow::Result<bool> {
		let effects = core::step(&mut self.scheduler, id, event);
		let mut start_watch = false;
		match effects.action {
			Action::StartRead => self.start_or_cleanup(id)?,
			Action::StartWatch => start_watch = true,
			Action::DrainAll => return Err(anyhow::anyhow!("viewer ticket space exhausted")),
			action => self.bindings[id].stop(action),
		}
		if effects.forget {
			self.ids.remove(&self.bindings.remove(id).path);
		}
		Ok(start_watch)
	}

	/// Apply a live `Announcement::Present` for an untracked path.
	/// On O(1) overflow rejection, arms a full cyclic sweep from the current cursor so the
	/// rejected path is guaranteed to be visited even if it sorts before `cursor`.
	fn apply_announced_new(&mut self, path: Path, event: Event) -> anyhow::Result<Option<usize>> {
		let admitted = self.apply_new(path, event)?;
		if admitted.is_none() && core::overflowed(&self.scheduler) {
			let cursor = self.sweep.cursor();
			self.sweep = Sweep::BeforeWrap {
				wrap_until: cursor.clone(),
				cursor,
			};
		}
		Ok(admitted)
	}

	/// Apply `Present` or `Rebind` for a path known not to be in `self.ids`.
	/// Rejects in O(1) without BTreeMap lookups or allocations when full with no
	/// finished watches to evict; otherwise evicts the oldest finished watch if full.
	fn apply_new(&mut self, path: Path, event: Event) -> anyhow::Result<Option<usize>> {
		let was_overflowed = core::overflowed(&self.scheduler);
		if core::reject_if_full(&mut self.scheduler) {
			if !was_overflowed {
				tracing::warn!(
					max_paths = self.max_paths,
					"viewer path cap reached; deferring excess announcements until capacity frees"
				);
			}
			return Ok(None);
		}
		if let Some(evicted) = core::evict_if_full(&mut self.scheduler) {
			let mut binding = self.bindings.remove(evicted.path);
			self.ids.remove(&binding.path);
			binding.stop(Action::AbortWatch);
		}
		let id = self.bindings.vacant_key();
		let effects = core::step(&mut self.scheduler, id, event);
		if matches!(effects.action, Action::DrainAll) {
			return Err(anyhow::anyhow!("viewer ticket space exhausted"));
		}
		if effects.forget {
			return Ok(None);
		}
		let inserted = self.bindings.insert(Binding {
			path: path.clone(),
			cancel: None,
			watch: None,
		});
		debug_assert_eq!(inserted, id);
		self.ids.insert(path, id);
		Ok(Some(id))
	}

	/// Drain a freshly created announcement cursor to reconcile absent tracked paths
	/// and advance the bounded cyclic recovery sweep with `O(max_paths)` memory.
	/// `previous` stays registered throughout the snapshot drain so any concurrent
	/// arrival landing before or during the snapshot is observed afterwards.
	fn reconcile(
		&mut self,
		announced: &mut moq_net::announce::Consumer,
		previous: &mut moq_net::announce::Consumer,
	) -> anyhow::Result<()> {
		let (mut cursor, wrap_until, after_wrap_end) = match &self.sweep {
			Sweep::BeforeWrap { cursor, wrap_until } => (cursor.clone(), wrap_until.clone(), None),
			Sweep::AfterWrap { cursor, end } => (cursor.clone(), None, Some(end.clone())),
			Sweep::Idle { cursor } => (cursor.clone(), cursor.clone(), None),
		};

		let mut seen = HashSet::<usize>::with_capacity(self.bindings.len());
		let mut phase1 = Vec::<Path>::new();
		let mut phase2 = Vec::<Path>::new();
		let mut more_phase1 = false;
		let mut more_phase2 = false;

		while let Some(announcement) = announced.try_next() {
			match announcement {
				Announcement::Present(a) => {
					if !self.handler.accepts(&a.prefix) {
						continue;
					}
					if let Some(id) = self.ids.get(&a.prefix).copied() {
						seen.insert(id);
						let start_watch = self.apply_existing(id, Event::Rebind)?;
						debug_assert!(!start_watch);
					} else if let Some(end) = &after_wrap_end {
						if cursor.as_ref().is_none_or(|c| a.prefix > *c) && a.prefix <= *end {
							if phase1.len() < self.max_paths {
								if !phase1.contains(&a.prefix) {
									phase1.push(a.prefix);
								}
							} else {
								more_phase1 = true;
							}
						}
					} else if cursor.as_ref().is_none_or(|c| a.prefix > *c) {
						if phase1.len() < self.max_paths {
							if !phase1.contains(&a.prefix) {
								phase1.push(a.prefix);
							}
						} else {
							more_phase1 = true;
						}
					} else if wrap_until.as_ref().is_some_and(|end| a.prefix <= *end) {
						if phase2.len() < self.max_paths {
							if !phase2.contains(&a.prefix) {
								phase2.push(a.prefix);
							}
						} else {
							more_phase2 = true;
						}
					}
				}
				Announcement::Absent(a) => {
					if !self.handler.accepts(&a.prefix) {
						continue;
					}
					if let Some(id) = self.ids.get(&a.prefix).copied() {
						seen.remove(&id);
						let start_watch = self.apply_existing(id, Event::Absent)?;
						debug_assert!(!start_watch);
					}
					if let Some(pos) = phase1.iter().position(|p| p == &a.prefix) {
						phase1.remove(pos);
					}
					if let Some(pos) = phase2.iter().position(|p| p == &a.prefix) {
						phase2.remove(pos);
					}
				}
				_ => {}
			}
		}
		if announced.is_closed() {
			return Err(anyhow::anyhow!("viewer origin closed"));
		}

		// Free any tracked paths that left before admitting candidates so absent entries
		// are reclaimed ahead of evicting live finished watches.
		let missing: Vec<usize> = self
			.bindings
			.iter()
			.filter_map(|(id, _)| (!seen.contains(&id)).then_some(id))
			.collect();
		for id in missing {
			let start_watch = self.apply_existing(id, Event::Absent)?;
			debug_assert!(!start_watch);
		}

		let mut rejected_phase1 = false;
		for path in phase1 {
			if self.ids.contains_key(&path) {
				continue;
			}
			if self.apply_new(path.clone(), Event::Rebind)?.is_some() {
				cursor = Some(path);
			} else {
				rejected_phase1 = true;
				break;
			}
		}
		if rejected_phase1 || more_phase1 {
			core::mark_overflow(&mut self.scheduler);
			self.sweep = match after_wrap_end {
				Some(end) => Sweep::AfterWrap { cursor, end },
				None => Sweep::BeforeWrap { cursor, wrap_until },
			};
			return self.drain_previous_handoff(previous);
		}

		if let Some(end) = wrap_until {
			let mut p2_cursor = None;
			let mut rejected_phase2 = false;
			for path in phase2 {
				if self.ids.contains_key(&path) {
					continue;
				}
				if self.apply_new(path.clone(), Event::Rebind)?.is_some() {
					p2_cursor = Some(path);
				} else {
					rejected_phase2 = true;
					break;
				}
			}
			if rejected_phase2 || more_phase2 {
				core::mark_overflow(&mut self.scheduler);
				self.sweep = Sweep::AfterWrap { cursor: p2_cursor, end };
				return self.drain_previous_handoff(previous);
			}
			cursor = p2_cursor.or(cursor);
		}

		self.sweep = Sweep::Idle { cursor };

		// Drain any announcements that reached `previous` concurrently before or during
		// the `announced` snapshot drain so an arrival outside an `AfterWrap` window
		// cannot be dropped on cursor handoff.
		self.drain_previous_handoff(previous)
	}

	fn drain_previous_handoff(&mut self, previous: &mut moq_net::announce::Consumer) -> anyhow::Result<()> {
		let mut added = HashSet::<Path>::new();
		while let Some(announcement) = previous.try_next() {
			match announcement {
				Announcement::Present(a) if self.handler.accepts(&a.prefix) && !self.ids.contains_key(&a.prefix) => {
					if self.apply_announced_new(a.prefix.clone(), Event::Present)?.is_some() {
						added.insert(a.prefix);
					}
				}
				Announcement::Absent(a) if added.remove(&a.prefix) => {
					if let Some(id) = self.ids.get(&a.prefix).copied() {
						let start_watch = self.apply_existing(id, Event::Absent)?;
						debug_assert!(!start_watch);
					}
				}
				_ => {}
			}
		}
		Ok(())
	}

	fn admit_ready(&mut self) -> anyhow::Result<()> {
		while let Some(read) = core::admit(&mut self.scheduler) {
			self.start_or_cleanup(read.path)?;
		}
		Ok(())
	}

	fn start_or_cleanup(&mut self, id: usize) -> anyhow::Result<()> {
		if let Err(err) = self.bindings[id].start(&mut self.tasks, self.origin, &self.handler) {
			// The scheduler moved `id` to Slot(Watch) without a spawned task; remove it
			// before shutdown `drain()` so `drain()` only cancels live tasks.
			let _ = core::step(&mut self.scheduler, id, Event::Shutdown);
			self.ids.remove(&self.bindings.remove(id).path);
			return Err(err);
		}
		Ok(())
	}
}

/// I/O resources for one scheduler handle. The core owns all admission and
/// lifecycle state, including whether the cancel signal has already been sent.
struct Binding {
	path: Path,
	cancel: Option<oneshot::Sender<Departure>>,
	watch: Option<AbortHandle>,
}

impl Binding {
	fn start(
		&mut self,
		tasks: &mut JoinSet<(Path, Following)>,
		origin: &origin::Consumer,
		handler: &impl ViewerHandler,
	) -> anyhow::Result<()> {
		let following = origin.follow(&self.path, None)?;
		let (cancel, cancelled) = oneshot::channel();
		tasks.spawn(read(self.path.clone(), following, handler.clone(), cancelled));
		self.cancel = Some(cancel);
		Ok(())
	}

	fn stop(&mut self, action: Action) {
		match action {
			Action::Idle => {}
			Action::CancelSlot(reason) => {
				let reason = match reason {
					Reason::Replaced => Departure::Replaced,
					Reason::Disconnected => Departure::Disconnected,
				};
				// The task may already be releasing its viewer.
				let _ = self.cancel.take().expect("one cancel per task").send(reason);
			}
			Action::AbortWatch => self.watch.take().expect("one abort per watch").abort(),
			_ => unreachable!("only shutdown or cancellation effects"),
		}
	}
}

/// Wait for something new to read at a finished path. False once the origin closes.
async fn changed(id: usize, mut following: Following) -> (usize, bool) {
	loop {
		match following.available().await {
			Ok(Some(_)) => return (id, true),
			Err(moq_net::Error::Closed) => return (id, false),
			// Refusal is retried by the follower on a route change.
			Ok(None) | Err(_) => {}
		}
	}
}

struct Reading<F> {
	viewer: Viewer,
	/// Whether `read` was ever polled. Cancellation can come first, and then nothing is owed.
	entered: bool,
	read: Pin<Box<F>>,
}

impl<F: Future<Output = anyhow::Result<()>>> Reading<F> {
	async fn finish(&mut self) -> anyhow::Result<()> {
		self.entered = true;
		self.read.as_mut().await
	}

	/// Drop the read, returning the viewer if it must be released.
	fn stop(self) -> Option<Viewer> {
		self.entered.then_some(self.viewer)
	}
}

/// Read whoever serves `path` until a read ends, the path refuses to resolve, or the follower
/// cancels. Every viewer entered has been released by the time this returns.
async fn read(
	path: Path,
	mut following: Following,
	handler: impl ViewerHandler,
	mut cancelled: oneshot::Receiver<Departure>,
) -> (Path, Following) {
	let mut reading: Option<Reading<_>> = None;
	loop {
		// Without a successor the slot is done, even while the path is still announced.
		let (next, reason, done) = tokio::select! {
			biased;
			reason = &mut cancelled => (None, reason.unwrap_or(Departure::Disconnected), true),
			change = following.available() => match change {
				Ok(Some(next)) => (Some(next), Departure::Replaced, false),
				Ok(None) => (None, Departure::Disconnected, false),
				Err(moq_net::Error::Closed) => (None, Departure::Disconnected, true),
				Err(err) => {
					tracing::debug!(%path, %err, "viewer not resolved");
					if reading.is_some() {
						continue;
					}
					(None, Departure::Disconnected, true)
				}
			},
			result = async { reading.as_mut().expect("guarded").finish().await }, if reading.is_some() => {
				if let Err(err) = result {
					tracing::warn!(%path, %err, "viewer track failed");
				}
				(None, Departure::Disconnected, true)
			}
		};
		// Drop a pending read before releasing any input it held.
		if let Some(old) = reading.take().and_then(Reading::stop) {
			handler.left(old, reason).await;
		}
		if done {
			return (path, following);
		}
		if let Some(broadcast) = next {
			let identity = broadcast
				.info()
				.identity
				.clone()
				.expect("origin stamps every resolution");
			let viewer = Viewer {
				id: path.to_string(),
				identity,
			};
			let handler = &handler;
			reading = Some(Reading {
				viewer: viewer.clone(),
				entered: false,
				read: Box::pin(async move { handler.read(&viewer, broadcast).await }),
			});
		}
	}
}

#[cfg(test)]
#[path = "viewer_test.rs"]
mod test;
