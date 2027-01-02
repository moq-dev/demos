//! Viewer discovery and command handling.
//!
//! Viewers are MoQ publishers: each creates a broadcast under the viewer prefix
//! with a "command" track containing JSON button states and reset requests. The
//! command track is read through [`moq_json`], so snapshots and merge-patch
//! deltas are reconstructed into a full command before dispatch. This module
//! coalesces updates between frames, with no queue for a parked emulator.

use boy_core::{Batch, Buttons, Command, Queue, Stages};
use serde::Deserialize;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use moq_demos_common::{Departure, Viewer as Publisher, ViewerFollower, ViewerHandler};

use crate::emulator::{Button, Held};

/// Fallback per-viewer command pace when no emulator frame loop is ticking `take()`.
const DEFAULT_PACE: Duration = Duration::from_millis(16);

/// Maximum JSON snapshot/delta frames decoded per viewer per emulator frame.
///
/// Allows a normal same-frame burst (e.g. button release + reset vote) without loss while
/// capping per-viewer JSON decode and size-check work under a delta or group flood.
const MAX_DECODES_PER_FRAME: usize = 4;

/// A single timestamp entry from the viewer.
#[derive(serde::Deserialize, Debug)]
struct RawTimestamp {
	label: String,
	/// Media timestamp in milliseconds.
	ts: f64,
}

fn stages(timestamps: Vec<RawTimestamp>) -> Stages {
	boy_core::stages(timestamps.into_iter().map(|t| (t.label, t.ts)).collect())
}

/// A command sent by a viewer.
#[derive(serde::Deserialize, Debug)]
#[serde(tag = "type")]
enum RawCommand {
	#[serde(rename = "buttons")]
	Buttons {
		#[serde(default)]
		buttons: Vec<Button>,
		/// The controller to hold them on, counted from 0. Viewers of a single-controller game,
		/// and those that predate the choice, leave it out.
		#[serde(default)]
		controller: u8,
		/// Ordered media timestamps at each pipeline stage.
		#[serde(default)]
		timestamps: Vec<RawTimestamp>,
		seq: Option<u32>,
		sent_ms: Option<u64>,
	},
	#[serde(rename = "reset")]
	Reset {},
}

/// A viewer's broadcast path under the game's viewer prefix, which keys its buttons and latency.
pub type ViewerId = String;

/// The lock only guards a batch swap or one viewer's coalesced per-frame commit, never an await.
#[derive(Clone)]
pub struct Inputs {
	queue: Arc<Mutex<Queue>>,
	accepting: Arc<AtomicBool>,
	frame: tokio::sync::watch::Sender<u64>,
	lifecycle: tokio::sync::watch::Sender<u64>,
	pace: Duration,
	decoded: Arc<AtomicU64>,
	#[cfg(test)]
	queue_locks: Arc<AtomicU64>,
}

impl Default for Inputs {
	fn default() -> Self {
		Self::with_pace(DEFAULT_PACE)
	}
}

impl Inputs {
	pub fn with_pace(pace: Duration) -> Self {
		let (frame, _) = tokio::sync::watch::channel(0);
		let (lifecycle, _) = tokio::sync::watch::channel(0);
		Self {
			queue: Arc::new(Mutex::new(Queue::new())),
			accepting: Arc::new(AtomicBool::new(false)),
			frame,
			lifecycle,
			pace,
			decoded: Arc::new(AtomicU64::new(0)),
			#[cfg(test)]
			queue_locks: Arc::new(AtomicU64::new(0)),
		}
	}

	#[cfg(test)]
	pub(crate) fn decoded_frames(&self) -> u64 {
		self.decoded.load(Ordering::Relaxed)
	}

	#[cfg(test)]
	pub(crate) fn queue_locks(&self) -> u64 {
		self.queue_locks.load(Ordering::Relaxed)
	}

	pub fn resume(&self) {
		self.queue.lock().unwrap().resume();
		self.accepting.store(true, Ordering::Release);
		self.lifecycle.send_modify(|seq| *seq = seq.wrapping_add(1));
		self.frame.send_modify(|seq| *seq = seq.wrapping_add(1));
	}

	pub fn park(&self) {
		self.accepting.store(false, Ordering::Release);
		self.queue.lock().unwrap().park();
		self.lifecycle.send_modify(|seq| *seq = seq.wrapping_add(1));
	}

	pub fn take(&self) -> Batch {
		let batch = self.queue.lock().unwrap().take();
		self.frame.send_modify(|seq| *seq = seq.wrapping_add(1));
		batch
	}

	fn accepting(&self) -> bool {
		self.accepting.load(Ordering::Acquire)
	}

