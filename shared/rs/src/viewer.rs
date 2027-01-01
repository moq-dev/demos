use std::collections::{BTreeMap, HashMap};
use std::pin::Pin;

use futures_util::{
	StreamExt,
	future::{AbortHandle, abortable},
	stream::FuturesUnordered,
};
use moq_net::{
	Identity, Path,
	announce::Event,
	broadcast,
	origin::{self, Following},
};
use tokio::{sync::oneshot, task::JoinSet};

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
#[derive(Default)]
pub struct ViewerFollower {
	/// Excess viewers wait for a slot, first come first served. None admits every viewer, as for
	/// crowd-controlled games.
	pub max_viewers: Option<usize>,
}

impl ViewerFollower {
	pub async fn run(&self, origin: &origin::Consumer, handler: impl ViewerHandler) -> anyhow::Result<()> {
		let mut announced = origin.announced();
		// One task per slot, returning its path once the slot can go to someone else.
		let mut tasks = JoinSet::<(Path, Following)>::new();
		let mut slots = HashMap::<Path, Slot>::new();
		// A read can finish while its path stays announced, and a takeover beneath that announcement
		// is only visible to the path's own follow handle. Watch those here instead of in a task each.
		let mut watches = FuturesUnordered::new();
		let mut finished = HashMap::<Path, AbortHandle>::new();
		let mut waiting = Waiting::default();
		loop {
			tokio::select! {
				// Free slots first. Each slot ends once and each watch fires once, so neither can
				// starve the rest.
				biased;
				Some(ended) = tasks.join_next() => {
					let (path, following) = ended?;
					let slot = slots.remove(&path).expect("one slot per task");
					match slot.next {
						Next::Watch => {
							let (watch, abort) = abortable(changed(path.clone(), following));
							finished.insert(path, abort);
							watches.push(watch);
						}
						Next::Free => {}
						Next::Wait => waiting.push(path),
						Next::Read => {
							slots.insert(path.clone(), Slot::start(&mut tasks, origin, path, &handler)?);
						}
					}
				},
				Some(watched) = watches.next() => {
					// An aborted watch was already removed, and its path may have a newer one.
					if let Ok((path, changed)) = watched {
						finished.remove(&path);
						if changed {
							waiting.push(path);
						}
					}
				},
				event = announced.next() => {
					let (path, present) = match event {
						Some(Event::Present(a)) => (a.prefix, true),
						Some(Event::Absent(a)) => (a.prefix, false),
						Some(_) => continue,
						None => break,
					};
					if !handler.accepts(&path) {
						continue;
					}
					if let Some(slot) = slots.get_mut(&path) {
						if present {
							slot.replace();
						} else {
							slot.free();
						}
						continue;
					}
					if let Some(watch) = finished.remove(&path) {
						watch.abort();
					}
					if present {
						waiting.push(path);
					} else {
						waiting.remove(&path);
					}
				}
			}
			while self.max_viewers.is_none_or(|max| slots.len() < max)
				&& let Some(path) = waiting.pop()
			{
				slots.insert(path.clone(), Slot::start(&mut tasks, origin, path, &handler)?);
			}
		}
		for slot in slots.values_mut() {
			slot.free();
		}
		while let Some(ended) = tasks.join_next().await {
			ended?;
		}
		anyhow::bail!("viewer origin closed")
	}
}

/// Paths without a slot, in arrival order. A path that leaves gives up its place.
#[derive(Default)]
struct Waiting {
	/// The next ticket.
	next: u64,
	tickets: HashMap<Path, u64>,
	order: BTreeMap<u64, Path>,
}

impl Waiting {
	/// A path already waiting keeps its place.
	fn push(&mut self, path: Path) {
		if self.tickets.contains_key(&path) {
			return;
		}
		self.tickets.insert(path.clone(), self.next);
		self.order.insert(self.next, path);
		self.next += 1;
	}

	fn remove(&mut self, path: &Path) {
		if let Some(ticket) = self.tickets.remove(path) {
			self.order.remove(&ticket);
		}
	}

	fn pop(&mut self) -> Option<Path> {
		let (_, path) = self.order.pop_first()?;
		self.tickets.remove(&path);
		Some(path)
	}
}

/// Wait for something new to read at a finished path. False once the origin closes.
async fn changed(path: Path, mut following: Following) -> (Path, bool) {
	loop {
		match following.available().await {
			Ok(Some(_)) => return (path, true),
			Err(moq_net::Error::Closed) => return (path, false),
			// Refusal is retried by the follower on a route change.
			Ok(None) | Err(_) => {}
		}
	}
}

/// What to do with a path once its slot's task ends.
enum Next {
	/// The read ended or the path refused to resolve while still announced.
	Watch,
	/// The path is gone.
	Free,
	/// The path went away and came back during the cleanup, so it queues like any other arrival.
	Wait,
	/// The path was announced afresh, which keeps its slot.
	Read,
}

/// One viewer's claim to be read, held until its departure is handled.
struct Slot {
	/// Present until the task is told to stop.
	cancel: Option<oneshot::Sender<Departure>>,
	next: Next,
}

impl Slot {
	fn start(
		tasks: &mut JoinSet<(Path, Following)>,
		origin: &origin::Consumer,
		path: Path,
		handler: &impl ViewerHandler,
	) -> anyhow::Result<Self> {
		let following = origin.follow(&path, None)?;
		let (cancel, cancelled) = oneshot::channel();
		tasks.spawn(read(path, following, handler.clone(), cancelled));
		Ok(Self {
			cancel: Some(cancel),
			next: Next::Watch,
		})
	}

	/// Read the path again once the current publisher is released.
	fn replace(&mut self) {
		self.stop(Departure::Replaced);
		self.next = match self.next {
			Next::Watch | Next::Read => Next::Read,
			Next::Free | Next::Wait => Next::Wait,
		};
	}

	fn free(&mut self) {
		self.stop(Departure::Disconnected);
		self.next = Next::Free;
	}

	/// The task releases its own viewer, so a slow cleanup never blocks the follower. Only the
	/// first reason counts. The task may also have ended already.
	fn stop(&mut self, reason: Departure) {
		if let Some(cancel) = self.cancel.take() {
			let _ = cancel.send(reason);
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
