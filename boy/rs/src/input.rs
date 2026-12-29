//! Viewer discovery and command handling.
//!
//! Viewers are MoQ publishers: each creates a broadcast under the viewer prefix
//! with a "command" track containing JSON button states and reset requests. The
//! command track is read through [`moq_json`], so snapshots and merge-patch
//! deltas are reconstructed into a full command before dispatch. This module
//! discovers viewer broadcasts and relays their commands to the emulator thread
//! via an mpsc channel.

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
	},
	#[serde(rename = "reset")]
	Reset {},
}

/// A viewer's broadcast path under the game's viewer prefix, which keys its buttons and latency.
pub type ViewerId = String;

/// A command with viewer identity attached.
#[derive(Debug)]
pub enum Command {
	/// Full button state for a viewer.
	Buttons {
		viewer: ViewerId,
		/// The controller they are held on, not yet checked against those plugged in.
		controller: u8,
		buttons: Vec<Button>,
		/// Ordered media timestamps at each pipeline stage.
		timestamps: Vec<TimestampEntry>,
	},
	/// A viewer wants the game reset.
	Reset { viewer: ViewerId },
	/// A viewer stopped publishing, went offline, or its command track failed.
	Left { viewer: ViewerId },
}

/// Read the commands of every viewer broadcast announced in `viewers`.
pub async fn handle_viewers(
	viewers: &moq_net::origin::Consumer,
	cmd_tx: &tokio::sync::mpsc::Sender<Command>,
) -> anyhow::Result<()> {
	ViewerFollower::default().run(viewers, Commands(cmd_tx.clone())).await
}

#[derive(Clone)]
struct Commands(tokio::sync::mpsc::Sender<Command>);

impl ViewerHandler for Commands {
	async fn left(&self, viewer: Publisher, _: Departure) {
		let _ = self.0.send(Command::Left { viewer: viewer.id }).await;
	}

	async fn read(&self, viewer: &Publisher, broadcast: moq_net::broadcast::Consumer) -> anyhow::Result<()> {
		read_commands(&viewer.id, broadcast, &self.0).await
	}
}

/// Forward the newest command of one viewer broadcast until its track ends or fails.
///
/// A command that decodes as JSON but isn't one the emulator knows is skipped, so a newer viewer
/// can add commands. A frame that isn't JSON, or a merge patch that doesn't apply, skips the rest
/// of its group: [`moq_json`] resyncs at that viewer's next snapshot, and it hurts only that viewer.
async fn read_commands(
	viewer: &str,
	broadcast: moq_net::broadcast::Consumer,
	cmd_tx: &tokio::sync::mpsc::Sender<Command>,
) -> anyhow::Result<()> {
	// The consumer subscribes at a zero delay budget and skips a lost group, so a command still in
	// flight never holds up a newer one: each restates the viewer's whole button state.
	let mut commands = moq_json::snapshot::Consumer::<serde_json::Value>::new(
		broadcast.track("command")?,
		moq_json::snapshot::consumer::Config::default(),
	);

	while let Some(command) = commands.latest().await? {
		let command = match serde_json::from_value::<RawCommand>(command.value) {
			Ok(command) => command,
			Err(err) => {
				tracing::warn!(%viewer, %err, "unknown command");
				continue;
			}
		};

		let command = match command {
			RawCommand::Buttons {
				buttons,
				controller,
				timestamps,
			} => Command::Buttons {
				viewer: viewer.to_string(),
				controller,
				buttons,
				timestamps: stages(timestamps),
			},
			RawCommand::Reset {} => {
				tracing::info!(%viewer, "reset");
				Command::Reset {
					viewer: viewer.to_string(),
				}
			}
		};
		if cmd_tx.send(command).await.is_err() {
			break;
		}
	}
	Ok(())
}

#[cfg(test)]
mod tests {
	use moq_net::frame::Frame;
	use std::time::Duration;

	use super::*;