	fn record_coalesced(&self, viewer: &Publisher, buttons: Option<Buttons>, reset: bool) {
		if buttons.is_none() && !reset {
			return;
		}
		#[cfg(test)]
		self.queue_locks.fetch_add(1, Ordering::Relaxed);
		let mut queue = self.queue.lock().unwrap();
		if !queue.accepting() {
			return;
		}
		if let Some(buttons) = buttons {
			queue.record(viewer.id.clone(), Command::Buttons(buttons));
		}
		if reset {
			queue.record(viewer.id.clone(), Command::Reset);
		}
	}

	#[cfg(test)]
	fn record(&self, viewer: &Publisher, command: RawCommand) {
		let mut buttons = None;
		let mut reset = false;
		apply_raw_command(command, &mut buttons, &mut reset);
		self.record_coalesced(viewer, buttons, reset);
	}

	pub async fn follow(&self, viewers: &moq_net::origin::Consumer) -> anyhow::Result<()> {
		ViewerFollower::default().run(viewers, self.clone()).await
	}
}

fn apply_raw_command(command: RawCommand, pending_buttons: &mut Option<Buttons>, pending_reset: &mut bool) {
	match command {
		RawCommand::Buttons {
			controller,
			buttons,
			timestamps,
			seq,
			sent_ms,
		} => {
			*pending_buttons = Some(Buttons {
				controller,
				mask: buttons.into_iter().collect::<Held>().0,
				timestamps: stages(timestamps),
				echo: boy_core::echo(seq, sent_ms),
			});
		}
		RawCommand::Reset {} => {
			*pending_reset = true;
		}
	}
}

impl ViewerHandler for Inputs {
	fn accepts(&self, path: &moq_net::Path) -> bool {
		boy_core::accepts(path.as_str())
	}

	async fn left(&self, viewer: Publisher, _: Departure) {
		self.queue.lock().unwrap().record(viewer.id, Command::Left);
	}

