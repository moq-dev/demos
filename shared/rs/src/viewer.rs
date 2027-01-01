use std::collections::HashMap;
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
		let mut scheduler = core::new(self.max_viewers);
		let mut tasks = JoinSet::<(Path, Following)>::new();
		let mut watches = FuturesUnordered::new();

		// A handle is stable through cleanup, including while a path is absent.
		let mut ids = HashMap::<Path, usize>::new();
		let mut bindings = Slab::<Binding>::new();
		let error = loop {
			let (id, event, following) = tokio::select! {
				// Each slot ends once and each watch fires once. Free them first.
				biased;
				Some(ended) = tasks.join_next() => {
					let (path, following) = ended?;
					let id = ids[&path];
					bindings[id].cancel = None;
					(id, Event::TaskEnded, Some(following))
				},
				Some(watched) = watches.next() => {
					// Aborted futures can outlive the binding and even its recycled ID.
					let Ok((id, available)) = watched else { continue };
					(id, Event::WatchChanged(available), None)
				},
				announcement = announced.next() => {
					let (path, event) = match announcement {
						Some(Announcement::Present(a)) => (a.prefix, Event::Present),
						Some(Announcement::Absent(a)) => (a.prefix, Event::Absent),
						Some(_) => continue,
						None => break "viewer origin closed",
					};
					if !handler.accepts(&path) {
						continue;
					}
					let id = *ids.entry(path.clone()).or_insert_with(|| bindings.insert(Binding {
						path, cancel: None, watch: None,
					}));
					(id, event, None)
				}
			};

			let effects = core::step(&mut scheduler, id, event);
			let binding = &mut bindings[id];
			match effects.action {
				Action::StartRead => binding.start(&mut tasks, origin, &handler)?,
				Action::StartWatch => {
					// Only a path's own follow handle sees a takeover beneath
					// a continuous announcement. No task per finished path.
					let (watch, abort) = abortable(changed(id, following.expect("watch follows a task")));
					binding.watch = Some(abort);
					watches.push(watch);
				}
				Action::DrainAll => break "viewer ticket space exhausted",
				action => binding.stop(action),
			}
			if matches!(event, Event::WatchChanged(_)) {
				binding.watch = None;
			}
			if effects.forget {
				ids.remove(&bindings.remove(id).path);
			}
			while let Some(read) = core::admit(&mut scheduler) {
				bindings[read.path].start(&mut tasks, origin, &handler)?;
			}
		};

		while let Some(end) = core::drain(&mut scheduler) {
			bindings.remove(end.path).stop(end.action);
		}
		while let Some(ended) = tasks.join_next().await {
			ended?;
		}
		anyhow::bail!(error)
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
