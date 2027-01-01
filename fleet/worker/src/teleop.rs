//! Viewer commands and the exclusive lease on each agent.
//!
//! [`Followers`] only decodes. The worker loop owns every [`Teleop`], so input, departures,
//! expiry and echoes stay in order.

use std::collections::{HashMap, VecDeque};
use std::sync::Arc;
use std::time::Duration;

use anyhow::Result;
use kio::clock::Instant;
use moq_demos_common::{AcceptResult, Departure, ExclusiveLease, LeaseCommand, Viewer, ViewerHandler};
use serde::Deserialize;
use tokio::sync::mpsc;

use crate::sim::{AgentKind, Command, Motion};
use crate::status;

pub const HEARTBEAT: Duration = Duration::from_millis(250);

/// The largest integer a browser can send exactly.
const MAX_SAFE: u64 = (1 << 53) - 1;
/// Commands awaiting the simulator's echo. It answers within a pose or two.
const UNANSWERED: usize = 64;

/// One group on a viewer's `control` track.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
pub struct Input {
	seq: u64,
	sent_ms: u64,
	#[serde(flatten)]
	action: Action,
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum Action {
	Control(Motion),
	Release,
	Estop { active: bool },
	Respawn,
}

impl Input {
	/// `None` for anything malformed, meant for another kind of agent, or not newer than
	/// `previous`, the last sequence this publication used.
	fn parse(value: serde_json::Value, kind: AgentKind, previous: &mut Option<u64>) -> Option<Self> {
		let mut input: Self = serde_json::from_value(value).ok()?;
		if previous.is_some_and(|previous| input.seq <= previous) || input.seq > MAX_SAFE || input.sent_ms > MAX_SAFE {
			return None;
		}
		if let Action::Control(motion) = &mut input.action {
			if motion.kind() != kind {
				return None;
			}
			*motion = motion.clamped();
		}
		*previous = Some(input.seq);
		Some(input)
	}
}

pub enum Event {
	Command(Viewer, Input),
	Left(Viewer, Departure),
}

/// Reads `{agentId}/{driverId}` broadcasts below `viewer/fleet`.
#[derive(Clone)]
pub struct Followers {
	pub kinds: Arc<HashMap<String, AgentKind>>,
	pub events: mpsc::Sender<Event>,
}

impl ViewerHandler for Followers {
	fn accepts(&self, path: &moq_net::Path) -> bool {
		path.as_str().split_once('/').is_some_and(|(agent, driver)| {
			self.kinds.contains_key(agent) && !driver.is_empty() && !driver.contains('/')
		})
	}

	async fn read(&self, viewer: &Viewer, broadcast: moq_net::broadcast::Consumer) -> Result<()> {
		let kind = self.kinds[agent(viewer)];
		let mut config = moq_json::snapshot::consumer::Config::default();
		config.max_size = Some(1024);
		// Keep a one-shot such as respawn from being skipped for a later heartbeat.
		config.delay = HEARTBEAT;
		let mut snapshots = moq_json::snapshot::Consumer::<serde_json::Value>::new(broadcast.track("control")?, config);
		let mut previous = None;
		while let Some(snapshot) = snapshots.next().await? {
			if let Some(input) = Input::parse(snapshot.value, kind, &mut previous) {
				self.events.send(Event::Command(viewer.clone(), input)).await?;
			}
		}
		Ok(())
	}

	async fn left(&self, viewer: Viewer, reason: Departure) {
		let _ = self.events.send(Event::Left(viewer, reason)).await;
	}
}

/// The agent an accepted viewer path names.
pub fn agent(viewer: &Viewer) -> &str {
	viewer.id.split_once('/').expect("filtered viewer path").0
}

struct Sent {
	cmd_seq: u64,
	seq: u64,
	sent_ms: u64,
}

/// One agent's lease, and the commands it turns into.
pub struct Teleop {
	id: String,
	lease: ExclusiveLease<Motion>,
	/// Numbers commands to the simulator. Every driver counts from its own start, so
	/// their sequences cannot tell a new pilot's command from the last pilot's.
	cmd_seq: u64,
	sent: VecDeque<Sent>,
	/// The pilot's last command the simulator applied: its sequence and send time.
	echo: Option<(u64, u64)>,
}

impl Teleop {
	pub fn new(id: String, watchdog: Duration, idle: Duration) -> Self {
		Self {
			id,
			lease: ExclusiveLease::new(watchdog, idle),
			cmd_seq: 0,
			sent: VecDeque::new(),
			echo: None,
		}
	}