	async fn read(&self, viewer: &Publisher, broadcast: moq_net::broadcast::Consumer) -> anyhow::Result<()> {
		// Limit both individual frames and the reconstructed merge-patch document.
		let mut config = moq_json::snapshot::consumer::Config::default();
		config.max_size = Some(boy_core::max_command());
		let subscription = moq_net::track::Subscription::default()
			.with_ranges([moq_net::track::Range::from(moq_net::track::Start::LATEST)]);
		let mut ordered = broadcast.track("command")?.subscribe(subscription).await?.ordered();
		let mut decoder = moq_json::snapshot::Decoder::<serde_json::Value>::new(config);
		let mut group: Option<moq_net::group::Consumer> = None;
		let mut frames_read = 0usize;
		let mut frame_rx = self.frame.subscribe();
		let mut lifecycle_rx = self.lifecycle.subscribe();
		let mut budget = MAX_DECODES_PER_FRAME;
		let mut throttled = false;
		// While parked (or until the parked backlog drains to `Poll::Pending` after `resume()`),
		// keep reconstructing snapshot deltas so future live deltas stay valid, without
		// dispatching any parked commands into gameplay.
		let mut discard_parked = !self.accepting();
		// Coalesce decoded commands locally so this viewer acquires the shared input queue
		// mutex at most once per emulator frame even under bursts or floods.
		let mut pending_buttons: Option<Buttons> = None;
		let mut pending_reset = false;

		let flush = |pending_buttons: &mut Option<Buttons>, pending_reset: &mut bool, discard: bool| {
			if !discard && self.accepting() {
				self.record_coalesced(viewer, pending_buttons.take(), std::mem::take(pending_reset));
			} else {
				*pending_buttons = None;
				*pending_reset = false;
			}
		};

		loop {
			if lifecycle_rx.has_changed().unwrap_or(false) {
				lifecycle_rx.borrow_and_update();
				pending_buttons = None;
				pending_reset = false;
				discard_parked = true;
			}
			if !self.accepting() {
				pending_buttons = None;
				pending_reset = false;
				discard_parked = true;
			}
			if frame_rx.has_changed().unwrap_or(false) {
				frame_rx.borrow_and_update();
				budget = MAX_DECODES_PER_FRAME;
			}

			if budget == 0 {
				flush(&mut pending_buttons, &mut pending_reset, discard_parked);
				// Bound per-viewer JSON decode and merge-patch size checks to at most
				// MAX_DECODES_PER_FRAME per emulator tick (or `pace` if no loop calls `take()`).
				tokio::select! {
					res = lifecycle_rx.changed() => {
						if res.is_err() {
							break;
						}
						pending_buttons = None;
						pending_reset = false;
						discard_parked = true;
					}
					res = frame_rx.changed() => {
						if res.is_err() {
							break;
						}
					}
					_ = kio::clock::sleep(self.pace) => {}
				}
				frame_rx.borrow_and_update();
				budget = MAX_DECODES_PER_FRAME;
				throttled = true;
			}

			// When recovering from a throttled flood or draining a parked backlog, skip any
			// superseded groups already queued so a spamming viewer cannot build lag behind live.
			if throttled || discard_parked {
				throttled = false;
				while let std::task::Poll::Ready(res) = ordered.poll_next_group(&kio::Waiter::noop()) {
					match res? {
						Some(newer) => {
							group = Some(newer);
							frames_read = 0;
						}
						None => {
							flush(&mut pending_buttons, &mut pending_reset, discard_parked);
							return Ok(());
						}
					}
				}
			}

			// Drain any immediately-ready frame before awaiting so we coalesce everything
			// buffered for this tick into one queue commit and detect the end of a parked backlog.
			let ready_frame = if let Some(current) = group.as_mut() {
				match current.poll_read_frame(&kio::Waiter::noop()) {
					std::task::Poll::Ready(res) => Some(res),
					std::task::Poll::Pending => None,
				}
			} else {
				None
			};

			let frame = if let Some(res) = ready_frame {
				res
			} else {
				// Nothing immediately buffered in the current group; check for a ready next group
				// only when we have no active group, otherwise flush and await live arrival.
				if group.is_none()
					&& let std::task::Poll::Ready(res) = ordered.poll_next_group(&kio::Waiter::noop())
				{
					match res? {
						Some(next) => {
							group = Some(next);
							frames_read = 0;
							continue;
						}
						None => {
							flush(&mut pending_buttons, &mut pending_reset, discard_parked);
							break;
						}
					}
				}

				if discard_parked && self.accepting() {
					// Parked backlog has drained to `Poll::Pending`; live commands may now dispatch.
					discard_parked = false;
				}
				flush(&mut pending_buttons, &mut pending_reset, discard_parked);

				enum Event {
					Lifecycle(Result<(), tokio::sync::watch::error::RecvError>),
					Frame(moq_net::Result<Option<moq_net::frame::Frame>>),
					Group(moq_net::Result<Option<moq_net::group::Consumer>>),
				}
				let event = if let Some(current) = group.as_mut() {
					tokio::select! {
						biased;
						res = lifecycle_rx.changed() => Event::Lifecycle(res),
						res = current.read_frame() => Event::Frame(res),
						res = ordered.next_group() => Event::Group(res),
					}
				} else {
					tokio::select! {
						biased;
						res = lifecycle_rx.changed() => Event::Lifecycle(res),
						res = ordered.next_group() => Event::Group(res),
					}
				};

				match event {
					Event::Lifecycle(res) => {
						if res.is_err() {
							break;
						}
						pending_buttons = None;
						pending_reset = false;
						discard_parked = true;
						continue;
					}
					Event::Group(res) => match res? {
						Some(newer) => {
							group = Some(newer);
							frames_read = 0;
							continue;
						}
						None => break,
					},
					Event::Frame(res) => res,
				}
			};

			match frame {
				Ok(Some(frame)) => {
					if lifecycle_rx.has_changed().unwrap_or(false) {
						lifecycle_rx.borrow_and_update();
						pending_buttons = None;
						pending_reset = false;
						discard_parked = true;
					}
					if frame_rx.has_changed().unwrap_or(false) {
						frame_rx.borrow_and_update();
						budget = MAX_DECODES_PER_FRAME;
					}
					budget -= 1;
					self.decoded.fetch_add(1, Ordering::Relaxed);
					let applied = match frames_read {
						0 => decoder.snapshot(&frame.payload),
						_ => decoder.delta(&frame.payload),
					};
					if let Err(err) = applied {
						tracing::warn!(
							viewer = %viewer.id,
							error = ?err,
							"command snapshot frame refused; waiting for a newer group"
						);
						group = None;
						frames_read = 0;
						continue;
					}
					frames_read += 1;
					// Skip deserialization while parked or draining parked backlog, and ignore
					// unknown commands for forward compatibility.
					if !discard_parked
						&& self.accepting()
						&& let Some(value) = decoder.value()
						&& let Ok(command) = RawCommand::deserialize(value)
					{
						apply_raw_command(command, &mut pending_buttons, &mut pending_reset);
					}
				}
				Ok(None) => {
					group = None;
					frames_read = 0;
				}
				Err(err) => {
					tracing::warn!(
						viewer = %viewer.id,
						error = ?err,
						"command snapshot group lost; waiting for a newer one"
					);
					group = None;
					frames_read = 0;
				}
			}
		}
		Ok(())
	}
}

#[cfg(test)]
mod tests {
	use boy_core::Change;
	use moq_net::frame::Frame;
	use std::time::Duration;

	use super::*;

	const MAX_ID: usize = 64;
	const MAX_COMMAND: usize = 1024;

	/// An origin whose viewer broadcasts the handler reads, as the emulator scopes it.
	fn setup() -> (moq_net::origin::Producer, Inputs) {
		let (origin, driver) = moq_net::origin::Producer::new(moq_net::origin::Config::default());
		tokio::spawn(moq_net::clock::run(driver));
		let rx = Inputs::default();
		rx.resume();
		let tx = rx.clone();
		let consumer = origin.consume();
		tokio::spawn(async move { tx.follow(&consumer).await });
		(origin, rx)
	}

