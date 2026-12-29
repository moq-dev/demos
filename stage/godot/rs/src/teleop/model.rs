//! Model check for the messages a lease turns into. `moq-demos-common` checks the lease itself.
//! This drives a stand-in scene and asserts it never keeps motion or a stop its pilot lost.

use proptest::prelude::*;
use proptest::test_runner::{Config, RngSeed};

use super::*;

/// A fixed seed keeps CI deterministic. Stress with `PROPTEST_CASES` and `PROPTEST_RNG_SEED`.
fn config() -> Config {
	let mut config = Config {
		failure_persistence: None,
		..Config::default()
	};
	if config.rng_seed == RngSeed::Random {
		config.rng_seed = RngSeed::Fixed(1);
	}
	config
}

#[derive(Clone, Debug)]
enum Op {
	/// This many heartbeats of one command, enough of which reach the idle deadline.
	Send(usize, Value, u64),
	Left(usize, bool),
	Advance(u64),
}

fn command() -> impl Strategy<Value = Value> {
	prop_oneof![
		5 => prop_oneof![Just(0.5), Just(1.)].prop_map(|linear| json!({"type":"drive","linear":linear,"angular":0.})),
		2 => Just(json!({"type":"estop"})),
		1 => Just(json!({"type":"reset_estop"})),
		1 => Just(json!({"type":"respawn"})),
	]
}

fn op() -> impl Strategy<Value = Op> {
	let viewer = || 0..4usize;
	let beats = prop_oneof![4 => Just(1), 1 => 1..130u64];
	prop_oneof![
		5 => (viewer(), command(), beats).prop_map(|(viewer, command, beats)| Op::Send(viewer, command, beats)),
		1 => (viewer(), any::<bool>()).prop_map(|(viewer, replaced)| Op::Left(viewer, replaced)),
		2 => prop_oneof![Just(999), Just(1_000), Just(30_000), 0..1_500u64].prop_map(Op::Advance),
	]
}

/// `_handle` in stage.gd: the pilot, whether it is stopped, and any drive in effect.
#[derive(Default)]
struct Scene {
	pilot: Option<Viewer>,
	stopped: bool,
	drive: Option<Value>,
}

#[derive(Default)]
struct Harness {
	rover: Agent,
	scene: Scene,
	now: u64,
	sequence: u64,
}

impl Harness {
	fn now(&self) -> Instant {
		Instant::ZERO.saturating_add(Duration::from_millis(self.now))
	}

	fn check(&self) -> Result<(), TestCaseError> {
		let status = self.rover.status();
		prop_assert_eq!(self.rover.lease.pilot(), self.scene.pilot.as_ref());
		prop_assert_eq!(status["estopped"] == true, self.scene.stopped);
		if self.scene.pilot.is_none() {
			prop_assert_eq!(status, json!({"mode":"autonomous"}));
			prop_assert!(!self.scene.stopped, "a stop outlived its lease");
			prop_assert_eq!(&self.scene.drive, &None, "a drive outlived its lease");
		}
		Ok(())
	}

	/// The engine loop expires every agent before it applies an event.
	fn expire(&mut self) -> Result<(), TestCaseError> {
		if self.rover.expire(self.now()) {
			self.scene = Scene::default();
		}
		self.check()
	}

	fn send(&mut self, viewer: &Viewer, mut command: Value) -> Result<(), TestCaseError> {
		self.expire()?;
		self.sequence += 1;
		command["sequence"] = self.sequence.into();
		command["timestamps"] = json!([{"label":"sent","ts":self.now}]);
		let action = Control::Drive.parse(command, &mut 0).unwrap();
		let message = self
			.rover
			.apply("rover", Event::Command(viewer.clone(), action), self.now());
		if let Some(message) = message {
			prop_assert!(
				self.scene.pilot.as_ref().is_none_or(|pilot| pilot == viewer),
				"a spoofed command reached the scene"
			);
			self.scene.pilot = Some(viewer.clone());
			self.scene.drive = None;
			match message["kind"].as_str().unwrap() {
				"drive" => {
					prop_assert!(!self.scene.stopped, "a drive while stopped");
					self.scene.drive = Some(message["values"].clone());
				}
				"estop" => self.scene.stopped = true,
				_ => self.scene.stopped = false,
			}
		}
		self.check()
	}

	fn step(&mut self, op: Op) -> Result<(), TestCaseError> {
		// The same pilot ID under two publishers, twice.
		let viewer = |index: usize| Viewer {
			id: ["rover/ann", "rover/bob"][index / 2].into(),
			identity: ["one", "two"][index % 2].parse().unwrap(),
		};
		match op {
			Op::Send(index, command, beats) => {
				for _ in 0..beats {
					self.send(&viewer(index), command.clone())?;
					self.now += HEARTBEAT.as_millis() as u64;
				}
				Ok(())
			}
			Op::Left(index, replaced) => {
				self.expire()?;
				let reason = if replaced {
					Departure::Replaced
				} else {
					Departure::Disconnected
				};
				let viewer = viewer(index);
				let ends = !replaced && self.scene.pilot.as_ref() == Some(&viewer);
				let message = self.rover.apply("rover", Event::Left(viewer, reason), self.now());
				prop_assert_eq!(message, ends.then(|| release("rover")));
				if ends {
					self.scene = Scene::default();
				}
				self.check()
			}
			Op::Advance(ms) => {
				self.now += ms;
				self.expire()
			}
		}
	}
}

proptest! {
	#![proptest_config(config())]

	#[test]
	fn the_scene_never_outlives_its_pilot(ops in prop::collection::vec(op(), 1..60)) {
		let mut harness = Harness::default();
		for op in ops {
			harness.step(op)?;
		}
	}
}