	pub fn expire(&mut self, now: Instant) -> Vec<Command> {
		let stopped = self.lease.estopped();
		if self.lease.expire(now) {
			self.hand_back(stopped)
		} else {
			Vec::new()
		}
	}

	/// End the lease whoever holds it, for when nobody is watching.
	pub fn park(&mut self) -> Vec<Command> {
		match self.lease.pilot().cloned() {
			Some(pilot) => self.release(&pilot),
			None => Vec::new(),
		}
	}

	pub fn apply(&mut self, event: Event, now: Instant) -> Vec<Command> {
		match event {
			Event::Left(viewer, reason) => {
				let stopped = self.lease.estopped();
				if self.lease.left(&viewer, reason) {
					self.hand_back(stopped)
				} else {
					Vec::new()
				}
			}
			Event::Command(viewer, input) => self.command(&viewer, input, now),
		}
	}

	fn command(&mut self, viewer: &Viewer, input: Input, now: Instant) -> Vec<Command> {
		let command = match input.action {
			Action::Control(motion) => LeaseCommand::Motion(motion),
			Action::Estop { active: true } => LeaseCommand::Estop,
			Action::Estop { active: false } => LeaseCommand::ResetEstop,
			Action::Respawn => LeaseCommand::Respawn,
			Action::Release => return self.release(viewer),
		};
		let stopped = self.lease.estopped();
		let AcceptResult { expired, applied } = self.lease.accept(viewer, command, now);
		let mut commands = if expired { self.hand_back(stopped) } else { Vec::new() };
		if !applied {
			return commands;
		}
		let agent = self.id.clone();
		match input.action {
			Action::Control(motion) => {
				self.cmd_seq += 1;
				if self.sent.len() == UNANSWERED {
					self.sent.pop_front();
				}
				self.sent.push_back(Sent {
					cmd_seq: self.cmd_seq,
					seq: input.seq,
					sent_ms: input.sent_ms,
				});
				commands.push(Command::Control {
					agent,
					cmd_seq: self.cmd_seq,
					motion,
				});
			}
			Action::Estop { active } => commands.push(Command::Estop { agent, active }),
			Action::Respawn => {
				// A handback already cleared the stop.
				commands.extend(self.clear_stop(stopped && !expired));
				commands.push(Command::Respawn { agent });
			}
			Action::Release => unreachable!("returned above"),
		}
		commands
	}

	fn release(&mut self, viewer: &Viewer) -> Vec<Command> {
		let stopped = self.lease.estopped();
		if self.lease.release(viewer) {
			self.hand_back(stopped)
		} else {
			Vec::new()
		}
	}

	fn hand_back(&mut self, stopped: bool) -> Vec<Command> {
		self.sent.clear();
		self.echo = None;
		let mut commands = self.clear_stop(stopped);
		commands.push(Command::Release { agent: self.id.clone() });
		commands
	}

	/// A stop never outlives its lease or a respawn. Say so rather than rely on the
	/// simulator to infer it.
	fn clear_stop(&self, stopped: bool) -> Vec<Command> {
		if !stopped {
			return Vec::new();
		}
		vec![Command::Estop {
			agent: self.id.clone(),
			active: false,
		}]
	}

	/// Record the command a pose says was applied.
	pub fn applied(&mut self, cmd_seq: Option<u64>) {
		if let Some(index) = self.sent.iter().position(|sent| Some(sent.cmd_seq) == cmd_seq) {
			let sent = self.sent.drain(..=index).next_back().expect("found above");
			self.echo = Some((sent.seq, sent.sent_ms));
		}
	}

	pub fn status(&self) -> status::Lease<'_> {
		let driver_id = self
			.lease
			.pilot()
			.and_then(|pilot| pilot.id.split_once('/'))
			.map(|(_, id)| id);
		status::Lease {
			mode: match driver_id {
				Some(_) => status::Mode::Piloted,
				None => status::Mode::Autonomous,
			},
			driver_id,
			estopped: self.lease.estopped(),
			cmd_seq: self.echo.map(|(seq, _)| seq),
			cmd_sent_ms: self.echo.map(|(_, sent_ms)| sent_ms),
		}
	}
}

#[cfg(test)]
mod model;

#[cfg(test)]
mod tests {
	use super::*;
	use proptest::prelude::*;
	use serde_json::{Value, json};

	fn at(ms: u64) -> Instant {
		Instant::ZERO.saturating_add(Duration::from_millis(ms))
	}

