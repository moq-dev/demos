//! Model checks for the lease and demand state machines: arbitrary operation sequences run
//! against small reference models, compared after every step.
//!
//! The seed is fixed so CI is deterministic. Stress with `PROPTEST_CASES` and `PROPTEST_RNG_SEED`.

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::task::{Context, Poll, Wake, Waker};
use std::time::Duration;

use kio::clock::Instant;
use moq_demos_common::{AcceptResult, DemandGate, Departure, ExclusiveLease, LeaseCommand, Viewer};
use proptest::prelude::*;
use proptest::test_runner::{Config, RngSeed};

const WATCHDOG: u64 = 1_000;
const IDLE: u64 = 30_000;
const HEARTBEAT: u64 = 250;

fn config(cases: u32) -> Config {
	let mut config = Config {
		failure_persistence: None,
		..Config::default()
	};
	if std::env::var_os("PROPTEST_CASES").is_none() {
		config.cases = cases;
	}
	if config.rng_seed == RngSeed::Random {
		config.rng_seed = RngSeed::Fixed(1);
	}
	config
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Input {
	Motion(u8),
	Estop,
	Reset,
	Respawn,
}

impl Input {
	fn command(self) -> LeaseCommand<u8> {
		match self {
			Self::Motion(id) => LeaseCommand::Motion(id),
			Self::Estop => LeaseCommand::Estop,
			Self::Reset => LeaseCommand::ResetEstop,
			Self::Respawn => LeaseCommand::Respawn,
		}
	}
}

#[derive(Clone, Debug)]
enum Op {
	Accept(usize, Input),
	/// Unchanged heartbeats, the only way past the idle deadline without tripping the watchdog.
	Hold(usize, Input, u64),
	Release(usize),
	Left(usize, bool),
	Advance(u64),
	Expire,
}

/// Two path IDs under three publishers each, so most pairs of viewers spoof one another.
fn viewers() -> Vec<Viewer> {
	["alice", "bob"]
		.into_iter()
		.flat_map(|id| {
			["one", "two", "three"].map(|identity| Viewer {
				id: id.into(),
				identity: identity.parse().unwrap(),
			})
		})
		.collect()
}

fn input() -> impl Strategy<Value = Input> {
	prop_oneof![
		4 => prop_oneof![Just(0), 0..3u8].prop_map(Input::Motion),
		2 => Just(Input::Estop),
		1 => Just(Input::Reset),
		1 => Just(Input::Respawn),
	]
}

fn op() -> impl Strategy<Value = Op> {
	// Favor one viewer, so sequences about a single publisher's lease get long enough to matter.
	let viewer = || prop_oneof![2 => Just(0), 3 => 0..6usize];
	prop_oneof![
		6 => (viewer(), input()).prop_map(|(v, i)| Op::Accept(v, i)),
		2 => (viewer(), input(), 1..130u64).prop_map(|(v, i, beats)| Op::Hold(v, i, beats)),
		1 => viewer().prop_map(Op::Release),
		2 => (viewer(), any::<bool>()).prop_map(|(v, replaced)| Op::Left(v, replaced)),
		3 => prop_oneof![
			Just(0), Just(HEARTBEAT), Just(WATCHDOG - 1), Just(WATCHDOG), Just(IDLE - 1), Just(IDLE), 0..2 * WATCHDOG
		].prop_map(Op::Advance),
		1 => Just(Op::Expire),
	]
}

struct Owner {
	viewer: usize,
	input: Input,
	/// The newest motion ignored since the stop.
	ignored: Option<Input>,
	heartbeat: u64,
	changed: u64,
	estopped: bool,
	replaced: bool,
}

#[derive(Default)]
struct Model {
	owner: Option<Owner>,
	/// What each idled-out viewer was still sending.
	idled: HashMap<usize, Vec<Input>>,
}

impl Model {
	fn expire(&mut self, now: u64) -> bool {
		let Some(owner) = &self.owner else { return false };
		let idle = now - owner.changed >= IDLE;
		if !idle && now - owner.heartbeat < WATCHDOG {
			return false;
		}
		if idle && !owner.replaced {
			self.idled.insert(
				owner.viewer,
				[Some(owner.input), owner.ignored].into_iter().flatten().collect(),
			);
		}
		self.owner = None;
		true
	}

	fn release(&mut self, viewer: usize) -> bool {
		self.idled.remove(&viewer);
		self.owner.take_if(|owner| owner.viewer == viewer).is_some()
	}

	fn left(&mut self, viewer: usize, replaced: bool) -> bool {
		if !replaced {
			return self.release(viewer);
		}
		self.idled.remove(&viewer);
		if let Some(owner) = self.owner.as_mut().filter(|owner| owner.viewer == viewer) {
			owner.replaced = true;
		}
		false
	}

	fn idled(&self, viewer: usize, input: Input) -> bool {
		self.idled.get(&viewer).is_some_and(|inputs| inputs.contains(&input))
	}

	fn accept(&mut self, viewer: usize, input: Input, now: u64) -> AcceptResult {
		let expired = self.expire(now);
		let applied = self.apply(viewer, input, now);
		AcceptResult { expired, applied }
	}

	fn apply(&mut self, viewer: usize, input: Input, now: u64) -> bool {
		if self.owner.is_none() {
			if self.idled(viewer, input) {
				return false;
			}
			self.idled.remove(&viewer);
			self.owner = Some(Owner {
				viewer,
				input,
				ignored: None,
				heartbeat: now,
				changed: now,
				estopped: false,
				replaced: false,
			});
		}
		let owner = self.owner.as_mut().unwrap();
		if owner.viewer != viewer {
			return false;
		}
		(owner.heartbeat, owner.replaced) = (now, false);
		if owner.estopped && matches!(input, Input::Motion(_)) {
			owner.ignored = Some(input);
			return false;
		}
		if owner.input != input {
			owner.changed = now;
		}
		owner.input = input;
		match input {
			Input::Motion(_) => {}
			Input::Estop => owner.estopped = true,
			Input::Reset | Input::Respawn => (owner.estopped, owner.ignored) = (false, None),
		}
		true
	}
}

/// The lease and its model in lockstep.
struct Harness {
	viewers: Vec<Viewer>,
	lease: ExclusiveLease<u8>,
	model: Model,
	now: u64,
}

impl Harness {
	fn now(&self) -> Instant {
		Instant::ZERO.saturating_add(Duration::from_millis(self.now))
	}

	fn accept(&mut self, viewer: usize, input: Input) -> Result<(), TestCaseError> {
		let mut before = (self.lease.pilot().cloned(), self.lease.estopped());
		let expected = self.model.accept(viewer, input, self.now);
		let result = self.lease.accept(&self.viewers[viewer], input.command(), self.now());
		prop_assert_eq!(result, expected);
		if result.expired {
			prop_assert!(before.0.is_some(), "a free lease expired");
			before = (None, false);
			if !result.applied {
				self.handed_back()?;
			}
		}
		let accepted = result.applied;
		let idled = self.model.idled(viewer, input);
		let after = (self.lease.pilot().cloned(), self.lease.estopped());
		match &before.0 {
			Some(owner) if *owner != self.viewers[viewer] => {
				prop_assert!(!accepted, "a spoofed command was accepted");
				prop_assert_eq!(after, before, "a spoofed command changed the lease");
			}
			None if idled => {
				prop_assert!(!accepted, "an unchanged heartbeat reclaimed an idle lease");
				prop_assert_eq!(after.0, None);
			}
			_ => {}
		}
		self.check()
	}

	fn expire(&mut self) -> Result<(), TestCaseError> {
		let expired = self.lease.expire(self.now());
		prop_assert_eq!(expired, self.model.expire(self.now));
		if expired {
			self.handed_back()?;
		}
		prop_assert!(!self.lease.expire(self.now()), "a lease expired twice");
		self.check()
	}

	fn handed_back(&self) -> Result<(), TestCaseError> {
		prop_assert_eq!(self.lease.pilot(), None);
		prop_assert!(!self.lease.estopped(), "a stop outlived its lease");
		Ok(())
	}

	fn end(&mut self, viewer: usize, end: Op) -> Result<(), TestCaseError> {
		let before = (self.lease.pilot().cloned(), self.lease.estopped());
		let who = self.viewers[viewer].clone();
		let (ended, expected) = match end {
			Op::Left(_, true) => (
				self.lease.left(&who, Departure::Replaced),
				self.model.left(viewer, true),
			),
			Op::Left(_, false) => (
				self.lease.left(&who, Departure::Disconnected),
				self.model.left(viewer, false),
			),
			_ => (self.lease.release(&who), self.model.release(viewer)),
		};
		prop_assert_eq!(ended, expected);
		if ended {
			prop_assert_eq!(before.0, Some(who), "only the owner can end a lease");
			self.handed_back()?;
		} else {
			prop_assert_eq!((self.lease.pilot().cloned(), self.lease.estopped()), before);
		}
		self.check()
	}

	fn check(&self) -> Result<(), TestCaseError> {
		let owner = self.model.owner.as_ref();
		prop_assert_eq!(self.lease.pilot(), owner.map(|owner| &self.viewers[owner.viewer]));
		prop_assert_eq!(self.lease.estopped(), owner.is_some_and(|owner| owner.estopped));
		Ok(())
	}

	fn step(&mut self, op: Op) -> Result<(), TestCaseError> {
		match op {
			Op::Accept(viewer, input) => self.accept(viewer, input),
			Op::Hold(viewer, input, beats) => {
				for _ in 0..beats {
					self.accept(viewer, input)?;
					self.now += HEARTBEAT;
				}
				Ok(())
			}
			Op::Release(viewer) | Op::Left(viewer, _) => self.end(viewer, op),
			Op::Advance(ms) => {
				self.now += ms;
				Ok(())
			}
			Op::Expire => self.expire(),
		}
	}
}

#[derive(Default)]
struct Woken(AtomicBool);

impl Wake for Woken {
	fn wake(self: Arc<Self>) {
		self.0.store(true, Ordering::Release);
	}
}

#[derive(Clone, Debug)]
enum Watch {
	Join(usize),
	Leave(usize),
	/// End a track, which ends the producer.
	Close(usize),
	/// Start a fresh wait on the same gate, as the next frame of a producer does.
	Restart,
}

fn watch() -> impl Strategy<Value = Watch> {
	prop_oneof![
		3 => (0..3usize).prop_map(Watch::Join),
		4 => (0..3usize).prop_map(Watch::Leave),
		1 => (0..3usize).prop_map(Watch::Close),
		1 => Just(Watch::Restart),
	]
}

/// A producer's track, or one still reserved, which can end with a reason of its own.
enum Track {
	Live(moq_net::track::Producer),
	Reserved(moq_net::track::Request),
}

impl Track {
	fn demand(&self) -> moq_net::track::Demand {
		match self {
			Self::Live(track) => track.demand(),
			Self::Reserved(track) => track.demand(),
		}
	}

	fn close(self) {
		match self {
			Self::Live(track) => drop(track),
			Self::Reserved(track) => track.reject(moq_net::Error::Closed),
		}
	}
}

proptest! {
	#![proptest_config(config(512))]

	#[test]
	fn lease_matches_its_model(ops in prop::collection::vec(op(), 1..60)) {
		let mut harness = Harness {
			viewers: viewers(),
			lease: ExclusiveLease::default(),
			model: Model::default(),
			now: 0,
		};
		for op in ops {
			harness.step(op)?;
		}
	}

	/// However a stopped pilot mixes stops and motion, the lease ends thirty seconds after the
	/// stop, and neither of the commands it was still sending takes it back.
	#[test]
	fn motion_while_stopped_never_extends_the_lease(
		beats in prop::collection::vec((prop::option::of(0..3u8), 1..WATCHDOG), 1..200)
	) {
		let viewer = &viewers()[0];
		let mut lease = ExclusiveLease::default();
		let at = |ms| Instant::ZERO.saturating_add(Duration::from_millis(ms));
		prop_assert!(lease.accept(viewer, LeaseCommand::Estop, at(0)).applied);
		let (mut now, mut latest) = (0, None);
		for (motion, gap) in beats.into_iter().cycle() {
			if now + gap >= IDLE {
				break;
			}
			now += gap;
			let command = motion.map_or(LeaseCommand::Estop, LeaseCommand::Motion);
			let result = lease.accept(viewer, command, at(now));
			prop_assert_eq!(result, AcceptResult { expired: false, applied: motion.is_none() });
			prop_assert!(lease.estopped());
			latest = motion.or(latest);
		}
		prop_assert!(!lease.expire(at(IDLE - 1)));
		let mut expired = true;
		for command in [Some(LeaseCommand::Estop), latest.map(LeaseCommand::Motion)].into_iter().flatten() {
			prop_assert_eq!(lease.accept(viewer, command, at(IDLE)), AcceptResult { expired, applied: false });
			expired = false;
		}
		prop_assert_eq!(lease.pilot(), None);
	}

	#[test]
	fn gate_matches_its_tracks(
		reserved in prop::collection::vec(any::<bool>(), 0..4),
		ops in prop::collection::vec(watch(), 1..60),
	) {
		let broadcast = moq_net::broadcast::Info::new().produce();
		let consumer = broadcast.consume();
		let mut tracks: Vec<_> = reserved.iter().enumerate().map(|(i, reserved)| {
			let name = format!("{i}");
			Some(if *reserved {
				Track::Reserved(broadcast.reserve_track(name).unwrap())
			} else {
				Track::Live(broadcast.create_track(name, None).unwrap())
			})
		}).collect();
		let mut gate = DemandGate::new(tracks.iter().flatten().map(|track| track.demand()));
		let mut watchers: Vec<Vec<_>> = tracks.iter().map(|_| Vec::new()).collect();
		let woken = Arc::new(Woken::default());
		let waker = Waker::from(woken.clone());
		let mut context = Context::from_waker(&waker);
		let mut ops = ops.into_iter();
		// Each pass is one wait, kept pending across ops while nobody watches.
		'wait: loop {
			let mut wait = Box::pin(gate.wait());
			let mut parked = false;
			loop {
				// The first track that is closed or watched decides. With no tracks, nothing ever does.
				let expected = tracks.iter().zip(&reserved).zip(&watchers).find_map(|((track, reserved), watchers)| match track {
					None => Some(if *reserved { "closed" } else { "dropped" }),
					Some(_) => (!watchers.is_empty()).then_some("watched"),
				});
				if parked && expected.is_some() {
					prop_assert!(woken.0.load(Ordering::Acquire), "a join or close did not wake the parked gate");
				}
				woken.0.store(false, Ordering::Release);
				let polled = match wait.as_mut().poll(&mut context) {
					Poll::Ready(Ok(())) => Some("watched"),
					Poll::Ready(Err(moq_net::Error::Closed)) => Some("closed"),
					Poll::Ready(Err(moq_net::Error::Dropped)) => Some("dropped"),
					Poll::Ready(Err(err)) => return Err(TestCaseError::fail(format!("{err}"))),
					Poll::Pending => None,
				};
				prop_assert_eq!(polled, expected);
				parked = expected.is_none();
				let Some(op) = ops.next() else { break 'wait };
				match op {
					Watch::Join(track) => if let Some(Some(_)) = tracks.get(track) {
						watchers[track].push(consumer.track(&format!("{track}")).unwrap().subscribe(None));
					},
					Watch::Leave(track) => drop(watchers.get_mut(track).and_then(Vec::pop)),
					Watch::Close(track) => if let Some(track) = tracks.get_mut(track).and_then(Option::take) {
						track.close();
					},
					Watch::Restart => continue 'wait,
				}
				if !parked {
					// The last wait completed, so the next poll needs a new one.
					continue 'wait;
				}
			}
		}
	}
}
