use std::collections::{BTreeSet, HashMap};

use moq_net::{Identity, Path, announce::Event, broadcast, origin};
use tokio::{sync::oneshot, task::JoinHandle};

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

	fn read(&self, viewer: &Viewer, broadcast: broadcast::Consumer) -> impl Future<Output = anyhow::Result<()>> + Send;

	/// The old read has stopped and the next one at this path has not started.
	fn left(&self, viewer: Viewer, reason: Departure) -> impl Future<Output = ()> + Send;
}

/// Follow announced paths, including changes of publisher beneath a continuous announcement.
#[derive(Default)]
pub struct ViewerFollower {
	/// Excess viewers wait for a slot. None admits every viewer, as for crowd-controlled games.
	pub max_viewers: Option<usize>,
}

impl ViewerFollower {
	pub async fn run(&self, origin: &origin::Consumer, handler: impl ViewerHandler) -> anyhow::Result<()> {
		let mut announced = origin.announced();
		let mut readers = HashMap::<Path, Reader>::new();
		let mut waiting = BTreeSet::new();
		while let Some(event) = announced.next().await {
			let (path, present) = match event {
				Event::Present(a) => (a.prefix, true),
				Event::Absent(a) => (a.prefix, false),
				_ => continue,
			};
			if !handler.accepts(&path) {
				continue;
			}
			if let Some(old) = readers.remove(&path) {
				let reason = if present {
					Departure::Replaced
				} else {
					Departure::Disconnected
				};
				old.stop(&handler, reason).await?;
				if present {
					// A replacement keeps its slot, but cannot race the old reader's cleanup.
					let reader = Reader::start(origin, &path, handler.clone())?;
					readers.insert(path, reader);
				}
			} else if present {
				waiting.insert(path);
			} else {
				waiting.remove(&path);
			}
			while self.max_viewers.is_none_or(|max| readers.len() < max)
				&& let Some(path) = waiting.pop_first()
			{
				let reader = Reader::start(origin, &path, handler.clone())?;
				readers.insert(path, reader);
			}
		}
		for reader in readers.into_values() {
			reader.stop(&handler, Departure::Disconnected).await?;
		}
		anyhow::bail!("viewer origin closed")
	}
}

struct Reader {
	cancel: Option<oneshot::Sender<()>>,
	task: JoinHandle<Option<Viewer>>,
}

impl Reader {
	fn start(origin: &origin::Consumer, path: &Path, handler: impl ViewerHandler) -> anyhow::Result<Self> {
		let mut following = origin.follow(path, None)?;
		let id = path.to_string();
		let (cancel, mut cancelled) = oneshot::channel();
		let task = tokio::spawn(async move {
			let mut active = None;
			let mut reading = None;
			loop {
				let next = tokio::select! {
					biased;
					_ = &mut cancelled => return active,
					change = following.available() => match change {
						Ok(next) => next,
						Err(moq_net::Error::Closed) => return active,
						Err(err) => {
							// Refusal is retried by the follower on a route change.
							tracing::debug!(%id, %err, "viewer not resolved");
							continue;
						}
					},
					result = async { reading.as_mut().expect("guarded").await }, if reading.is_some() => {
						if let Err(err) = result {
							tracing::warn!(%id, %err, "viewer track failed");
						}
						None
					}
				};
				// Drop a pending read before releasing any input it held.
				reading = None;
				if let Some(old) = active.take() {
					let reason = if next.is_some() {
						Departure::Replaced
					} else {
						Departure::Disconnected
					};
					handler.left(old, reason).await;
				}
				if let Some(broadcast) = next {
					let identity = broadcast
						.info()
						.identity
						.clone()
						.expect("origin stamps every resolution");
					let viewer = Viewer {
						id: id.clone(),
						identity,
					};
					active = Some(viewer.clone());
					let handler = &handler;
					reading = Some(Box::pin(async move { handler.read(&viewer, broadcast).await }));
				}
			}
		});
		Ok(Self {
			cancel: Some(cancel),
			task,
		})
	}

	// A task can still be running on another worker when signalled. Join before releasing
	// its state, even if it was midway through sending input to a bounded channel.
	async fn stop(mut self, handler: &impl ViewerHandler, reason: Departure) -> anyhow::Result<()> {
		drop(self.cancel.take());
		if let Some(viewer) = (&mut self.task).await? {
			handler.left(viewer, reason).await;
		}
		Ok(())
	}
}

impl Drop for Reader {
	fn drop(&mut self) {
		// Cancelling the entire follower must not detach its subscriptions.
		self.task.abort();
	}
}