	/// A viewer's broadcast and its command track, as the element publishes them.
	struct Viewer {
		route: moq_net::origin::Route,
		track: moq_net::track::Producer,
		commands: moq_json::snapshot::Producer<serde_json::Value>,
		at: u64,
	}

	impl Viewer {
		fn new(origin: &moq_net::origin::Producer, id: &str) -> Self {
			let route = origin.route(id, moq_net::origin::RouteOptions::default()).unwrap();
			let track = route
				.broadcast()
				.create_track(
					"command",
					moq_net::track::Info::default().with_timescale(moq_net::Timescale::MILLI),
				)
				.unwrap();
			let commands = moq_json::snapshot::Producer::new(track.clone(), moq_json::snapshot::Config::default());
			Self {
				route,
				track,
				commands,
				at: 0,
			}
		}

		/// Publish a command, a snapshot or a delta against the last one.
		fn send(&mut self, command: &str) {
			self.at += 1;
			let value: serde_json::Value = serde_json::from_str(command).unwrap();
			let at = moq_net::Timestamp::from_millis(self.at).unwrap();
			self.commands.update(&value, at).unwrap();
		}
	}

	async fn recv(rx: &Inputs) -> (String, Change) {
		recv_batch(rx).await.pop_first().unwrap()
	}

	async fn recv_batch(rx: &Inputs) -> Batch {
		kio::clock::timeout(Duration::from_secs(5), async {
			loop {
				let batch = rx.take();
				if !batch.is_empty() {
					return batch;
				}
				kio::clock::sleep(Duration::from_millis(1)).await;
			}
		})
		.await
		.expect("recv timeout")
	}

	/// A viewer is untrusted: an unknown command, or a timestamp of an unknown stage or one no Duration
	/// can hold, is dropped without ending that viewer's commands.
	#[tokio::test(start_paused = true)]
	async fn unknown_commands_are_skipped() {
		let (origin, rx) = setup();
		let mut viewer = Viewer::new(&origin, "alice");

		// Read one at a time, so each is decoded rather than superseded by the next.
		for command in [r#"{"type":"explode"}"#, r#"{"type":"buttons","buttons":["turbo"]}"#] {
			viewer.send(command);
			kio::clock::sleep(Duration::from_millis(100)).await;
		}
		viewer.send(
			r#"{"type":"buttons","buttons":["a"],"timestamps":[{"label":"rendered","ts":3000},{"label":"evil","ts":1},{"label":"received","ts":-5},{"label":"decoded","ts":1500},{"label":"decoded","ts":9}]}"#,
		);

		let (from, change) = recv(&rx).await;
		let Some(Buttons {
			controller,
			mask,
			timestamps,
			..
		}) = change.buttons
		else {
			panic!("the viewer's commands ended at an unknown command");
		};
		assert_eq!(from, "alice");
		// A viewer that names no controller plays the first.
		assert_eq!(controller, 0);
		assert_eq!(Held(mask).buttons(), vec![Button::A]);
		// Only known stages, the first of each, in pipeline order, without the one no Duration holds.
		assert_eq!(
			timestamps,
			Stages {
				received: None,
				decoded: Some(Duration::from_millis(1500).as_nanos()),
				rendered: Some(Duration::from_millis(3000).as_nanos()),
			}
		);
	}

