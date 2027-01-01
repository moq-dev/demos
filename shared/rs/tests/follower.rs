//! Model check for the viewer follower: publishers come, go, replace each other and stop
//! being readable, while slots are scarce.
//!
//! The seed is fixed so CI is deterministic. Stress with `PROPTEST_CASES` and `PROPTEST_RNG_SEED`.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use moq_demos_common::{Departure, Viewer, ViewerFollower, ViewerHandler};
use moq_net::{broadcast, origin};
use proptest::prelude::*;
use proptest::test_runner::{Config, RngSeed};
use tokio::sync::oneshot;

/// The last is refused by `accepts`.
const PATHS: [&str; 5] = ["a", "b", "c", "d", "refused"];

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
	Announce(usize),
	/// Withdraw the newest publisher, or the oldest, which may be serving nobody.
	Withdraw(usize, bool),
	/// End the read at this path, cleanly or not, while its publisher stays.
	Finish(usize, bool),
}

fn op() -> impl Strategy<Value = Op> {
	let path = || 0..PATHS.len();
	prop_oneof![
		4 => path().prop_map(Op::Announce),
		3 => (path(), prop::bool::weighted(0.7)).prop_map(|(path, newest)| Op::Withdraw(path, newest)),
		3 => (path(), any::<bool>()).prop_map(|(path, clean)| Op::Finish(path, clean)),
	]
}

struct Read {
	viewer: Viewer,
	dropped: bool,
	finish: Option<oneshot::Sender<bool>>,
}

#[derive(Default)]
struct Log {
	/// Entered and not yet released.
	reads: BTreeMap<String, Read>,
	most: usize,
	violations: Vec<String>,
}

#[derive(Clone, Default)]
struct Handler(Arc<Mutex<Log>>);

struct Guard(Handler, Viewer);

impl Drop for Guard {
	fn drop(&mut self) {
		let mut log = self.0.0.lock().unwrap();
		match log.reads.get_mut(&self.1.id) {
			Some(read) if read.viewer == self.1 => read.dropped = true,
			_ => log.violations.push(format!("{:?} was released mid-read", self.1)),
		}
	}
}

impl ViewerHandler for Handler {
	fn accepts(&self, path: &moq_net::Path) -> bool {
		path.as_str() != "refused"
	}

	async fn read(&self, viewer: &Viewer, _broadcast: broadcast::Consumer) -> anyhow::Result<()> {
		let (finish, finished) = oneshot::channel();
		{
			let mut log = self.0.lock().unwrap();
			let read = Read {
				viewer: viewer.clone(),
				dropped: false,
				finish: Some(finish),
			};
			if let Some(old) = log.reads.insert(viewer.id.clone(), read) {
				log.violations.push(format!("{:?} was never released", old.viewer));
			}
			if viewer.id == "refused" {
				log.violations.push("read a refused path".into());
			}
			log.most = log.most.max(log.reads.len());
		}
		let _guard = Guard(self.clone(), viewer.clone());
		anyhow::ensure!(finished.await?, "the track failed");
		Ok(())
	}

	async fn left(&self, viewer: Viewer, _: Departure) {
		{
			let mut log = self.0.lock().unwrap();
			match log.reads.remove(&viewer.id) {
				Some(read) if read.viewer == viewer && read.dropped => {}
				_ => log.violations.push(format!("{viewer:?} left without a finished read")),
			}
		}
		// Releasing input takes a while, so cancellation can land in the middle.
		for _ in 0..3 {
			tokio::task::yield_now().await;
		}
	}
}

/// The model's view of one path.
#[derive(Clone, Copy, Debug, PartialEq)]
enum State {
	Absent,
	Waiting,
	Reading,
	Finished,
}

struct Harness {
	origin: origin::Producer,
	handler: Handler,
	follower: tokio::task::JoinHandle<anyhow::Result<()>>,
	max: Option<usize>,
	routes: [Vec<origin::Route>; PATHS.len()],
	states: [State; PATHS.len()],
}

impl Harness {
	fn new(max: Option<usize>) -> Self {
		let (origin, driver) = origin::Producer::new(Default::default());
		tokio::spawn(moq_net::clock::run(driver));
		let handler = Handler::default();
		let (consumer, reads) = (origin.consume(), handler.clone());
		let follower = tokio::spawn(async move { ViewerFollower { max_viewers: max }.run(&consumer, reads).await });
		Self {
			origin,
			handler,
			follower,
			max,
			routes: Default::default(),
			states: [State::Absent; PATHS.len()],
		}
	}