	fn viewer(driver: &str, identity: &str) -> Viewer {
		Viewer {
			id: format!("car1/{driver}"),
			identity: identity.parse().unwrap(),
		}
	}

	fn teleop() -> Teleop {
		Teleop::new("car1".into(), Duration::from_secs(1), Duration::from_secs(30))
	}

	fn parse(value: Value) -> Option<Input> {
		Input::parse(value, AgentKind::Car, &mut None)
	}

	fn throttle(seq: u64, throttle: f32) -> Value {
		json!({"type":"control","seq":seq,"sent_ms":seq * 10,"kind":"car","throttle":throttle,"steer":0,"brake":0})
	}

	/// Apply `value` from `viewer`, returning the types of the commands it became.
	fn send(teleop: &mut Teleop, viewer: &Viewer, value: Value, now: Instant) -> Vec<String> {
		let input = parse(value).expect("valid input");
		kinds(teleop.apply(Event::Command(viewer.clone(), input), now))
	}

	fn kinds(commands: Vec<Command>) -> Vec<String> {
		commands
			.into_iter()
			.map(|command| match command {
				Command::Estop { active, .. } => format!("estop {active}"),
				command => serde_json::to_value(command).unwrap()["type"].as_str().unwrap().into(),
			})
			.collect()
	}

	#[test]
	fn input_is_clamped_ordered_and_matches_the_agent() {
		for (kind, value, expected) in [
			(
				AgentKind::Car,
				json!({"kind":"car","throttle":-4,"steer":1e300,"brake":-1}),
				Motion::Car {
					throttle: -1.,
					steer: 1.,
					brake: 0.,
				},
			),
			(
				AgentKind::Robot,
				json!({"kind":"robot","linear":2,"angular":-2}),
				Motion::Robot {
					linear: 1.,
					angular: -1.,
				},
			),
			(
				AgentKind::Drone,
				json!({"kind":"drone","vx":2,"vy":-2,"vz":0.5,"yaw_rate":9}),
				Motion::Drone {
					vx: 1.,
					vy: -1.,
					vz: 0.5,
					yaw_rate: 1.,
				},
			),
		] {
			let mut value = value;
			value["type"] = "control".into();
			value["seq"] = 0.into();
			value["sent_ms"] = 1.into();
			let mut previous = None;
			let input = Input::parse(value.clone(), kind, &mut previous).unwrap();
			assert_eq!(input.action, Action::Control(expected));
			assert_eq!(
				Input::parse(value.clone(), kind, &mut previous),
				None,
				"a repeated sequence"
			);
			let other = if kind == AgentKind::Car {
				AgentKind::Drone
			} else {
				AgentKind::Car
			};
			assert_eq!(Input::parse(value, other, &mut None), None);
		}
		for bad in [
			json!({"type":"control","seq":1,"sent_ms":1,"kind":"car","throttle":1}),
			json!({"type":"estop","seq":1,"sent_ms":1}),
			json!({"type":"release","seq":MAX_SAFE + 1,"sent_ms":1}),
			json!({"type":"release","seq":1,"sent_ms":MAX_SAFE + 1}),
			json!({"type":"fly","seq":1,"sent_ms":1}),
			json!([]),
		] {
			assert_eq!(parse(bad.clone()), None, "{bad}");
		}
	}

	#[test]
	fn only_the_lease_holder_controls_the_agent() {
		let mut teleop = teleop();
		let (owner, thief, spectator) = (viewer("ann", "one"), viewer("ann", "two"), viewer("bob", "three"));
		assert_eq!(send(&mut teleop, &owner, throttle(1, 1.), at(0)), ["control"]);
		for other in [&thief, &spectator] {
			for value in [
				throttle(9, 0.),
				json!({"type":"release","seq":9,"sent_ms":9}),
				json!({"type":"estop","seq":9,"sent_ms":9,"active":true}),
				json!({"type":"respawn","seq":9,"sent_ms":9}),
			] {
				assert!(send(&mut teleop, other, value, at(500)).is_empty());
			}
			let left = Event::Left(other.clone(), Departure::Disconnected);
			assert!(teleop.apply(left, at(500)).is_empty());
		}
		assert_eq!(teleop.status().driver_id, Some("ann"));
		let status = serde_json::to_string(&teleop.status()).unwrap();
		assert!(!status.contains("one"), "the identity leaked: {status}");
		// Taking over the path does not take the lease, which still ends on its watchdog.
		assert!(
			teleop
				.apply(Event::Left(owner, Departure::Replaced), at(600))
				.is_empty()
		);
		assert_eq!(
			send(&mut teleop, &thief, throttle(9, 0.), at(1000)),
			["release", "control"]
		);
	}

