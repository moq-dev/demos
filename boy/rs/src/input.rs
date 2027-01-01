//! Viewer discovery and command handling.
//!
//! Viewers are MoQ publishers: each creates a broadcast under the viewer prefix
//! with a "command" track containing JSON button states and reset requests. The
//! command track is read through [`moq_json`], so snapshots and merge-patch
//! deltas are reconstructed into a full command before dispatch. This module
//! coalesces updates between frames, with no queue for a parked emulator.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use moq_demos_common::{Departure, Viewer as Publisher, ViewerFollower, ViewerHandler};

use crate::emulator::Button;

/// A single timestamp entry from the viewer.
#[derive(serde::Deserialize, Debug)]
struct RawTimestamp {
	label: String,
	/// Media timestamp in milliseconds.
	ts: f64,
}

/// The pipeline stages a viewer reports, in order. Anything else is dropped, so the latency the
/// shared status retains per viewer stays this small whatever a viewer sends.
const STAGES: [&str; 3] = ["received", "decoded", "rendered"];

/// A parsed timestamp entry with Duration.
#[derive(Debug)]
pub struct TimestampEntry {
	pub label: &'static str,
	pub ts: Duration,
}

/// The first timestamp of each known stage, in pipeline order, dropping one no Duration can hold.
fn stages(timestamps: Vec<RawTimestamp>) -> Vec<TimestampEntry> {
	STAGES
		.iter()
		.filter_map(|&label| {
			let t = timestamps.iter().find(|t| t.label == label)?;
			let ts = Duration::try_from_secs_f64(t.ts / 1000.0).ok()?;
			Some(TimestampEntry { label, ts })
		})
		.collect()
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

const MAX_COMMAND: usize = 1024;
const MAX_ID: usize = 64;

/// An opaque local-clock stamp. The emulator never compares clocks.
#[derive(Debug, serde::Serialize)]
pub struct Echo {
	pub seq: u32,
	pub sent_ms: u64,
}

#[derive(Debug)]
pub struct Buttons {
	pub controller: u8,
	pub buttons: Vec<Button>,
	pub timestamps: Vec<TimestampEntry>,
	pub echo: Option<Echo>,
}

/// One frame's changes for one path. A takeover releases the old publisher
/// before applying any input from the new one, even in the same frame.
#[derive(Debug, Default)]
pub struct Change {
	pub left: bool,
	pub buttons: Option<Buttons>,
	pub reset: bool,
}

pub type Batch = BTreeMap<ViewerId, Change>;

/// None while parked. The lock only guards a map swap or one viewer edit,
/// never an await, JSON decoding, encoding or a tick of the console.
#[derive(Clone, Default)]
pub struct Inputs(Arc<Mutex<Option<Batch>>>);

impl Inputs {
	pub fn resume(&self) {
		*self.0.lock().unwrap() = Some(Batch::new());
	}

	pub fn park(&self) {
		let _discard = self.0.lock().unwrap().take();
	}

	pub fn take(&self) -> Batch {
		self.0.lock().unwrap().as_mut().map(std::mem::take).unwrap_or_default()
	}

	fn record(&self, viewer: &Publisher, command: RawCommand) {
		let Some(batch) = &mut *self.0.lock().unwrap() else {
			return;
		};
		let change = batch.entry(viewer.id.clone()).or_default();
		match command {
			RawCommand::Buttons {
				controller,
				buttons,
				timestamps,
				seq,
				sent_ms,
			} => {
				change.buttons = Some(Buttons {
					controller,
					buttons,
					timestamps: stages(timestamps),
					// Never echo a number the web status reader cannot represent.
					echo: seq
						.zip(sent_ms.filter(|ms| *ms < (1 << 53)))
						.map(|(seq, sent_ms)| Echo { seq, sent_ms }),
				});
			}
			RawCommand::Reset {} => change.reset = true,
		}
	}

	pub async fn follow(&self, viewers: &moq_net::origin::Consumer) -> anyhow::Result<()> {
		ViewerFollower::default().run(viewers, self.clone()).await
	}
}

impl ViewerHandler for Inputs {
	fn accepts(&self, path: &moq_net::Path) -> bool {
		let id = path.as_str();
		(1..=MAX_ID).contains(&id.len()) && !id.contains(['/', '\\'])
	}

	async fn left(&self, viewer: Publisher, _: Departure) {
		if let Some(batch) = &mut *self.0.lock().unwrap() {
			batch.insert(
				viewer.id,
				Change {
					left: true,
					..Default::default()
				},
			);
		}
	}

	async fn read(&self, viewer: &Publisher, broadcast: moq_net::broadcast::Consumer) -> anyhow::Result<()> {
		// Limit both individual frames and the reconstructed merge-patch document.
		let mut config = moq_json::snapshot::consumer::Config::default();
		config.max_size = Some(MAX_COMMAND);
		let mut commands = moq_json::snapshot::Consumer::<serde_json::Value>::new(broadcast.track("command")?, config);
		while let Some(command) = commands.latest().await? {
			// Unknown commands are forward compatible. Bad frames skip their
			// group and resynchronize at this viewer's next snapshot.
			if let Ok(command) = serde_json::from_value(command.value) {
				self.record(viewer, command);
			}
			// Give the follower a cancellation point even on a continuously ready track.
			tokio::task::yield_now().await;
		}
		Ok(())
	}
}

#[cfg(test)]
mod tests {
	use moq_net::frame::Frame;
	use std::time::Duration;

	use super::*;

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
		kio::clock::timeout(Duration::from_secs(5), async {
			loop {
				if let Some(item) = rx.take().pop_first() {
					return item;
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
			buttons,
			timestamps,
			..
		}) = change.buttons
		else {
			panic!("the viewer's commands ended at an unknown command");
		};
		assert_eq!(from, "alice");
		// A viewer that names no controller plays the first.
		assert_eq!(controller, 0);
		assert_eq!(buttons, vec![Button::A]);
		// Only known stages, the first of each, in pipeline order, without the one no Duration holds.
		let timestamps: Vec<_> = timestamps.iter().map(|t| (t.label, t.ts)).collect();
		assert_eq!(
			timestamps,
			[
				("decoded", Duration::from_millis(1500)),
				("rendered", Duration::from_millis(3000))
			]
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
		assert_eq!(stages(timestamps).len(), STAGES.len());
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
		let Some(Buttons { buttons, .. }) = change.buttons else {
			panic!("the undecodable frame ended the viewer");
		};
		assert_eq!(from, "mallory");
		assert_eq!(buttons, vec![Button::B]);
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
		let Some(Buttons { buttons, .. }) = change.buttons else {
			panic!("the superseded command ended the viewer");
		};
		assert_eq!(from, "alice");
		assert_eq!(buttons, vec![Button::A]);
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
			assert_eq!(buttons.buttons, [Button::A]);
			assert_eq!(buttons.controller, controller);
			// Published viewers send seq alone.
			assert!(buttons.echo.is_none());
		}
		viewer.send(&wire["stamped"].to_string());
		let buttons = recv(&inputs).await.1.buttons.unwrap();
		assert_eq!(serde_json::to_value(buttons.echo).unwrap(), wire["echo"]);
		// A hostile viewer cannot poison every web reader with an unsafe integer.
		viewer.send(r#"{"type":"buttons","buttons":["a"],"seq":2,"sent_ms":9007199254740992}"#);
		let buttons = recv(&inputs).await.1.buttons.unwrap();
		assert!(buttons.echo.is_none());
		assert_eq!(buttons.buttons, [Button::A]);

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
		let mut apply = |(id, change)| {
			emu.apply(
				Batch::from([(id, change)]),
				kio::clock::now(),
				Duration::ZERO,
				Duration::ZERO,
				&mut status,
			)
			.unwrap()
		};
		let mut alice = Viewer::new(&origin, "alice");
		alice.send(r#"{"type":"buttons","buttons":["a"]}"#);
		assert!(!apply(recv(&inputs).await));
		let mut bob = Viewer::new(&origin, "bob");
		bob.send(r#"{"type":"buttons","controller":1}"#);
		assert!(!apply(recv(&inputs).await));

		// One producer can mint as many distinct stream identities as it wants.
		let mut aliases = Vec::new();
		for index in 0..17 {
			let mut alias = Viewer::new(&origin, &format!("alias{index}"));
			alias.send(r#"{"type":"buttons"}"#);
			assert!(!apply(recv(&inputs).await));
			alias.send(r#"{"type":"reset"}"#);
			assert!(!apply(recv(&inputs).await));
			aliases.push(alias);
		}
		bob.send(r#"{"type":"reset"}"#);
		assert!(!apply(recv(&inputs).await));
		assert_eq!(status.reset, Some(ResetVotes { votes: 18, needed: 19 }));
	}
}
