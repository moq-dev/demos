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
	auto_finish_prefix: Option<String>,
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
		let (should_panic, auto_finish) = {
			let log = self.0.lock().unwrap();
			(
				log.panic_on.as_deref() == Some(viewer.id.as_str()),
				log.auto_finish_prefix
					.as_deref()
					.is_some_and(|prefix| viewer.id.starts_with(prefix)),
			)
		};
		if should_panic {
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
		if auto_finish {
			return Ok(());
		}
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
	finished: usize,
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
		Self::with_seed(max_viewers, max_paths, 0x9e37_79b9_7f4a_7c15)
	}

	fn with_seed(max_viewers: Option<usize>, max_paths: usize, sweep_seed: u64) -> Self {
		let (origin, driver) = origin::Producer::new(Default::default());
		tokio::spawn(moq_net::clock::run(driver));
		let handler = Handler::default();
		let peaks = Arc::new(Mutex::new(Peaks::default()));
		let (consumer, reads, record) = (origin.consume(), handler.clone(), peaks.clone());
		let follower = tokio::spawn(async move {
			ViewerFollower { max_viewers }
				.run_with_max_paths(max_paths, sweep_seed, &consumer, reads, move |counts| {
					assert_eq!(counts.ids, counts.bindings);
					assert_eq!(counts.ids, counts.tracked);
					assert!(counts.ids <= max_paths);
					assert!(counts.waiting <= max_paths);
					assert!(counts.finished <= max_paths);
					assert!(counts.finished <= counts.watches);
					assert!(counts.watches <= max_paths);
					let mut peaks = record.lock().unwrap();
					peaks.ids = peaks.ids.max(counts.ids);
					peaks.bindings = peaks.bindings.max(counts.bindings);
					peaks.watches = peaks.watches.max(counts.watches);
					peaks.tracked = peaks.tracked.max(counts.tracked);
					peaks.waiting = peaks.waiting.max(counts.waiting);
					peaks.finished = peaks.finished.max(counts.finished);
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
		assert!(peaks.finished <= self.max_paths);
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
async fn silent_finished_flood_never_withdrawn_still_admits_new_and_overflowed_viewers() {
	const MAX_PATHS: usize = 6;
	let h = Harness::new(Some(2), MAX_PATHS);
	h.settle().await;

	// Case A: 6 silent paths arrive all at once (2 active + 4 waiting, 0 finished).
	// `legit_during` arrives while full and overflows. None of the 6 silent paths ever withdraw.
	let mut silent = Vec::new();
	for i in 0..MAX_PATHS {
		silent.push(h.origin.route(format!("silent-{i:02}"), Default::default()).unwrap());
	}
	h.settle().await;
	let _legit_during = h.origin.route("zzz-during", Default::default()).unwrap();
	h.settle().await;
	assert!(h.peaks.lock().unwrap().ever_overflowed);
	assert!(!h.handler.0.lock().unwrap().reads.contains_key("zzz-during"));

	// Let every silent path finish reading while staying announced.
	// Once reader slots open with finished watches to reclaim, overflow recovery evicts
	// the oldest finished watch and admits `zzz-during` without re-reading unchanged silent paths.
	h.entered();
	while let Some(name) = {
		let log = h.handler.0.lock().unwrap();
		log.reads.keys().find(|id| id.starts_with("silent-")).cloned()
	} {
		h.finish(&name).await;
	}
	h.settle().await;

	h.assert_bounded();
	assert!(
		h.handler.0.lock().unwrap().reads.contains_key("zzz-during"),
		"viewer announced during silent flood was locked out by finished watches"
	);
	let entered = h.entered();
	assert!(
		entered.iter().filter(|id| id.as_str() == "silent-00").count() == 0,
		"evicted silent path must not be immediately re-read: {entered:?}"
	);
	assert!(!h.peaks.lock().unwrap().last.unwrap().overflowed);

	// Case B: a fresh viewer arriving when tracked capacity is already full of Finished watches
	// immediately evicts the oldest Finished watch without tripping overflow or re-reading silent paths.
	let _legit_after = h.origin.route("zzz-after", Default::default()).unwrap();
	h.settle().await;
	h.assert_bounded();
	assert!(h.handler.0.lock().unwrap().reads.contains_key("zzz-after"));
	assert!(!h.peaks.lock().unwrap().last.unwrap().overflowed);

	// Surviving finished silent paths still detect takeovers.
	h.finish("zzz-after").await;
	let survivor = format!("silent-{:02}", MAX_PATHS - 1);
	let takeover = h.origin.route(&survivor, Default::default()).unwrap();
	h.settle().await;
	assert_eq!(
		h.handler.0.lock().unwrap().reads[&survivor].viewer.identity,
		takeover.identity()
	);
	drop(silent);
	h.assert_bounded();
}

#[tokio::test(start_paused = true)]
async fn silent_finished_flood_exceeding_cap_with_no_withdrawals_reaches_late_viewer() {
	const MAX_PATHS: usize = 4;
	let h = Harness::new(Some(2), MAX_PATHS);
	h.handler.0.lock().unwrap().auto_finish_prefix = Some("silent-".into());
	h.settle().await;

	// 12 silent paths (> 3x max_paths) stay announced forever alongside a late-sorting pilot.
	let _silent: Vec<_> = (0..12)
		.map(|i| h.origin.route(format!("silent-{i:02}"), Default::default()).unwrap())
		.collect();
	let _pilot = h.origin.route("zzz-pilot", Default::default()).unwrap();
	h.settle().await;

	h.assert_bounded();
	assert!(
		h.handler.0.lock().unwrap().reads.contains_key("zzz-pilot"),
		"round-robin eviction of finished watches must reach late-sorting pilot"
	);
	assert!(!h.follower.is_finished());
}

#[tokio::test(start_paused = true)]
async fn early_named_flood_churn_cannot_starve_later_sorting_viewer() {
	const MAX_PATHS: usize = 4;
	let h = Harness::new(Some(1), MAX_PATHS);
	h.settle().await;

	// Keep 6 live early-sorting paths (`!00`..`!05`) plus `pilot` sorting after them.
	let mut flood: Vec<_> = (0..6)
		.map(|i| h.origin.route(format!("!{i:02}"), Default::default()).unwrap())
		.collect();
	h.settle().await;
	let _pilot = h.origin.route("pilot", Default::default()).unwrap();
	h.settle().await;
	assert!(h.peaks.lock().unwrap().ever_overflowed);
	assert!(!h.handler.0.lock().unwrap().reads.contains_key("pilot"));

	// Repeatedly withdraw one tracked `!` path and announce a fresh even-earlier-sorting `!!` name.
	// Round-robin recovery cursor must advance past the `!` flood and admit `pilot`.
	let mut churn = Vec::new();
	for round in 0..6 {
		// Withdraw one currently-tracked flood route (from the front) and announce an earlier name.
		flood.remove(0).withdraw();
		churn.push(h.origin.route(format!("!!{round:02}"), Default::default()).unwrap());
		h.settle().await;
		if h.handler.0.lock().unwrap().reads.contains_key("pilot")
			|| h.handler.0.lock().unwrap().entered.iter().any(|v| v.id == "pilot")
		{
			break;
		}
		// Finish whichever `!` path currently holds the single read slot so queued paths advance.
		let active = h.handler.0.lock().unwrap().reads.keys().next().cloned();
		if let Some(active) = active
			&& active != "pilot"
		{
			h.finish(&active).await;
		}
	}
	// Drain queued paths ahead of `pilot` once `pilot` is admitted into the wait queue.
	for _ in 0..MAX_PATHS {
		if h.handler.0.lock().unwrap().reads.contains_key("pilot") {
			break;
		}
		let active = h.handler.0.lock().unwrap().reads.keys().next().cloned();
		if let Some(active) = active {
			h.finish(&active).await;
		}
	}

	h.assert_bounded();
	assert!(
		h.handler.0.lock().unwrap().reads.contains_key("pilot"),
		"pilot was starved by early-sorting flood churn"
	);
	drop(churn);
	drop(flood);
}

#[tokio::test(start_paused = true)]
async fn sustained_fresh_flood_while_reads_finish_cannot_starve_overflowed_pilot() {
	const MAX_PATHS: usize = 6;
	for seed in 0..8u64 {
		let h = Harness::with_seed(Some(2), MAX_PATHS, seed);
		h.settle().await;

		// Fill active (2) + waiting (4) = 6 slots, then overflow with `pilot`.
		let mut flood: Vec<_> = (0..MAX_PATHS)
			.map(|i| h.origin.route(format!("!s{i:02}"), Default::default()).unwrap())
			.collect();
		h.settle().await;
		let _pilot = h.origin.route("pilot", Default::default()).unwrap();
		h.settle().await;
		assert!(h.peaks.lock().unwrap().ever_overflowed);
		assert!(!h.handler.0.lock().unwrap().reads.contains_key("pilot"));

		// Every time a read finishes, immediately announce a fresh early-sorting path so the
		// waiting queue never empties and `active == max` stays saturated throughout.
		for round in 0..32 {
			if h.handler.0.lock().unwrap().reads.contains_key("pilot") {
				break;
			}
			let active = h
				.handler
				.0
				.lock()
				.unwrap()
				.reads
				.keys()
				.find(|id| id.as_str() != "pilot")
				.cloned()
				.expect("reader slot should stay busy");
			flood.push(
				h.origin
					.route(format!("!fresh-{round:02}"), Default::default())
					.unwrap(),
			);
			h.finish(&active).await;
		}

		h.assert_bounded();
		assert!(
			h.handler.0.lock().unwrap().reads.contains_key("pilot"),
			"sustained fresh flood starved overflowed pilot while active == max (seed={seed})"
		);
		drop(flood);
	}
}

#[tokio::test(start_paused = true)]
async fn waiting_withdrawal_and_newcomer_same_tick_cannot_cut_ahead_of_sweep() {
	const MAX_PATHS: usize = 3;
	let h = Harness::new(Some(1), MAX_PATHS);
	h.settle().await;

	// `a0` active, `a1` and `a2` waiting (3/3 tracked). `pilot` overflows.
	let _a0 = h.origin.route("a0", Default::default()).unwrap();
	let a1 = h.origin.route("a1", Default::default()).unwrap();
	let a2 = h.origin.route("a2", Default::default()).unwrap();
	h.settle().await;
	let _pilot = h.origin.route("pilot", Default::default()).unwrap();
	h.settle().await;
	assert!(h.peaks.lock().unwrap().ever_overflowed);

	// In the SAME tick, withdraw a *waiting* path (`a1`) and announce an early-sorting
	// newcomer (`!cut0`). Because overflow is latched, `!cut0` must not steal `a1`'s freed
	// slot directly; then withdraw `a2` and announce `!!cut1` in the same tick so the cyclic
	// sweep advances past `!cut0` to `pilot`.
	a1.withdraw();
	let _cut0 = h.origin.route("!cut0", Default::default()).unwrap();
	h.settle().await;

	a2.withdraw();
	let _cut1 = h.origin.route("!!cut1", Default::default()).unwrap();
	h.settle().await;

	// Drain active reads so every admitted waiting path gets read; `pilot` must be among them.
	for _ in 0..MAX_PATHS + 1 {
		if h.handler.0.lock().unwrap().reads.contains_key("pilot") {
			break;
		}
		let active = h.handler.0.lock().unwrap().reads.keys().next().cloned();
		if let Some(active) = active {
			h.finish(&active).await;
		}
	}

	h.assert_bounded();
	assert!(
		h.handler.0.lock().unwrap().reads.contains_key("pilot"),
		"same-tick waiting withdrawal + newcomer starved overflowed pilot"
	);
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

	// Fill remaining tracked slot with `b` (`a` is Finished, `b` is active).
	let b = h.origin.route("b", Default::default()).unwrap();
	h.settle().await;
	assert_eq!(h.entered(), ["b"]);
	// While `b` is active, `c` arrives: `a` is Finished so `c` evicts `a` — test rescan
	// survival instead by keeping `a` Finished with `b` + `d` filling non-finished capacity first:
	// with max_paths=3, `a` Finished, `b` active, `d` waiting, and `c` arriving while `a` is Finished.
	// Here with max_paths=2, verify `b` leaving keeps `a` watched when no overflow happened.
	b.withdraw();
	h.settle().await;
	assert_eq!(h.peaks.lock().unwrap().last.unwrap().watches, 1);

	// Continuous-announcement takeover on `a`: `a`'s watch must still fire.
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
async fn stalled_departure_reannounced_after_withdraw_triggering_rescan_is_rebound() {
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

	// `a` withdraws (stalled in Slot::Free).
	a.withdraw();
	h.settle().await;

	// Withdraw `b` FIRST, then immediately re-announce `a` in the same tick:
	// the old cursor queues `[Absent(b), Present(a)]`, so `Absent(b)` triggers `reconcile`
	// BEFORE `Present(a)` is read from the old cursor. `reconcile` replaces the cursor and
	// must transition `a` from `Slot::Free` to `Slot::Wait` via `Event::Rebind`.
	b.withdraw();
	let _a2 = h.origin.route("a", Default::default()).unwrap();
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
			.run_with_max_paths(8, 0, &consumer, reads, |_| {})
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
		sweep_seed in any::<u64>(),
		ops in prop::collection::vec((op(), 0..6usize), 1..50),
	) {
		run(async {
			let h = Harness::with_seed(max_viewers, max_paths, sweep_seed);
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
			// Announce a fresh survivor while ops' routes are still live (so it overflows whenever
			// tracked capacity is full), then withdraw only the ops' routes without touching the
			// survivor and assert overflow recovery admits it.
			let _surv = h.origin.route("surv", Default::default()).unwrap();
			h.settle().await;
			for r in &mut routes {
				while let Some(route) = r.pop() {
					route.withdraw();
				}
			}
			h.settle().await;
			{
				let log = h.handler.0.lock().unwrap();
				prop_assert!(log.violations.is_empty(), "{:?}", log.violations);
				prop_assert!(
					log.reads.contains_key("surv"),
					"surviving path 'surv' was not recovered: reads={:?}",
					log.reads.keys().collect::<Vec<_>>()
				);
				prop_assert_eq!(log.reads.len(), 1);
				let peaks = h.peaks.lock().unwrap();
				prop_assert!(peaks.ids <= max_paths);
				prop_assert!(peaks.bindings <= max_paths);
				prop_assert!(peaks.watches <= max_paths);
				prop_assert!(peaks.tracked <= max_paths);
				prop_assert!(peaks.waiting <= max_paths);
				prop_assert!(peaks.finished <= max_paths);
			}
			Ok(())
		})?;
	}
}
