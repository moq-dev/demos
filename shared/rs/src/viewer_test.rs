use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use moq_net::{Path, broadcast, origin};
use proptest::prelude::*;
use proptest::test_runner::{Config, RngSeed};
use tokio::sync::oneshot;

use super::{
	Counts, DEFAULT_MAX_PATHS, Departure, MIN_BOUNDED_PATHS, Viewer, ViewerFollower, ViewerHandler, default_max_paths,
};

struct Read {
	viewer: Viewer,
	dropped: bool,
	finish: Option<oneshot::Sender<bool>>,
}

#[derive(Default)]
struct Log {
	reads: BTreeMap<String, Read>,
	leaving: BTreeSet<String>,
	stalls: BTreeMap<String, oneshot::Receiver<()>>,
	entered: Vec<Viewer>,
	departed: Vec<(String, Departure)>,
	panic_on: Option<String>,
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
	fn accepts(&self, path: &Path) -> bool {
		path.as_str() != "refused"
	}

	async fn read(&self, viewer: &Viewer, _broadcast: broadcast::Consumer) -> anyhow::Result<()> {
		if self.0.lock().unwrap().panic_on.as_deref() == Some(viewer.id.as_str()) {
			panic!("intentional test panic for {}", viewer.id);
		}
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

	async fn left(&self, viewer: Viewer, reason: Departure) {
		let stall = {
			let mut log = self.0.lock().unwrap();
			match log.reads.remove(&viewer.id) {
				Some(read) if read.viewer == viewer && read.dropped => {}
				_ => log.violations.push(format!("{viewer:?} left without a finished read")),
			}
			log.leaving.insert(viewer.id.clone());
			log.departed.push((viewer.id.clone(), reason));
			log.stalls.remove(&viewer.id)
		};
		if let Some(stall) = stall {
			let _ = stall.await;
		}
		for _ in 0..3 {
			tokio::task::yield_now().await;
		}
		self.0.lock().unwrap().leaving.remove(&viewer.id);
	}
}

#[derive(Default)]
struct Peaks {
	ids: usize,
	bindings: usize,
	watches: usize,
	tracked: usize,
	waiting: usize,
	ever_overflowed: bool,
	last: Option<Counts>,
}

struct Harness {
	origin: origin::Producer,
	handler: Handler,
	peaks: Arc<Mutex<Peaks>>,
	follower: tokio::task::JoinHandle<anyhow::Result<()>>,
	max_paths: usize,
}

impl Harness {
	fn new(max_viewers: Option<usize>, max_paths: usize) -> Self {
		let (origin, driver) = origin::Producer::new(Default::default());
		tokio::spawn(moq_net::clock::run(driver));
		let handler = Handler::default();
		let peaks = Arc::new(Mutex::new(Peaks::default()));
		let (consumer, reads, record) = (origin.consume(), handler.clone(), peaks.clone());
		let follower = tokio::spawn(async move {
			ViewerFollower { max_viewers }
				.run_with_max_paths(max_paths, &consumer, reads, move |counts| {
					assert_eq!(counts.ids, counts.bindings);
					assert_eq!(counts.ids, counts.tracked);
					assert!(counts.ids <= max_paths);
					assert!(counts.waiting <= max_paths);
					assert!(counts.watches <= max_paths);
					let mut peaks = record.lock().unwrap();
					peaks.ids = peaks.ids.max(counts.ids);
					peaks.bindings = peaks.bindings.max(counts.bindings);
					peaks.watches = peaks.watches.max(counts.watches);
					peaks.tracked = peaks.tracked.max(counts.tracked);
					peaks.waiting = peaks.waiting.max(counts.waiting);
					peaks.ever_overflowed |= counts.overflowed;
					peaks.last = Some(counts);
				})
				.await
		});
		Self {
			origin,
			handler,
			peaks,
			follower,
			max_paths,
		}
	}

	async fn settle(&self) {
		tokio::time::sleep(Duration::from_secs(1)).await;
	}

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

	fn stall(&self, path: &str) -> oneshot::Sender<()> {
		let (release, stall) = oneshot::channel();
		self.handler.0.lock().unwrap().stalls.insert(path.into(), stall);
		release
	}

