//! Model check for the viewer follower: publishers come, go, replace each other and stop
//! being readable, while slots are scarce.
//!
//! The seed is fixed so CI is deterministic. Stress with `PROPTEST_CASES` and `PROPTEST_RNG_SEED`.

use std::collections::{BTreeMap, BTreeSet};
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
	/// Departures still being handled. Each keeps its slot and its path.
	leaving: BTreeSet<String>,
	/// Hold the next departure of a path until the sender fires or drops.
	stalls: BTreeMap<String, oneshot::Receiver<()>>,
	/// Every read entered, in order.
	entered: Vec<Viewer>,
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
			if log.leaving.contains(&viewer.id) {
				log.violations.push(format!("{viewer:?} was read during a departure"));
			}
			log.entered.push(viewer.clone());
			log.most = log.most.max(log.reads.len() + log.leaving.len());
		}
		let _guard = Guard(self.clone(), viewer.clone());
		anyhow::ensure!(finished.await?, "the track failed");
		Ok(())
	}

	async fn left(&self, viewer: Viewer, _: Departure) {
		let stall = {
			let mut log = self.0.lock().unwrap();
			match log.reads.remove(&viewer.id) {
				Some(read) if read.viewer == viewer && read.dropped => {}
				_ => log.violations.push(format!("{viewer:?} left without a finished read")),
			}
			log.leaving.insert(viewer.id.clone());
			log.stalls.remove(&viewer.id)
		};
		if let Some(stall) = stall {
			let _ = stall.await;
		}
		// Releasing input takes a while, so cancellation can land in the middle.
		for _ in 0..3 {
			tokio::task::yield_now().await;
		}
		self.0.lock().unwrap().leaving.remove(&viewer.id);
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
	/// The waiting paths, longest first.
	queue: Vec<usize>,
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
			queue: Vec::new(),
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
		self.queue.retain(|path| self.states[*path] == State::Waiting);
		let reading = self.states.iter().filter(|state| **state == State::Reading).count();
		let free = self.max.map_or(usize::MAX, |max| max - reading);
		for path in self.queue.drain(..free.min(self.queue.len())) {
			self.states[path] = State::Reading;
		}
	}

	/// Another publisher serves the path: a read keeps its slot, and anything else queues.
	fn replaced(&mut self, path: usize) {
		if !matches!(self.states[path], State::Reading | State::Waiting) && PATHS[path] != "refused" {
			self.states[path] = State::Waiting;
			self.queue.push(path);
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

/// A follower of arbitrary paths, for the cases the model's few cannot show.
struct Crowd {
	origin: origin::Producer,
	handler: Handler,
	follower: tokio::task::JoinHandle<anyhow::Result<()>>,
}

impl Crowd {
	fn new(max_viewers: usize) -> Self {
		let (origin, driver) = origin::Producer::new(Default::default());
		tokio::spawn(moq_net::clock::run(driver));
		let handler = Handler::default();
		let (consumer, reads) = (origin.consume(), handler.clone());
		let max_viewers = Some(max_viewers);
		let follower = tokio::spawn(async move { ViewerFollower { max_viewers }.run(&consumer, reads).await });
		Self {
			origin,
			handler,
			follower,
		}
	}

	async fn announce(&self, path: &str) -> origin::Route {
		let route = self.origin.route(path, Default::default()).unwrap();
		self.settle().await;
		route
	}

	/// End the read at `path` while its publisher stays.
	async fn finish(&self, path: &str) {
		let finish = self
			.handler
			.0
			.lock()
			.unwrap()
			.reads
			.get_mut(path)
			.unwrap()
			.finish
			.take();
		finish.unwrap().send(true).unwrap();
		self.settle().await;
	}

	/// Hold the next departure of `path` until the sender drops.
	fn stall(&self, path: &str) -> oneshot::Sender<()> {
		let (release, stall) = oneshot::channel();
		self.handler.0.lock().unwrap().stalls.insert(path.into(), stall);
		release
	}

	/// The paths read since the last call, in order.
	fn entered(&self) -> Vec<String> {
		let mut log = self.handler.0.lock().unwrap();
		assert!(log.violations.is_empty(), "{:?}", log.violations);
		std::mem::take(&mut log.entered)
			.into_iter()
			.map(|viewer| viewer.id)
			.collect()
	}

	async fn settle(&self) {
		tokio::time::sleep(Duration::from_secs(1)).await;
	}
}

#[tokio::test(start_paused = true)]
async fn finished_paths_hold_no_task_yet_still_see_a_takeover() {
	const FINISHED: usize = 200;
	let crowd = Crowd::new(1);
	crowd.settle().await;
	let tasks = || tokio::runtime::Handle::current().metrics().num_alive_tasks();
	let idle = tasks();
	let mut announced = crowd.origin.consume().announced();
	let mut routes = Vec::new();
	let paths: Vec<_> = (0..FINISHED).map(|n| format!("viewer{n}")).collect();
	for path in &paths {
		routes.push(crowd.announce(path).await);
		crowd.finish(path).await;
		announced.next().await.unwrap();
	}
	assert_eq!(crowd.entered(), paths);
	assert_eq!(tasks(), idle, "finished paths cost a task");

	// Newest first, so the order can only come from the takeovers.
	for path in paths.iter().rev() {
		let takeover = crowd.announce(path).await;
		let served = crowd.handler.0.lock().unwrap().reads[path].viewer.identity.clone();
		assert_eq!(served, takeover.identity());
		assert_eq!(crowd.entered(), std::slice::from_ref(path));
		crowd.finish(path).await;
		routes.push(takeover);
	}
	assert!(
		tokio::time::timeout(Duration::from_secs(1), announced.next())
			.await
			.is_err(),
		"a takeover must be invisible to the announcements"
	);
	assert_eq!(tasks(), idle);

	// Withdrawing them all leaves nothing that could be read.
	drop(routes);
	crowd.settle().await;
	assert_eq!(tasks(), idle);
	assert!(crowd.entered().is_empty());
	assert!(!crowd.follower.is_finished());
}

#[tokio::test(start_paused = true)]
async fn slots_go_to_the_longest_waiting_path() {
	let crowd = Crowd::new(1);
	let _first = crowd.announce("m").await;
	let _z = crowd.announce("z").await;
	let y = crowd.announce("y").await;
	let _b = crowd.announce("b").await;
	// Leaving the queue gives up its place.
	y.withdraw();
	crowd.settle().await;
	let _y = crowd.announce("y").await;
	assert_eq!(crowd.entered(), ["m"]);

	// Early names keep arriving, and every one of them waits its turn.
	let mut churn = Vec::new();
	for (n, (reading, next)) in [("m", "z"), ("z", "b"), ("b", "y"), ("y", "a0")]
		.into_iter()
		.enumerate()
	{
		churn.push(crowd.announce(&format!("a{n}")).await);
		crowd.finish(reading).await;
		assert_eq!(crowd.entered(), [next]);
	}
}

#[tokio::test(start_paused = true)]
async fn a_stuck_departure_costs_only_its_own_slot() {
	let crowd = Crowd::new(2);
	// One departs for good, and another is replaced by a fresh announcement.
	let release = crowd.stall("a");
	let a = crowd.announce("a").await;
	let b = crowd.announce("b").await;
	assert_eq!(crowd.entered(), ["a", "b"]);
	a.withdraw();
	crowd.settle().await;

	let _c = crowd.announce("c").await;
	assert!(crowd.entered().is_empty(), "a departure keeps its slot");
	b.withdraw();
	crowd.settle().await;
	assert_eq!(crowd.entered(), ["c"], "the announcements kept flowing");

	// The path returns behind everyone else, and not before its departure is done.
	let _a = crowd.announce("a").await;
	crowd.finish("c").await;
	assert!(crowd.entered().is_empty());
	let _d = crowd.announce("d").await;
	assert_eq!(crowd.entered(), ["d"]);
	drop(release);
	crowd.settle().await;
	assert_eq!(crowd.entered(), ["a"]);
	assert_eq!(crowd.handler.0.lock().unwrap().most, 2);
}

#[tokio::test(start_paused = true)]
async fn announcement_flood_recovers_legitimate_viewer_once_capacity_frees() {
	let crowd = Crowd::new(2);
	crowd.settle().await;

	// Flood well past the bounded tracked-path limit while a legitimate viewer arrives mid-flood.
	let mut flood = Vec::new();
	for n in 0..400 {
		flood.push(crowd.origin.route(format!("flood-{n:04}"), Default::default()).unwrap());
	}
	crowd.settle().await;
	let _legit = crowd.origin.route("legit", Default::default()).unwrap();
	for n in 400..800 {
		flood.push(crowd.origin.route(format!("flood-{n:04}"), Default::default()).unwrap());
	}
	crowd.settle().await;

	assert_eq!(crowd.handler.0.lock().unwrap().most, 2);
	assert!(!crowd.handler.0.lock().unwrap().reads.contains_key("legit"));

	// Withdrawing the flood frees tracked slots and recovers the legitimate viewer.
	drop(flood);
	crowd.settle().await;

	let log = crowd.handler.0.lock().unwrap();
	assert!(log.violations.is_empty(), "{:?}", log.violations);
	assert!(log.reads.contains_key("legit"), "legitimate viewer was starved");
	assert_eq!(log.reads.len(), 1);
	assert!(!crowd.follower.is_finished());
}

#[tokio::test(start_paused = true)]
async fn silent_finished_flood_does_not_starve_legitimate_viewer() {
	let crowd = Crowd::new(4);
	crowd.settle().await;

	// Announce 260 silent paths (exceeding the 256-path cap for max_viewers=4) and never withdraw them.
	let _silent: Vec<_> = (0..260)
		.map(|n| {
			crowd
				.origin
				.route(format!("silent-{n:03}"), Default::default())
				.unwrap()
		})
		.collect();
	crowd.settle().await;
	let _legit = crowd.origin.route("zzz-legit", Default::default()).unwrap();
	crowd.settle().await;

	// Finish silent reads while leaving all 260 silent routes announced.
	for _ in 0..300 {
		if crowd.handler.0.lock().unwrap().reads.contains_key("zzz-legit") {
			break;
		}
		let active: Vec<String> = crowd
			.handler
			.0
			.lock()
			.unwrap()
			.reads
			.keys()
			.filter(|id| id.starts_with("silent-"))
			.cloned()
			.collect();
		assert!(!active.is_empty(), "stalled before admitting zzz-legit");
		for id in active {
			crowd.finish(&id).await;
		}
	}

	let log = crowd.handler.0.lock().unwrap();
	assert!(log.violations.is_empty(), "{:?}", log.violations);
	assert!(
		log.reads.contains_key("zzz-legit"),
		"legitimate viewer was locked out by finished silent routes"
	);
	assert!(!crowd.follower.is_finished());
}

#[tokio::test(start_paused = true)]
async fn unbounded_viewers_flood_caps_tasks_and_recovers_legitimate_viewer() {
	let (origin, driver) = origin::Producer::new(Default::default());
	tokio::spawn(moq_net::clock::run(driver));
	let handler = Handler::default();
	let (consumer, reads) = (origin.consume(), handler.clone());
	let follower = tokio::spawn(async move { ViewerFollower::default().run(&consumer, reads).await });
	tokio::time::sleep(Duration::from_secs(1)).await;

	// Default tracked cap is 1024; flood past it and announce a legitimate viewer while full.
	let mut flood = Vec::new();
	for n in 0..1200 {
		flood.push(origin.route(format!("flood-{n:04}"), Default::default()).unwrap());
	}
	tokio::time::sleep(Duration::from_secs(1)).await;
	let _legit = origin.route("legit", Default::default()).unwrap();
	for n in 1200..1500 {
		flood.push(origin.route(format!("flood-{n:04}"), Default::default()).unwrap());
	}
	tokio::time::sleep(Duration::from_secs(1)).await;

	{
		let log = handler.0.lock().unwrap();
		assert!(log.violations.is_empty(), "{:?}", log.violations);
		assert!(log.most <= 1024, "unbounded viewers exceeded path cap: {}", log.most);
		assert!(!log.reads.contains_key("legit"));
	}

	drop(flood);
	tokio::time::sleep(Duration::from_secs(1)).await;

	let log = handler.0.lock().unwrap();
	assert!(log.violations.is_empty(), "{:?}", log.violations);
	assert!(log.reads.contains_key("legit"), "legitimate viewer was starved");
	assert_eq!(log.reads.len(), 1);
	assert!(!follower.is_finished());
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