	/// A command names its controller, and dropping the field returns the viewer to the first.
	#[tokio::test(start_paused = true)]
	async fn commands_name_their_controller() {
		let (origin, rx) = setup();
		let mut viewer = Viewer::new(&origin, "alice");
		kio::clock::sleep(Duration::from_millis(100)).await;

		for (command, expected) in [
			(r#"{"type":"buttons","buttons":["a"],"controller":1}"#, 1),
			(r#"{"type":"buttons","buttons":["a"],"controller":255}"#, 255),
			(r#"{"type":"buttons","buttons":["a"]}"#, 0),
		] {
			viewer.send(command);
			let Some(Buttons { controller, .. }) = recv(&rx).await.1.buttons else {
				panic!("not a button command");
			};
			assert_eq!(controller, expected);
		}

		viewer.send(r#"{"type":"reset"}"#);
		let (viewer, change) = recv(&rx).await;
		assert!(change.reset);
		assert_eq!(viewer, "alice");
	}

	/// However many timestamps a viewer sends, the shared status retains at most one per stage.
	#[test]
	fn timestamps_are_bounded_by_the_stages() {
		let timestamps = (0..10_000)
			.map(|n| RawTimestamp {
				label: ["received", "decoded", "rendered", "other"][n % 4].to_string(),
				ts: n as f64,
			})
			.collect();
		assert_eq!(
			stages(timestamps),
			Stages {
				received: Some(0),
				decoded: Some(1_000_000),
				rendered: Some(2_000_000),
			}
		);
	}

	/// A frame that isn't JSON skips only its group: the viewer stays, and its next snapshot applies.
	#[tokio::test(start_paused = true)]
	async fn an_undecodable_frame_skips_only_its_group() {
		let (origin, rx) = setup();
		let mut viewer = Viewer::new(&origin, "mallory");
		kio::clock::sleep(Duration::from_millis(100)).await;

		let group = viewer
			.track
			.append_group(Frame::new(
				moq_net::Timestamp::from_millis(1).unwrap(),
				b"not json".to_vec(),
			))
			.unwrap();
		group.finish().unwrap();
		// Let the reader reach the undecodable group before a newer one could supersede it.
		kio::clock::sleep(Duration::from_millis(100)).await;

		viewer.at = 1;
		viewer.send(r#"{"type":"buttons","buttons":["b"]}"#);
		let (from, change) = recv(&rx).await;
		let Some(Buttons { mask, .. }) = change.buttons else {
			panic!("the undecodable frame ended the viewer");
		};
		assert_eq!(from, "mallory");
		assert_eq!(Held(mask).buttons(), vec![Button::B]);
	}

	/// A command still in flight when a newer one lands is superseded, not a failure: the newer
	/// state reaches the emulator.
	#[tokio::test(start_paused = true)]
	async fn a_superseded_command_is_skipped() {
		let (origin, rx) = setup();
		let mut viewer = Viewer::new(&origin, "alice");
		kio::clock::sleep(Duration::from_millis(100)).await;

		// The reader parks on this group's first frame, which never finishes arriving.
		let _stalled = viewer
			.track
			.append_frame(moq_net::frame::Info {
				timestamp: moq_net::Timestamp::from_millis(1).unwrap(),
				size: 1,
			})
			.unwrap();
		tokio::task::yield_now().await;
		viewer.at = 1;
		viewer.send(r#"{"type":"buttons","buttons":["a"]}"#);

		let (from, change) = recv(&rx).await;
		let Some(Buttons { mask, .. }) = change.buttons else {
			panic!("the superseded command ended the viewer");
		};
		assert_eq!(from, "alice");
		assert_eq!(Held(mask).buttons(), vec![Button::A]);
	}

	#[tokio::test(start_paused = true)]
	async fn a_seventeenth_player_also_controls_the_game() {
		let (origin, rx) = setup();
		let mut players = Vec::new();
		for index in 0..17 {
			let id = format!("player{index}");
			let mut player = Viewer::new(&origin, &id);
			player.send(r#"{"type":"reset"}"#);
			assert!(matches!(recv(&rx).await, (viewer, change) if viewer == id && change.reset));
			players.push(player);
		}
	}

	/// Each broadcast is its own viewer, and withdrawing one leaves only that one.
	#[tokio::test(start_paused = true)]
	async fn each_broadcast_is_a_viewer_until_it_leaves() {
		let (origin, rx) = setup();
		let mut alice = Viewer::new(&origin, "alice");
		let mut bob = Viewer::new(&origin, "bob");
		kio::clock::sleep(Duration::from_millis(100)).await;

		alice.send(r#"{"type":"buttons","buttons":["a"]}"#);
		let (viewer, change) = recv(&rx).await;
		assert!(change.buttons.is_some());
		assert_eq!(viewer, "alice");
		bob.send(r#"{"type":"buttons","buttons":["b"]}"#);
		let (viewer, change) = recv(&rx).await;
		assert!(change.buttons.is_some());
		assert_eq!(viewer, "bob");

		alice.route.withdraw();
		let (viewer, change) = recv(&rx).await;
		assert!(change.left);
		assert_eq!(viewer, "alice");

		bob.send(r#"{"type":"reset"}"#);
		assert!(recv(&rx).await.1.reset);
	}

	/// A restarted viewer whose new broadcast takes over the path while the old one is still live
	/// releases the old one's buttons, even if the new one never restates them.
	#[tokio::test(start_paused = true)]
	async fn a_replaced_broadcast_releases_its_buttons() {
		let (origin, rx) = setup();
		let mut old = Viewer::new(&origin, "alice");
		kio::clock::sleep(Duration::from_millis(100)).await;
		old.send(r#"{"type":"buttons","buttons":["a"]}"#);
		assert!(recv(&rx).await.1.buttons.is_some());

		let mut new = Viewer::new(&origin, "alice");
		let (viewer, change) = recv(&rx).await;
		assert!(change.left);
		assert_eq!(viewer, "alice");

		new.send(r#"{"type":"reset"}"#);
		assert!(recv(&rx).await.1.reset);
		drop(old);
	}

	/// A viewer whose handler refuses it stays followed: the listing reports nothing new when a
	/// publisher takes the path over, so only the follower can pick it up.
	#[tokio::test(start_paused = true)]
	async fn a_refused_viewer_is_read_once_a_publisher_takes_over() {
		let (origin, rx) = setup();

		let claim = origin.claim("alice", moq_net::origin::RouteOptions::default()).unwrap();
		kio::clock::timeout(Duration::from_secs(1), claim.requested())
			.await
			.expect("never asked")
			.expect("the claim closed")
			.reject(moq_net::Error::Stream(moq_net::StreamError::NotFound));
		kio::clock::sleep(Duration::from_secs(1)).await;

		let mut viewer = Viewer::new(&origin, "alice");
		kio::clock::sleep(Duration::from_secs(1)).await;
		viewer.send(r#"{"type":"reset"}"#);
		assert!(recv(&rx).await.1.reset);
	}

	#[test]
	fn viewer_ids_are_bounded_segments() {
		assert!(!boy_core::accepts(r"one\two"));
		assert!(boy_core::accepts(&"é".repeat(32)));
		assert!(!boy_core::accepts(&"é".repeat(33)));
		assert_eq!(boy_core::max_command(), MAX_COMMAND);
		let inputs = Inputs::default();
		for (id, allowed) in [
			("", false),
			("one/two", false),
			(&"x".repeat(MAX_ID), true),
			(&"x".repeat(MAX_ID + 1), false),
		] {
			assert_eq!(inputs.accepts(&moq_net::Path::new(id).unwrap()), allowed);
		}
	}

	#[tokio::test(start_paused = true)]
	async fn web_snapshots_and_deltas_match_the_command_decoder() {
		let wire: serde_json::Value = serde_json::from_str(include_str!("../../wire.json")).unwrap();
		let (origin, inputs) = setup();
		let mut viewer = Viewer::new(&origin, "alice");
		for (key, controller) in [("multi", 1), ("single", 0)] {
			viewer.send(&wire["commands"][key].to_string());
			let buttons = recv(&inputs).await.1.buttons.unwrap();
			assert_eq!(Held(buttons.mask).buttons(), [Button::A]);
			assert_eq!(buttons.controller, controller);
			// Published viewers send seq alone.
			assert!(buttons.echo.is_none());
		}
		viewer.send(&wire["stamped"].to_string());
		let buttons = recv(&inputs).await.1.buttons.unwrap();
		assert_eq!(
			serde_json::to_value(buttons.echo.map(crate::status::Echo::from)).unwrap(),
			wire["echo"]
		);
		assert_eq!(
			boy_core::echo(Some(0), Some((1 << 53) - 1)).unwrap().sent_ms,
			(1 << 53) - 1
		);
		assert_eq!(boy_core::echo(None, Some(1)), None);
		// A hostile viewer cannot poison every web reader with an unsafe integer.
		viewer.send(r#"{"type":"buttons","buttons":["a"],"seq":2,"sent_ms":9007199254740992}"#);
		let buttons = recv(&inputs).await.1.buttons.unwrap();
		assert!(buttons.echo.is_none());
		assert_eq!(Held(buttons.mask).buttons(), [Button::A]);

		// The deployed decoder ignores extra fields on buttons.
		#[derive(serde::Deserialize)]
		#[serde(tag = "type", rename_all = "lowercase")]
		enum LegacyCommand {
			Buttons {
				buttons: Vec<Button>,
				timestamps: Vec<RawTimestamp>,
			},
		}
		let LegacyCommand::Buttons { buttons, timestamps } = serde_json::from_value(wire["stamped"].clone()).unwrap();
		assert_eq!(buttons, [Button::A]);
		assert!(timestamps.is_empty());
		viewer.send(&wire["commands"]["reset"].to_string());
		assert!(recv(&inputs).await.1.reset);
	}

	#[tokio::test(start_paused = true)]
	async fn oversized_reset_is_skipped_until_a_new_snapshot() {
		let (origin, inputs) = setup();
		let mut viewer = Viewer::new(&origin, "alice");
		let payload = serde_json::json!({"type":"reset","padding":"x".repeat(MAX_COMMAND)});
		viewer
			.track
			.append_group(Frame::new(
				moq_net::Timestamp::from_millis(1).unwrap(),
				payload.to_string().into_bytes(),
			))
			.unwrap()
			.finish()
			.unwrap();
		kio::clock::sleep(Duration::from_millis(100)).await;
		assert!(inputs.take().is_empty());
		viewer.at = 1;
		viewer.send(r#"{"type":"buttons"}"#);
		assert!(recv(&inputs).await.1.buttons.is_some());
	}

	#[tokio::test(start_paused = true)]
	async fn parking_drops_pending_and_incoming_commands_without_blocking_departures() {
		let inputs = Inputs::default();
		let viewer = Publisher {
			id: "alice".into(),
			identity: moq_net::Identity::random(),
		};
		inputs.resume();
		for _ in 0..1000 {
			inputs.record(&viewer, RawCommand::Reset {});
		}
		assert_eq!(inputs.take().len(), 1);
		inputs.record(&viewer, RawCommand::Reset {});
		inputs.left(viewer.clone(), Departure::Replaced).await;
		let change = inputs.take().pop_first().unwrap().1;
		assert!(change.left && !change.reset);
		inputs.record(&viewer, RawCommand::Reset {});
		inputs.park();
		for _ in 0..1000 {
			inputs.record(&viewer, RawCommand::Reset {});
			inputs.left(viewer.clone(), Departure::Disconnected).await;
		}
		inputs.record(&viewer, RawCommand::Reset {});
		inputs.resume();
		assert!(inputs.take().is_empty());
	}

	#[tokio::test(start_paused = true)]
	async fn extra_routes_cannot_outvote_an_active_player() {
		use crate::emulator::{Emulator, ResetVotes};
		use crate::status::Status;
		let (origin, inputs) = setup();
		let mut emu = Emulator::for_test(2);
		let mut status = Status::new(&emu, crate::stats::Stats::new().report(), None);
		let mut apply = |batch| {
			emu.apply(batch, kio::clock::now(), Duration::ZERO, Duration::ZERO, &mut status)
				.unwrap()
				.0
		};
		let mut alice = Viewer::new(&origin, "alice");
		alice.send(r#"{"type":"buttons","buttons":["a"]}"#);
		assert!(!apply(recv_batch(&inputs).await));
		let mut bob = Viewer::new(&origin, "bob");
		bob.send(r#"{"type":"buttons","controller":1}"#);
		assert!(!apply(recv_batch(&inputs).await));

		// One producer can mint as many distinct stream identities as it wants.
		let mut aliases = Vec::new();
		for index in 0..17 {
			let mut alias = Viewer::new(&origin, &format!("alias{index}"));
			alias.send(r#"{"type":"buttons"}"#);
			assert!(!apply(recv_batch(&inputs).await));
			alias.send(r#"{"type":"reset"}"#);
			assert!(!apply(recv_batch(&inputs).await));
			aliases.push(alias);
		}
		bob.send(r#"{"type":"reset"}"#);
		assert!(!apply(recv_batch(&inputs).await));
		assert_eq!(status.reset, Some(ResetVotes { votes: 18, needed: 19 }));
	}

	#[tokio::test(start_paused = true)]
	async fn flooding_viewer_is_paced_at_frame_boundary_and_converges_on_rollover() {
		let (origin, inputs) = setup();
		let mut spammer = Viewer::new(&origin, "spammer");
		kio::clock::sleep(Duration::from_millis(20)).await;
		let before = inputs.decoded_frames();

		// Flood 200 deltas inside a single group without advancing the clock or calling take().
		for seq in 0..200u32 {
			spammer.send(&format!(
				r#"{{"type":"buttons","buttons":["a"],"seq":{seq},"sent_ms":1}}"#
			));
		}
		for _ in 0..16 {
			tokio::task::yield_now().await;
		}
		let decoded_in_one_frame = inputs.decoded_frames() - before;
		assert!(
			decoded_in_one_frame <= MAX_DECODES_PER_FRAME as u64,
			"expected at most {MAX_DECODES_PER_FRAME} JSON decodes before next emulator tick, got {decoded_in_one_frame}"
		);

		// Push past moq-json's 256-frame group rollover so a newer snapshot group exists.
		for seq in 200..260u32 {
			let button = if seq == 259 { "start" } else { "a" };
			spammer.send(&format!(
				r#"{{"type":"buttons","buttons":["{button}"],"seq":{seq},"sent_ms":1}}"#
			));
		}
		for _ in 0..16 {
			tokio::task::yield_now().await;
		}
		assert!(
			inputs.decoded_frames() - before <= MAX_DECODES_PER_FRAME as u64,
			"flood across group rollover must remain bounded before next tick"
		);

		// Next emulator ticks wake the reader, skip the superseded group, and land on the final state.
		let mut final_echo = None;
		let mut final_buttons = Vec::new();
		for _ in 0..4 {
			let mut batch = inputs.take();
			if let Some((_, change)) = batch.pop_first()
				&& let Some(buttons) = change.buttons
			{
				final_echo = buttons.echo;
				final_buttons = Held(buttons.mask).buttons();
			}
			for _ in 0..8 {
				tokio::task::yield_now().await;
			}
		}
		assert_eq!(final_buttons, vec![Button::Start]);
		assert_eq!(final_echo.map(|e| e.seq), Some(259));
	}

	#[tokio::test(start_paused = true)]
	async fn button_release_followed_by_reset_preserves_both_in_same_frame() {
		use crate::emulator::{Emulator, ResetVotes};
		use crate::status::Status;
		let (origin, inputs) = setup();
		let mut emu = Emulator::for_test(2);
		let mut status = Status::new(&emu, crate::stats::Stats::new().report(), None);

		let mut alice = Viewer::new(&origin, "alice");
		let mut bob = Viewer::new(&origin, "bob");
		kio::clock::sleep(Duration::from_millis(20)).await;

		// Alice holds A on controller 0; Bob joins controller 1 so Alice's reset vote alone won't pass.
		alice.send(r#"{"type":"buttons","buttons":["a"]}"#);
		bob.send(r#"{"type":"buttons","buttons":[],"controller":1}"#);
		for _ in 0..4 {
			let batch = inputs.take();
			emu.apply(batch, kio::clock::now(), Duration::ZERO, Duration::ZERO, &mut status)
				.unwrap();
			kio::clock::sleep(Duration::from_millis(20)).await;
		}
		assert_eq!(status.buttons, vec![Button::A]);

		// Within the same frame (no sleep or take() between sends), Alice releases A and votes to reset.
		alice.send(r#"{"type":"buttons","buttons":[]}"#);
		alice.send(r#"{"type":"reset"}"#);
		for _ in 0..8 {
			tokio::task::yield_now().await;
		}

		let batch = recv_batch(&inputs).await;
		let (reset_passed, _) = emu
			.apply(batch, kio::clock::now(), Duration::ZERO, Duration::ZERO, &mut status)
			.unwrap();
		assert!(!reset_passed);
		assert!(
			status.buttons.is_empty(),
			"button release before same-frame reset must not be lost: {:?}",
			status.buttons
		);
		assert_eq!(status.reset, Some(ResetVotes { votes: 1, needed: 2 }));
	}

	#[tokio::test(start_paused = true)]
	async fn burst_of_four_commands_locks_input_queue_once_per_frame() {
		let (origin, inputs) = setup();
		let mut alice = Viewer::new(&origin, "alice");
		kio::clock::sleep(Duration::from_millis(20)).await;
		let locks_before = inputs.queue_locks();

		// Send 4 commands back-to-back within one frame (buttons + release + reset).
		alice.send(r#"{"type":"buttons","buttons":["a"],"seq":1,"sent_ms":1}"#);
		alice.send(r#"{"type":"buttons","buttons":["a","b"],"seq":2,"sent_ms":1}"#);
		alice.send(r#"{"type":"buttons","buttons":[],"seq":3,"sent_ms":1}"#);
		alice.send(r#"{"type":"reset"}"#);
		for _ in 0..16 {
			tokio::task::yield_now().await;
		}

		assert_eq!(
			inputs.queue_locks() - locks_before,
			1,
			"a 4-command burst in one frame must commit with a single input-queue lock"
		);
		let (_, change) = recv(&inputs).await;
		assert!(change.reset);
		let buttons = change.buttons.expect("coalesced button release");
		assert!(Held(buttons.mask).buttons().is_empty());
		assert_eq!(buttons.echo.map(|e| e.seq), Some(3));
	}

	#[tokio::test(start_paused = true)]
	async fn parked_backlog_past_frame_budget_does_not_leak_after_resume() {
		let (origin, inputs) = setup();
		let mut alice = Viewer::new(&origin, "alice");
		kio::clock::sleep(Duration::from_millis(20)).await;

		// Establish an initial snapshot group while running, then park.
		alice.send(r#"{"type":"buttons","buttons":["a"]}"#);
		assert!(recv(&inputs).await.1.buttons.is_some());
		inputs.park();
		for _ in 0..8 {
			tokio::task::yield_now().await;
		}

		// Buffer 5 commands (> MAX_DECODES_PER_FRAME) in the same group while parked, with a reset
		// sitting in the 5th slot that remains unread when the reader hits its parked frame budget.
		for seq in 0..4u32 {
			alice.send(&format!(
				r#"{{"type":"buttons","buttons":["a"],"seq":{seq},"sent_ms":1}}"#
			));
		}
		alice.send(r#"{"type":"reset"}"#);
		for _ in 0..16 {
			tokio::task::yield_now().await;
		}

		// Resume gameplay and tick several frames: none of the parked backlog (especially the 5th
		// reset) may reach the emulator.
		inputs.resume();
		for _ in 0..6 {
			assert!(
				inputs.take().is_empty(),
				"parked command backlog must not leak after resume"
			);
			kio::clock::sleep(Duration::from_millis(20)).await;
		}

		// Live commands sent after resume must still reconstruct cleanly on the maintained delta baseline.
		alice.send(r#"{"type":"buttons","buttons":["b"]}"#);
		let (_, change) = recv(&inputs).await;
		assert!(!change.reset);
		assert_eq!(Held(change.buttons.unwrap().mask).buttons(), vec![Button::B]);
	}
}