	#[test]
	fn an_unchanged_command_hands_back_after_thirty_seconds() {
		let mut teleop = teleop();
		let owner = viewer("ann", "one");
		for tick in 0..120 {
			assert_eq!(
				send(&mut teleop, &owner, throttle(tick, 1.), at(tick * 250)),
				["control"]
			);
		}
		assert_eq!(kinds(teleop.expire(at(30_000))), ["release"]);
		assert!(send(&mut teleop, &owner, throttle(121, 1.), at(30_250)).is_empty());
		assert_eq!(teleop.status().mode, status::Mode::Autonomous);
		assert_eq!(send(&mut teleop, &owner, throttle(122, 0.), at(30_500)), ["control"]);
	}

	#[test]
	fn a_stop_ends_with_reset_respawn_release_or_expiry() {
		let owner = viewer("ann", "one");
		let stop = json!({"type":"estop","seq":1,"sent_ms":1,"active":true});
		for (value, expected) in [
			(
				json!({"type":"estop","seq":2,"sent_ms":2,"active":false}),
				vec!["estop false"],
			),
			(
				json!({"type":"respawn","seq":2,"sent_ms":2}),
				vec!["estop false", "respawn"],
			),
			(
				json!({"type":"release","seq":2,"sent_ms":2}),
				vec!["estop false", "release"],
			),
		] {
			let mut teleop = teleop();
			assert_eq!(send(&mut teleop, &owner, stop.clone(), at(0)), ["estop true"]);
			assert!(send(&mut teleop, &owner, throttle(1, 1.), at(1)).is_empty());
			assert!(teleop.status().estopped);
			assert_eq!(send(&mut teleop, &owner, value, at(2)), expected);
			assert!(!teleop.status().estopped);
		}
		let mut teleop = teleop();
		send(&mut teleop, &owner, stop, at(0));
		assert!(teleop.expire(at(999)).is_empty());
		assert_eq!(kinds(teleop.expire(at(1000))), ["estop false", "release"]);
		assert!(!teleop.status().estopped);
	}

	#[test]
	fn the_echo_is_the_applied_command_of_this_pilot() {
		let mut teleop = teleop();
		let (first, second) = (viewer("ann", "one"), viewer("bob", "two"));
		send(&mut teleop, &first, throttle(5, 0.1), at(0));
		send(&mut teleop, &first, throttle(6, 0.2), at(1));
		assert_eq!(teleop.status().cmd_seq, None, "not applied yet");
		teleop.applied(Some(1));
		assert_eq!(
			(teleop.status().cmd_seq, teleop.status().cmd_sent_ms),
			(Some(5), Some(50))
		);
		send(
			&mut teleop,
			&first,
			json!({"type":"release","seq":7,"sent_ms":7}),
			at(2),
		);
		send(&mut teleop, &second, throttle(2, 0.3), at(3));
		// A pose from before the handover still names the first pilot's command.
		teleop.applied(Some(2));
		assert_eq!(teleop.status().cmd_seq, None);
		teleop.applied(Some(3));
		assert_eq!(teleop.status().cmd_seq, Some(2));
	}

	/// `fleet/fixtures/control.json`, whose inputs the viewer encodes.
	fn fixtures() -> Value {
		serde_json::from_str(include_str!("../../fixtures/control.json")).unwrap()
	}

	fn driver(kind: &Value) -> (AgentKind, Teleop, Viewer) {
		let id = format!("{}-1", kind.as_str().unwrap());
		let viewer = Viewer {
			id: format!("{id}/ann"),
			identity: "one".parse().unwrap(),
		};
		let teleop = Teleop::new(id, Duration::from_secs(1), Duration::from_secs(30));
		(serde_json::from_value(kind.clone()).unwrap(), teleop, viewer)
	}

	fn lines(commands: Vec<Command>) -> Value {
		commands
			.iter()
			.map(|command| serde_json::to_string(command).unwrap())
			.collect()
	}

