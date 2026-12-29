//! Model check for the commands a lease turns into. `moq-demos-common` checks the lease itself.
//! This drives a stand-in simulator and asserts it never keeps motion or a stop its pilot lost.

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
	Input(usize, Action),
	/// Unchanged heartbeats, enough of which reach the idle deadline.
	Hold(usize, Action, u64),
	Left(usize, bool),
	Advance(u64),
	Expire,
	Park,
	/// The simulator reports the last command it applied.
	Applied,
}

fn action() -> impl Strategy<Value = Action> {
	prop_oneof![
		5 => prop_oneof![Just(0.), Just(1.)].prop_map(|linear| Action::Control(Motion::Robot { linear, angular: 0. })),
		2 => Just(Action::Estop { active: true }),
		1 => Just(Action::Estop { active: false }),
		1 => Just(Action::Respawn),
		1 => Just(Action::Release),
	]
}

fn op() -> impl Strategy<Value = Op> {
	let viewer = || 0..4usize;
	prop_oneof![
		8 => (viewer(), action()).prop_map(|(viewer, action)| Op::Input(viewer, action)),
		2 => (viewer(), action(), 1..130u64).prop_map(|(viewer, action, beats)| Op::Hold(viewer, action, beats)),
		2 => (viewer(), any::<bool>()).prop_map(|(viewer, replaced)| Op::Left(viewer, replaced)),
		3 => prop_oneof![Just(999), Just(1_000), Just(30_000), 0..1_500u64].prop_map(Op::Advance),
		2 => Just(Op::Expire),
		1 => Just(Op::Park),
		2 => Just(Op::Applied),
	]
}

/// What the simulator holds after obeying each command literally.
#[derive(Default)]
struct Sim {
	motion: Option<Motion>,
	stopped: bool,
	cmd_seq: Option<u64>,
}

struct Harness {
	teleop: Teleop,
	sim: Sim,
	now: u64,
	seq: u64,
}

impl Harness {
	fn now(&self) -> Instant {
		Instant::ZERO.saturating_add(Duration::from_millis(self.now))
	}

	fn obey(&mut self, commands: Vec<Command>) -> Result<(), TestCaseError> {
		for command in commands {
			match command {
				Command::Control { cmd_seq, motion, .. } => {
					prop_assert!(!self.sim.stopped, "motion while stopped");
					prop_assert!(self.sim.cmd_seq < Some(cmd_seq), "command {cmd_seq} was reused");
					(self.sim.motion, self.sim.cmd_seq) = (Some(motion), Some(cmd_seq));
				}
				Command::Estop { active, .. } => {
					self.sim.stopped = active;
					self.sim.motion = None;
				}
				Command::Respawn { .. } => self.sim.motion = None,
				Command::Release { .. } => {
					prop_assert!(!self.sim.stopped, "released while stopped");
					self.sim.motion = None;
				}
				Command::Park { .. } => prop_assert!(false, "a lease cannot park the fleet"),
			}
		}
		let status = self.teleop.status();
		prop_assert_eq!(status.estopped, self.sim.stopped);
		if status.mode == status::Mode::Autonomous {
			prop_assert_eq!(self.sim.motion, None, "motion outlived its lease");
			prop_assert!(!status.estopped, "a stop outlived its lease");
			prop_assert_eq!(
				(status.driver_id, status.cmd_seq, status.cmd_sent_ms),
				(None, None, None)
			);
		}
		Ok(())
	}

	fn input(&mut self, viewer: &Viewer, action: Action) -> Result<(), TestCaseError> {
		self.seq += 1;
		let input = Input {
			seq: self.seq,
			sent_ms: self.now,
			action,
		};
		let owner = self.teleop.lease.pilot().cloned();
		let commands = self.teleop.apply(Event::Command(viewer.clone(), input), self.now());
		if owner.is_some_and(|owner| owner != *viewer) {
			// Not expired beforehand, so a lapsed lease must be handed back in the same call.
			let released = commands
				.iter()
				.any(|command| matches!(command, Command::Release { .. }));
			prop_assert!(commands.is_empty() || released, "a spoofed input became a command");
		}
		self.obey(commands)
	}

	fn step(&mut self, op: Op) -> Result<(), TestCaseError> {
		// The same driver ID under two publishers, twice.
		let viewer = |index: usize| Viewer {
			id: ["car1/ann", "car1/bob"][index / 2].into(),
			identity: ["one", "two"][index % 2].parse().unwrap(),
		};
		match op {
			Op::Input(index, action) => self.input(&viewer(index), action),
			Op::Hold(index, action, beats) => {
				for _ in 0..beats {
					self.input(&viewer(index), action)?;
					self.now += HEARTBEAT.as_millis() as u64;
				}
				Ok(())
			}
			Op::Left(index, replaced) => {
				let reason = if replaced {
					Departure::Replaced
				} else {
					Departure::Disconnected
				};
				let who = viewer(index);
				let commands = self.teleop.apply(Event::Left(who.clone(), reason), self.now());
				if !replaced {
					prop_assert_ne!(self.teleop.lease.pilot(), Some(&who), "a lease outlived its pilot");
				}
				self.obey(commands)
			}
			Op::Advance(ms) => {
				self.now += ms;
				Ok(())
			}
			Op::Expire => {
				let commands = self.teleop.expire(self.now());
				self.obey(commands)
			}
			Op::Park => {
				let commands = self.teleop.park();
				prop_assert_eq!(self.teleop.lease.pilot(), None);
				self.obey(commands)
			}
			Op::Applied => {
				self.teleop.applied(self.sim.cmd_seq);
				self.obey(Vec::new())
			}
		}
	}
}

proptest! {
	#![proptest_config(config())]

	#[test]
	fn the_simulator_never_outlives_its_pilot(ops in prop::collection::vec(op(), 1..60)) {
		let mut harness = Harness {
			teleop: Teleop::new("car1".into(), Duration::from_secs(1), Duration::from_secs(30)),
			sim: Sim::default(),
			now: 0,
			seq: 0,
		};
		for op in ops {
			harness.step(op)?;
		}
	}
}