	/// An origin whose viewer broadcasts the handler reads, as the emulator scopes it.
	fn setup() -> (moq_net::origin::Producer, tokio::sync::mpsc::Receiver<Command>) {
		let (origin, driver) = moq_net::origin::Producer::new(moq_net::origin::Config::default());
		tokio::spawn(moq_net::clock::run(driver));
		let (tx, rx) = tokio::sync::mpsc::channel(16);
		let consumer = origin.consume();
		tokio::spawn(async move { handle_viewers(&consumer, &tx).await });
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

	async fn recv(rx: &mut tokio::sync::mpsc::Receiver<Command>) -> Command {
		kio::clock::timeout(Duration::from_secs(5), rx.recv())
			.await
			.expect("recv timeout")
			.expect("handler ended")
	}

	/// A viewer is untrusted: an unknown command, or a timestamp of an unknown stage or one no Duration
	/// can hold, is dropped without ending that viewer's commands.
	#[tokio::test(start_paused = true)]
	async fn unknown_commands_are_skipped() {
		let (origin, mut rx) = setup();
		let mut viewer = Viewer::new(&origin, "alice");

		// Read one at a time, so each is decoded rather than superseded by the next.
		for command in [r#"{"type":"explode"}"#, r#"{"type":"buttons","buttons":["turbo"]}"#] {
			viewer.send(command);
			kio::clock::sleep(Duration::from_millis(100)).await;
		}
		viewer.send(
			r#"{"type":"buttons","buttons":["a"],"timestamps":[{"label":"rendered","ts":3000},{"label":"evil","ts":1},{"label":"received","ts":-5},{"label":"decoded","ts":1500},{"label":"decoded","ts":9}]}"#,
		);

		let Command::Buttons {
			viewer: from,
			controller,
			buttons,
			timestamps,
		} = recv(&mut rx).await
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
		let (origin, mut rx) = setup();
		let mut viewer = Viewer::new(&origin, "alice");
		kio::clock::sleep(Duration::from_millis(100)).await;

		for (command, expected) in [
			(r#"{"type":"buttons","buttons":["a"],"controller":1}"#, 1),
			(r#"{"type":"buttons","buttons":["a"],"controller":255}"#, 255),
			(r#"{"type":"buttons","buttons":["a"]}"#, 0),
		] {
			viewer.send(command);
			let Command::Buttons { controller, .. } = recv(&mut rx).await else {
				panic!("not a button command");
			};
			assert_eq!(controller, expected);
		}

		viewer.send(r#"{"type":"reset"}"#);
		let Command::Reset { viewer } = recv(&mut rx).await else {
			panic!("not a reset");
		};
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
		let (origin, mut rx) = setup();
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
		let Command::Buttons {
			viewer: from, buttons, ..
		} = recv(&mut rx).await
		else {
			panic!("the undecodable frame ended the viewer");
		};
		assert_eq!(from, "mallory");
		assert_eq!(buttons, vec![Button::B]);
	}

	/// A command still in flight when a newer one lands is superseded, not a failure: the newer
	/// state reaches the emulator.
	#[tokio::test(start_paused = true)]
	async fn a_superseded_command_is_skipped() {
		let (origin, mut rx) = setup();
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

		let Command::Buttons {
			viewer: from, buttons, ..
		} = recv(&mut rx).await
		else {
			panic!("the superseded command ended the viewer");
		};
		assert_eq!(from, "alice");
		assert_eq!(buttons, vec![Button::A]);
	}

	#[tokio::test(start_paused = true)]
	async fn a_seventeenth_player_also_controls_the_game() {
		let (origin, mut rx) = setup();
		let mut players = Vec::new();
		for index in 0..17 {
			let id = format!("player{index}");
			let mut player = Viewer::new(&origin, &id);
			player.send(r#"{"type":"reset"}"#);
			assert!(matches!(recv(&mut rx).await, Command::Reset { viewer } if viewer == id));
			players.push(player);
		}
	}

	/// Each broadcast is its own viewer, and withdrawing one leaves only that one.
	#[tokio::test(start_paused = true)]
	async fn each_broadcast_is_a_viewer_until_it_leaves() {
		let (origin, mut rx) = setup();
		let mut alice = Viewer::new(&origin, "alice");
		let mut bob = Viewer::new(&origin, "bob");
		kio::clock::sleep(Duration::from_millis(100)).await;

		alice.send(r#"{"type":"buttons","buttons":["a"]}"#);
		let Command::Buttons { viewer, .. } = recv(&mut rx).await else {
			panic!("alice's command did not arrive");
		};
		assert_eq!(viewer, "alice");
		bob.send(r#"{"type":"buttons","buttons":["b"]}"#);
		let Command::Buttons { viewer, .. } = recv(&mut rx).await else {
			panic!("bob's command did not arrive");
		};
		assert_eq!(viewer, "bob");

		alice.route.withdraw();
		let Command::Left { viewer } = recv(&mut rx).await else {
			panic!("the withdrawn viewer did not leave");
		};
		assert_eq!(viewer, "alice");

		bob.send(r#"{"type":"reset"}"#);
		assert!(matches!(recv(&mut rx).await, Command::Reset { .. }));
	}

	/// A restarted viewer whose new broadcast takes over the path while the old one is still live
	/// releases the old one's buttons, even if the new one never restates them.
	#[tokio::test(start_paused = true)]
	async fn a_replaced_broadcast_releases_its_buttons() {
		let (origin, mut rx) = setup();
		let mut old = Viewer::new(&origin, "alice");
		kio::clock::sleep(Duration::from_millis(100)).await;
		old.send(r#"{"type":"buttons","buttons":["a"]}"#);
		assert!(matches!(recv(&mut rx).await, Command::Buttons { .. }));

		let mut new = Viewer::new(&origin, "alice");
		let Command::Left { viewer } = recv(&mut rx).await else {
			panic!("the replaced broadcast kept its buttons");
		};
		assert_eq!(viewer, "alice");

		new.send(r#"{"type":"reset"}"#);
		assert!(matches!(recv(&mut rx).await, Command::Reset { .. }));
		drop(old);
	}

	/// A viewer whose handler refuses it stays followed: the listing reports nothing new when a
	/// publisher takes the path over, so only the follower can pick it up.
	#[tokio::test(start_paused = true)]
	async fn a_refused_viewer_is_read_once_a_publisher_takes_over() {
		let (origin, mut rx) = setup();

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
		assert!(matches!(recv(&mut rx).await, Command::Reset { .. }));
	}
}