	fn entered(&self) -> Vec<String> {
		let mut log = self.handler.0.lock().unwrap();
		assert!(log.violations.is_empty(), "{:?}", log.violations);
		std::mem::take(&mut log.entered).into_iter().map(|v| v.id).collect()
	}

	fn assert_bounded(&self) {
		let log = self.handler.0.lock().unwrap();
		assert!(log.violations.is_empty(), "{:?}", log.violations);
		let peaks = self.peaks.lock().unwrap();
		assert!(peaks.ids <= self.max_paths);
		assert!(peaks.bindings <= self.max_paths);
		assert!(peaks.watches <= self.max_paths);
		assert!(peaks.tracked <= self.max_paths);
		assert!(peaks.waiting <= self.max_paths);
	}
}

#[test]
fn default_max_paths_covers_bounded_and_unbounded_modes() {
	assert_eq!(default_max_paths(None), DEFAULT_MAX_PATHS);
	assert_eq!(default_max_paths(Some(0)), MIN_BOUNDED_PATHS);
	assert_eq!(default_max_paths(Some(1)), MIN_BOUNDED_PATHS);
	assert_eq!(default_max_paths(Some(64)), 256);
	assert_eq!(default_max_paths(Some(100)), 400);
	assert_eq!(default_max_paths(Some(usize::MAX)), usize::MAX);
}

#[tokio::test(start_paused = true)]
async fn flood_caps_maps_slabs_and_watches_then_recovers_legit_viewer() {
	const MAX_PATHS: usize = 8;
	let h = Harness::new(Some(2), MAX_PATHS);
	h.settle().await;

	// Flood 2,000 announcements while a legitimate viewer arrives mid-flood.
	let mut flood = Vec::new();
	for i in 0..500 {
		flood.push(h.origin.route(format!("flood-{i:04}"), Default::default()).unwrap());
	}
	h.settle().await;

	let _legit = h.origin.route("legit", Default::default()).unwrap();
	for i in 500..2000 {
		flood.push(h.origin.route(format!("flood-{i:04}"), Default::default()).unwrap());
	}
	h.settle().await;

	h.assert_bounded();
	{
		let peaks = h.peaks.lock().unwrap();
		assert!(peaks.ever_overflowed, "flood should trip overflow");
		assert_eq!(peaks.ids, MAX_PATHS);
		assert_eq!(peaks.bindings, MAX_PATHS);
		assert_eq!(peaks.tracked, MAX_PATHS);
	}
	assert_eq!(h.handler.0.lock().unwrap().most, 2);
	assert!(!h.handler.0.lock().unwrap().reads.contains_key("legit"));

	// Withdraw every flood route; recovery must admit the legitimate viewer still live.
	drop(flood);
	h.settle().await;

	h.assert_bounded();
	let log = h.handler.0.lock().unwrap();
	assert!(log.reads.contains_key("legit"), "legit viewer was starved after flood");
	assert_eq!(log.reads.len(), 1);
	let last = h.peaks.lock().unwrap().last.unwrap();
	assert_eq!(last.tracked, 1);
	assert!(!last.overflowed, "overflow flag must clear once live set fits");
	assert!(!h.follower.is_finished());
}

#[tokio::test(start_paused = true)]
async fn unbounded_viewers_still_caps_tracked_paths_and_recovers() {
	const MAX_PATHS: usize = 6;
	let h = Harness::new(None, MAX_PATHS);
	h.settle().await;

	let mut flood = Vec::new();
	for i in 0..200 {
		flood.push(h.origin.route(format!("f{i:03}"), Default::default()).unwrap());
	}
	h.settle().await;
	let _legit = h.origin.route("legit", Default::default()).unwrap();
	h.settle().await;

	h.assert_bounded();
	assert_eq!(h.handler.0.lock().unwrap().most, MAX_PATHS);
	assert!(h.peaks.lock().unwrap().ever_overflowed);

	drop(flood);
	h.settle().await;

	h.assert_bounded();
	assert!(h.handler.0.lock().unwrap().reads.contains_key("legit"));
	assert!(!h.peaks.lock().unwrap().last.unwrap().overflowed);
}

#[tokio::test(start_paused = true)]
async fn finished_watch_survives_overflow_rescan_and_sees_takeover() {
	let h = Harness::new(Some(1), 2);
	let _a = h.origin.route("a", Default::default()).unwrap();
	h.settle().await;
	assert_eq!(h.entered(), ["a"]);

	// Finish `a` so it holds a watch in `watches`.
	h.finish("a").await;
	assert_eq!(h.peaks.lock().unwrap().last.unwrap().watches, 1);

	// Fill remaining tracked slot with `b` and overflow with `c`.
	let b = h.origin.route("b", Default::default()).unwrap();
	h.settle().await;
	assert_eq!(h.entered(), ["b"]);
	let _c = h.origin.route("c", Default::default()).unwrap();
	h.settle().await;
	assert!(h.peaks.lock().unwrap().last.unwrap().overflowed);

	// Withdrawing `b` triggers rescan, which must admit `c` without re-reading finished `a`.
	b.withdraw();
	h.settle().await;
	assert_eq!(h.entered(), ["c"]);
	assert!(!h.peaks.lock().unwrap().last.unwrap().overflowed);
	assert_eq!(h.peaks.lock().unwrap().last.unwrap().watches, 1);

	// Finish `c`, then perform a continuous-announcement takeover on `a`: `a`'s watch must still fire.
	h.finish("c").await;
	let takeover = h.origin.route("a", Default::default()).unwrap();
	h.settle().await;
	assert_eq!(h.entered(), ["a"]);
	assert_eq!(
		h.handler.0.lock().unwrap().reads["a"].viewer.identity,
		takeover.identity()
	);
	h.assert_bounded();
}

#[tokio::test(start_paused = true)]
async fn stalled_departure_reannounced_before_rescan_is_rebound() {
	let h = Harness::new(Some(1), 2);
	let release = h.stall("a");
	let a = h.origin.route("a", Default::default()).unwrap();
	let b = h.origin.route("b", Default::default()).unwrap();
	h.settle().await;
	assert_eq!(h.entered(), ["a"]);

	// Overflow with `c`.
	let _c = h.origin.route("c", Default::default()).unwrap();
	h.settle().await;
	assert!(h.peaks.lock().unwrap().ever_overflowed);

	// `a` withdraws (stalled in Slot::Free) and `b` withdraws, freeing a slot and triggering rescan.
	// Re-announce `a` in the same tick before settling so rescan sees `a` live while in Slot::Free.
	a.withdraw();
	h.settle().await;
	let _a2 = h.origin.route("a", Default::default()).unwrap();
	b.withdraw();
	h.settle().await;

	// Release `a`'s departure: `c` gets the slot first, and once `c` finishes, rebound `a` is read again.
	drop(release);
	h.settle().await;
	assert_eq!(h.entered(), ["c"]);
	h.finish("c").await;
	assert_eq!(h.entered(), ["a"]);
	h.assert_bounded();
}

#[tokio::test(start_paused = true)]
async fn start_error_drains_and_releases_other_active_viewers() {
	let (origin, driver) = origin::Producer::new(Default::default());
	tokio::spawn(moq_net::clock::run(driver));
	let handler = Handler::default();
	let allowed = moq_net::Prefixes::from_iter(["ok".parse::<moq_net::Prefix>().unwrap()]);
	// `.covering()` reports a covering route at the scope root ("") even though
	// `scope` only permits paths under `ok/`, so `origin.follow("", None)` returns Unauthorized.
	let consumer = origin.consume().scope("room", &allowed).unwrap().covering();
	let reads = handler.clone();
	let follower = tokio::spawn(async move {
		ViewerFollower { max_viewers: Some(4) }
			.run_with_max_paths(8, &consumer, reads, |_| {})
			.await
	});

	let _alice = origin.route("room/ok/alice", Default::default()).unwrap();
	tokio::time::sleep(Duration::from_secs(1)).await;
	assert!(handler.0.lock().unwrap().reads.contains_key("ok/alice"));

	let _covering = origin.route("room", Default::default()).unwrap();
	let result = follower.await.unwrap();
	assert!(result.is_err(), "unpermitted covering path should fail follow");

	let log = handler.0.lock().unwrap();
	assert!(log.violations.is_empty(), "{:?}", log.violations);
	assert!(log.reads.is_empty(), "alice should have been drained");
	assert_eq!(log.departed, [("ok/alice".into(), Departure::Disconnected)]);
}

#[tokio::test(start_paused = true)]
async fn task_panic_drains_and_releases_other_active_viewers() {
	let h = Harness::new(Some(4), 8);
	h.handler.0.lock().unwrap().panic_on = Some("boom".into());
	let _alice = h.origin.route("alice", Default::default()).unwrap();
	h.settle().await;
	assert_eq!(h.entered(), ["alice"]);

	let _boom = h.origin.route("boom", Default::default()).unwrap();
	let result = h.follower.await.unwrap();
	assert!(result.is_err(), "panicking viewer task should return JoinError");

	let log = h.handler.0.lock().unwrap();
	assert!(log.violations.is_empty(), "{:?}", log.violations);
	assert!(log.reads.is_empty(), "alice should have been drained on sibling panic");
	assert_eq!(log.departed, [("alice".into(), Departure::Disconnected)]);
}

const PATHS: [&str; 6] = ["a", "b", "c", "d", "e", "refused"];

#[derive(Clone, Debug)]
enum Op {
	Announce(usize),
	Withdraw(usize, bool),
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
	fn bounded_follower_maintains_bounds_and_recovers(
		max_viewers in prop::option::of(1..4usize),
		max_paths in 1..=4usize,
		ops in prop::collection::vec((op(), 0..6usize), 1..50),
	) {
		run(async {
			let h = Harness::new(max_viewers, max_paths);
			let mut routes: [Vec<origin::Route>; PATHS.len()] = Default::default();
			for (op, yields) in ops {
				match op {
					Op::Announce(path) => {
						routes[path].push(h.origin.route(PATHS[path], Default::default()).unwrap());
					}
					Op::Withdraw(path, newest) => {
						if !routes[path].is_empty() {
							let idx = if newest { routes[path].len() - 1 } else { 0 };
							routes[path].remove(idx).withdraw();
						}
					}
					Op::Finish(path, clean) => {
						let finish = h
							.handler
							.0
							.lock()
							.unwrap()
							.reads
							.get_mut(PATHS[path])
							.and_then(|r| r.finish.take());
						if let Some(finish) = finish {
							let _ = finish.send(clean);
						}
					}
				}
				for _ in 0..yields {
					tokio::task::yield_now().await;
				}
				let log = h.handler.0.lock().unwrap();
				prop_assert!(log.violations.is_empty(), "{:?}", log.violations);
				prop_assert!(max_viewers.is_none_or(|m| log.most <= m));
				prop_assert!(!h.follower.is_finished());
			}
			// Withdraw everything, then verify full post-overflow recovery for `max_paths` live viewers.
			for r in &mut routes {
				while let Some(route) = r.pop() {
					route.withdraw();
				}
			}
			h.settle().await;
			{
				let log = h.handler.0.lock().unwrap();
				prop_assert!(log.violations.is_empty(), "{:?}", log.violations);
				prop_assert!(log.reads.is_empty());
			}
			let cap = max_viewers.map_or(max_paths, |m| m.min(max_paths));
			let mut live = Vec::new();
			for path in PATHS.iter().take(cap) {
				live.push(h.origin.route(*path, Default::default()).unwrap());
			}
			h.settle().await;
			{
				let log = h.handler.0.lock().unwrap();
				prop_assert!(log.violations.is_empty(), "{:?}", log.violations);
				prop_assert_eq!(log.reads.len(), cap);
				let peaks = h.peaks.lock().unwrap();
				prop_assert!(peaks.ids <= max_paths);
				prop_assert!(peaks.bindings <= max_paths);
				prop_assert!(peaks.watches <= max_paths);
				prop_assert!(peaks.tracked <= max_paths);
				prop_assert!(peaks.waiting <= max_paths);
			}
			Ok(())
		})?;
	}
}