	#[test]
	fn golden_viewer_input_becomes_golden_simulator_commands() {
		let fixtures = fixtures();
		for session in fixtures["sessions"].as_array().unwrap() {
			let (kind, mut teleop, viewer) = driver(&session["kind"]);
			let mut previous = None;
			for step in session["steps"].as_array().unwrap() {
				let input = Input::parse(step["input"].clone(), kind, &mut previous).expect("a valid input");
				let now = at(input.sent_ms);
				let commands = teleop.apply(Event::Command(viewer.clone(), input), now);
				assert_eq!(lines(commands), step["commands"], "{}", step["input"]);
			}
		}
		for row in fixtures["clamped"].as_array().unwrap() {
			let (kind, mut teleop, viewer) = driver(&row["kind"]);
			let value = serde_json::from_str(row["input"].as_str().unwrap()).unwrap();
			let input = Input::parse(value, kind, &mut None).expect("a valid input");
			let commands = teleop.apply(Event::Command(viewer, input), at(0));
			assert_eq!(lines(commands), json!([row["command"]]));
		}
	}

	#[test]
	fn golden_hostile_input_is_ignored() {
		for row in fixtures()["hostile"].as_array().unwrap() {
			let kind = serde_json::from_value(row["kind"].clone()).unwrap();
			// The JSON reader or the schema may be what refuses it.
			let input = serde_json::from_str(row["input"].as_str().unwrap()).ok();
			let input = input.and_then(|value| Input::parse(value, kind, &mut None));
			assert_eq!(input, None, "accepted {}", row["reason"]);
		}
	}

	fn scalar() -> impl Strategy<Value = Value> {
		prop_oneof![
			Just(Value::Null),
			any::<bool>().prop_map(Value::from),
			any::<i64>().prop_map(Value::from),
			any::<u64>().prop_map(Value::from),
			any::<f64>().prop_map(Value::from),
			"[a-z_]{0,8}".prop_map(Value::from),
			Just(json!([])),
			Just(json!({})),
		]
	}

	proptest! {
		#![proptest_config(crate::proptest_config())]

		#[test]
		fn hostile_input_never_panics_and_accepted_input_is_safe(
			row in any::<prop::sample::Index>(),
			edits in prop::collection::vec((any::<prop::sample::Index>(), prop::option::of(scalar())), 1..3),
			last in prop::option::of(0..20u64),
		) {
			let fixtures = fixtures();
			let steps: Vec<_> = fixtures["sessions"].as_array().unwrap().iter()
				.flat_map(|session| session["steps"].as_array().unwrap().iter().map(|step| (&session["kind"], &step["input"])))
				.collect();
			let (kind, input) = steps[row.index(steps.len())];
			let kind = serde_json::from_value(kind.clone()).unwrap();
			let mut input = input.clone();
			let fields = input.as_object_mut().unwrap();
			for (at, value) in edits {
				let key = fields.keys().nth(at.index(fields.len())).unwrap().clone();
				match value {
					Some(value) => fields.insert(key, value),
					None => fields.remove(&key),
				};
			}
			let mut previous = last;
			let parsed = Input::parse(input, kind, &mut previous);
			let Some(Input { seq, sent_ms, action }) = parsed else {
				prop_assert_eq!(previous, last, "a refused input must not advance the sequence");
				return Ok(());
			};
			prop_assert!(seq <= MAX_SAFE && sent_ms <= MAX_SAFE && last.is_none_or(|last| seq > last));
			prop_assert_eq!(previous, Some(seq));
			if let Action::Control(motion) = action {
				prop_assert_eq!(motion.kind(), kind);
				prop_assert_eq!(motion, motion.clamped());
			}
		}

		/// Whatever the simulator claims to have applied, status only echoes stamps this pilot sent, in order.
		#[test]
		fn the_echo_is_always_a_stamp_the_pilot_sent(
			steps in prop::collection::vec((1..5u64, any::<u32>(), prop::option::of(0..60u64)), 1..50)
		) {
			let mut teleop = teleop();
			let owner = viewer("ann", "one");
			// The stamp behind each cmd_seq, which counts from one.
			let mut sent = vec![];
			let (mut seq, mut newest) = (0, 0);
			for (tick, (gap, sent_ms, applied)) in steps.into_iter().enumerate() {
				seq += gap;
				// Alternate, so the idle timeout never ends the lease.
				let mut value = throttle(seq, (tick % 2) as f32);
				value["sent_ms"] = sent_ms.into();
				prop_assert_eq!(send(&mut teleop, &owner, value, at(tick as u64 * 100)), ["control"]);
				sent.push((seq, u64::from(sent_ms)));
				teleop.applied(applied);
				if let Some(applied) = applied && applied > newest && applied as usize <= sent.len() {
					newest = applied;
				}
				let expected = newest.checked_sub(1).map(|index| sent[index as usize]);
				let status = teleop.status();
				prop_assert_eq!(status.cmd_seq.zip(status.cmd_sent_ms), expected);
			}
		}
	}
}
