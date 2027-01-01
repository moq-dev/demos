use std::collections::{BTreeSet, HashMap};
use std::pin::Pin;

use moq_net::{Identity, Path, announce::Event, broadcast, origin};
use tokio::{
	sync::{mpsc, oneshot},
	task::JoinHandle,
};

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
	/// read stopped and before the next one at this path starts.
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
		let (signals, mut signalled) = mpsc::unbounded_channel();
		let mut started = 0;
		let mut start = |path: &Path| {
			started += 1;
			Reader::start(origin, path, handler.clone(), started, signals.clone())
		};
		// Each reader holds a slot until its read finishes. Its path can stay announced, and a
		// takeover beneath that announcement is only visible to the reader, so keep it watching.
		let mut readers = HashMap::<Path, Reader>::new();
		let mut finished = HashMap::<Path, Reader>::new();
		let mut waiting = BTreeSet::new();
		loop {
			tokio::select! {
				// Free slots first. Each reader signals at most twice, so this cannot starve the rest.
				biased;
				Some((path, id, signal)) = signalled.recv() => match signal {
					// A reader stopped since it signalled has already been removed.
					Signal::Finished => {
						if readers.get(&path).is_some_and(|reader| reader.id == id)
							&& let Some(reader) = readers.remove(&path)
						{
							finished.insert(path, reader);
						}
					}
					Signal::Changed => {
						if finished.get(&path).is_some_and(|reader| reader.id == id) {
							finished.remove(&path);
							waiting.insert(path);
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
					if let Some(old) = finished.remove(&path) {
						old.stop(&handler, Departure::Disconnected).await?;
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
							let reader = start(&path)?;
							readers.insert(path, reader);
						}
					} else if present {
						waiting.insert(path);
					} else {
						waiting.remove(&path);
					}
				}
			}
			while self.max_viewers.is_none_or(|max| readers.len() < max)
				&& let Some(path) = waiting.pop_first()
			{
				let reader = start(&path)?;
				readers.insert(path, reader);
			}
		}
		for reader in readers.into_values().chain(finished.into_values()) {
			reader.stop(&handler, Departure::Disconnected).await?;
		}
		anyhow::bail!("viewer origin closed")
	}
}

enum Signal {
	/// The read ended or the path refused to resolve, so nothing here needs the slot.
	Finished,
	/// A finished path has something new to read, and this reader is done.
	Changed,
}

struct Reader {
	/// Tells a signal from this reader apart from one sent by an earlier reader of the path.
	id: u64,
	cancel: Option<oneshot::Sender<()>>,
	task: JoinHandle<Option<Viewer>>,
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

impl Reader {
	fn start(
		origin: &origin::Consumer,
		path: &Path,
		handler: impl ViewerHandler,
		id: u64,
		signals: mpsc::UnboundedSender<(Path, u64, Signal)>,
	) -> anyhow::Result<Self> {
		let mut following = origin.follow(path, None)?;
		let path = path.clone();
		let (cancel, mut cancelled) = oneshot::channel();
		let task = tokio::spawn(async move {
			let mut reading: Option<Reading<_>> = None;
			loop {
				// `finished` is the end of this reader's claim to a slot, even while still announced.
				let (next, finished) = tokio::select! {
					biased;
					_ = &mut cancelled => return reading.and_then(Reading::stop),
					change = following.available() => match change {
						Ok(next) => (next, false),
						Err(moq_net::Error::Closed) => (None, true),
						Err(err) => {
							tracing::debug!(%path, %err, "viewer not resolved");
							if reading.is_some() {
								continue;
							}
							(None, true)
						}
					},
					result = async { reading.as_mut().expect("guarded").finish().await }, if reading.is_some() => {
						if let Err(err) = result {
							tracing::warn!(%path, %err, "viewer track failed");
						}
						(None, true)
					}
				};
				// Drop a pending read before releasing any input it held.
				if let Some(old) = reading.take().and_then(Reading::stop) {
					let reason = if next.is_some() {
						Departure::Replaced
					} else {
						Departure::Disconnected
					};
					handler.left(old, reason).await;
				}
				if finished {
					break;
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
			let _ = signals.send((path.clone(), id, Signal::Finished));
			loop {
				let change = tokio::select! {
					biased;
					_ = &mut cancelled => return None,
					change = following.available() => change,
				};
				match change {
					Ok(Some(_)) => break,
					Err(moq_net::Error::Closed) => return None,
					// Refusal is retried by the follower on a route change.
					Ok(None) | Err(_) => {}
				}
			}
			let _ = signals.send((path, id, Signal::Changed));
			None
		});
		Ok(Self {
			id,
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