	fn apply(&mut self, op: &Op) {
		match *op {
			Op::Announce(path) => {
				self.routes[path].push(self.origin.route(PATHS[path], Default::default()).unwrap());
				self.replaced(path);
			}
			Op::Withdraw(path, newest) => {
				let routes = &mut self.routes[path];
				if routes.is_empty() {
					return;
				}
				let serving = newest || routes.len() == 1;
				routes.remove(if newest { routes.len() - 1 } else { 0 }).withdraw();
				if routes.is_empty() {
					self.states[path] = State::Absent;
				} else if serving {
					self.replaced(path);
				}
			}
			Op::Finish(path, clean) => {
				let mut log = self.handler.0.lock().unwrap();
				let finish = log.reads.get_mut(PATHS[path]).and_then(|read| read.finish.take());
				if let Some(finish) = finish {
					let _ = finish.send(clean);
					self.states[path] = State::Finished;
				}
			}
		}
		for path in 0..PATHS.len() {
			let reading = self.states.iter().filter(|state| **state == State::Reading).count();
			if self.states[path] == State::Waiting && self.max.is_none_or(|max| reading < max) {
				self.states[path] = State::Reading;
			}
		}
	}

	/// Another publisher serves the path: a read keeps its slot, and anything else queues.
	fn replaced(&mut self, path: usize) {
		if self.states[path] != State::Reading && PATHS[path] != "refused" {
			self.states[path] = State::Waiting;
		}
	}

	/// Paused time only advances once every task is idle.
	async fn settle(&self) {
		tokio::time::sleep(Duration::from_secs(1)).await;
	}

	fn safe(&self) -> Result<(), TestCaseError> {
		let log = self.handler.0.lock().unwrap();
		prop_assert!(log.violations.is_empty(), "{:?}", log.violations);
		prop_assert!(self.max.is_none_or(|max| log.most <= max), "{} slots used", log.most);
		prop_assert!(!self.follower.is_finished(), "the follower stopped");
		Ok(())
	}

	/// Exactly the publishers the model admits are being read.
	fn matches(&self) -> Result<(), TestCaseError> {
		self.safe()?;
		let log = self.handler.0.lock().unwrap();
		let actual: Vec<_> = log.reads.values().map(|read| read.viewer.clone()).collect();
		let expected: Vec<_> = (0..PATHS.len())
			.filter(|path| self.states[*path] == State::Reading)
			.map(|path| Viewer {
				id: PATHS[path].into(),
				identity: self.routes[path].last().unwrap().identity(),
			})
			.collect();
		prop_assert_eq!(actual, expected, "{:?}", self.states);
		Ok(())
	}

	/// Whatever happened before, every read is released and every slot can be used again.
	async fn recovers(&mut self) -> Result<(), TestCaseError> {
		for path in 0..PATHS.len() {
			while !self.routes[path].is_empty() {
				self.apply(&Op::Withdraw(path, true));
			}
		}
		self.settle().await;
		self.matches()?;
		for path in 0..PATHS.len() {
			self.apply(&Op::Announce(path));
		}
		self.settle().await;
		self.matches()
	}
}

fn run(test: impl Future<Output = Result<(), TestCaseError>>) -> Result<(), TestCaseError> {
	tokio::runtime::Builder::new_current_thread()
		.enable_time()
		.start_paused(true)
		.build()
		.unwrap()
		.block_on(test)
}

proptest! {
	#![proptest_config(config())]

	#[test]
	fn follower_matches_its_model(
		max in prop::option::of(0..4usize),
		ops in prop::collection::vec(op(), 1..40),
	) {
		run(async {
			let mut harness = Harness::new(max);
			for op in ops {
				harness.apply(&op);
				harness.settle().await;
				harness.matches()?;
			}
			harness.recovers().await
		})?;
	}

	/// Ops land while earlier ones are still being handled, so only what always holds is checked.
	#[test]
	fn reads_and_departures_pair_up_under_races(
		max in prop::option::of(1..4usize),
		ops in prop::collection::vec((op(), 0..12usize), 1..60),
	) {
		run(async {
			let mut harness = Harness::new(max);
			for (op, yields) in ops {
				harness.apply(&op);
				for _ in 0..yields {
					tokio::task::yield_now().await;
				}
				harness.safe()?;
			}
			harness.recovers().await
		})?;
	}
}
