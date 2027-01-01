use std::time::Duration;

use kio::clock::Instant;
use moq_demos_common::{
	AcceptResult, Departure, ExclusiveLease, LeaseCommand::*, Viewer, ViewerFollower, ViewerHandler,
};
use moq_net::{broadcast, origin};
use tokio::sync::mpsc;

fn at(ms: u64) -> Instant {
	Instant::ZERO.saturating_add(Duration::from_millis(ms))
}

const REFUSED: AcceptResult = AcceptResult {
	expired: false,
	applied: false,
};

fn pilot(id: &str, identity: &str) -> Viewer {
	Viewer {
		id: id.into(),
		identity: identity.parse().unwrap(),
	}
}

#[test]
fn both_halves_of_the_lease_key_must_match() {
	let owner = pilot("alice", "owner");
	let mut lease = ExclusiveLease::default();
	assert!(lease.accept(&owner, Motion(1), at(0)).applied);
	assert!(lease.accept(&owner, Estop, at(250)).applied);
	for other in [pilot("alice", "other"), pilot("bob", "owner")] {
		for command in [Motion(2), ResetEstop, Respawn, Estop] {
			assert!(!lease.accept(&other, command, at(999)).applied);
		}
		assert!(!lease.release(&other));
	}
	assert!(lease.estopped());
	assert!(!lease.expire(at(1249)));
	assert!(lease.expire(at(1250)), "spectators cannot extend the watchdog");
	assert_eq!(lease.pilot(), None);
	assert!(!lease.estopped());
	let replacement = pilot("alice", "other");
	assert!(lease.accept(&replacement, Motion(1), at(1250)).applied);
	assert!(!lease.release(&owner));
	assert_eq!(lease.pilot(), Some(&replacement));
}

#[test]
fn a_takeover_at_the_watchdog_deadline_leaves_nothing_to_the_old_pilot() {
	let (old, new) = (pilot("alice", "a"), pilot("bob", "b"));
	let mut lease = ExclusiveLease::default();
	assert!(lease.accept(&old, Motion(1), at(0)).applied);
	let taken = lease.accept(&new, Motion(2), at(1000));
	assert!(taken.expired && taken.applied);
	assert_eq!(lease.pilot(), Some(&new));
	for command in [Motion(3), Estop] {
		assert_eq!(lease.accept(&old, command, at(1100)), REFUSED);
	}
	assert!(!lease.left(&old, Departure::Disconnected));
	assert_eq!(lease.pilot(), Some(&new));
	assert!(lease.left(&new, Departure::Disconnected));
	assert_eq!(lease.pilot(), None);
}

#[test]
fn stop_is_latched_until_reset_respawn_or_release() {
	let owner = pilot("alice", "owner");
	let mut lease = ExclusiveLease::default();
	for command in [ResetEstop, Respawn] {
		assert!(lease.accept(&owner, Estop, at(0)).applied);
		assert!(!lease.accept(&owner, Motion(1), at(0)).applied);
		assert!(lease.estopped());
		assert!(lease.accept(&owner, command, at(0)).applied);
		assert!(!lease.estopped());
	}
	assert!(lease.accept(&owner, Estop, at(0)).applied);
	assert!(lease.release(&owner));
	assert!(!lease.estopped());
	assert!(!lease.release(&owner));
}

#[test]
fn only_a_changed_command_restarts_idle() {
	let mut lease = ExclusiveLease::default();
	let owner = pilot("alice", "owner");
	for t in (0..31_000).step_by(250) {
		assert!(lease.accept(&owner, Motion(t >= 1000), at(t)).applied);
	}
	assert!(!lease.accept(&owner, Motion(true), at(31_000)).applied);
	assert_eq!(lease.pilot(), None);
	assert!(!lease.accept(&owner, Motion(true), at(31_250)).applied);
	assert!(lease.accept(&owner, Motion(false), at(31_500)).applied);
}

#[test]
fn idle_stop_clears_and_another_pilot_can_take_over() {
	let mut lease = ExclusiveLease::<()>::new(Duration::from_millis(500), Duration::from_millis(750));
	let owner = pilot("alice", "owner");
	for t in [0, 250, 500] {
		assert!(lease.accept(&owner, Estop, at(t)).applied);
	}
	assert!(lease.expire(at(750)));
	assert!(!lease.estopped());
	assert!(lease.accept(&pilot("bob", "other"), Motion(()), at(750)).applied);
	assert!(lease.expire(at(1250)));
}

#[test]
fn motion_while_stopped_feeds_the_watchdog_but_is_not_activity() {
	let mut lease = ExclusiveLease::default();
	let owner = pilot("alice", "owner");
	assert!(lease.accept(&owner, Estop, at(0)).applied);
	for t in (250..30_000).step_by(250) {
		assert_eq!(lease.accept(&owner, Motion(t), at(t)), REFUSED);
		assert!(lease.estopped());
	}
	// The deadline is thirty seconds from the stop, however much the ignored motion changed.
	let last = Motion(29_750);
	assert_eq!(
		lease.accept(&owner, last, at(30_000)),
		AcceptResult {
			expired: true,
			applied: false
		}
	);
	assert_eq!(lease.pilot(), None);
	assert!(!lease.estopped());
	for t in (30_250..=60_000).step_by(250) {
		assert_eq!(lease.accept(&owner, Motion(29_750), at(t)), REFUSED);
		assert_eq!(lease.accept(&owner, Estop, at(t)), REFUSED);
	}

	let other = pilot("bob", "other");
	assert!(lease.accept(&other, Motion(1), at(62_000)).applied);
	assert!(lease.release(&other));
	assert_eq!(lease.accept(&owner, Motion(29_750), at(62_250)), REFUSED);
	assert!(lease.accept(&owner, Motion(0), at(62_500)).applied);
}

#[derive(Debug, PartialEq)]
enum Event {
	Started(Viewer),
	Dropped(Viewer),
	Left(Viewer, Departure),
}

#[derive(Clone)]
struct Recorder(mpsc::UnboundedSender<Event>);

struct Reading(Recorder, Viewer);

impl Drop for Reading {
	fn drop(&mut self) {
		let _ = self.0.0.send(Event::Dropped(self.1.clone()));
	}
}

impl ViewerHandler for Recorder {
	async fn read(&self, viewer: &Viewer, _broadcast: broadcast::Consumer) -> anyhow::Result<()> {
		let _guard = Reading(self.clone(), viewer.clone());
		self.0.send(Event::Started(viewer.clone())).unwrap();
		std::future::pending().await
	}

	async fn left(&self, viewer: Viewer, reason: Departure) {
		tokio::task::yield_now().await;
		self.0.send(Event::Left(viewer, reason)).unwrap();
	}
}

#[tokio::test(start_paused = true)]
async fn replacing_a_live_path_drops_then_releases_the_old_run_before_reading_the_new() {
	let (origin, driver) = origin::Producer::new(Default::default());
	tokio::spawn(moq_net::clock::run(driver));
	let (tx, mut rx) = mpsc::unbounded_channel();
	let consumer = origin.consume();
	let follower = tokio::spawn(async move { ViewerFollower::default().run(&consumer, Recorder(tx)).await });
	let route = || origin.route("alice", Default::default()).unwrap();
	let old = route();
	let first = Viewer {
		id: "alice".into(),
		identity: old.identity(),
	};
	assert_eq!(rx.recv().await, Some(Event::Started(first.clone())));
	let new = route();
	let second = Viewer {
		id: "alice".into(),
		identity: new.identity(),
	};
	assert_ne!(first.identity, second.identity);
	assert_eq!(rx.recv().await, Some(Event::Dropped(first.clone())));
	assert_eq!(rx.recv().await, Some(Event::Left(first.clone(), Departure::Replaced)));
	assert_eq!(rx.recv().await, Some(Event::Started(second.clone())));
	let mut lease = ExclusiveLease::default();
	assert!(lease.accept(&first, Motion(1), at(0)).applied);
	assert!(!lease.left(&first, Departure::Replaced));
	assert!(!lease.accept(&second, Motion(2), at(250)).applied);
	assert!(lease.accept(&second, Motion(2), at(1000)).applied);
	// With both routes still advertised, withdrawing the winner restores the first.
	new.withdraw();
	assert_eq!(rx.recv().await, Some(Event::Dropped(second.clone())));
	assert_eq!(rx.recv().await, Some(Event::Left(second.clone(), Departure::Replaced)));
	assert_eq!(rx.recv().await, Some(Event::Started(first.clone())));
	assert!(!lease.left(&second, Departure::Replaced));
	assert!(!lease.accept(&first, Motion(1), at(1250)).applied);
	assert!(lease.accept(&first, Motion(1), at(2000)).applied);

	old.withdraw();
	assert_eq!(rx.recv().await, Some(Event::Dropped(first.clone())));
	assert_eq!(
		rx.recv().await,
		Some(Event::Left(first.clone(), Departure::Disconnected))
	);
	assert!(lease.left(&first, Departure::Disconnected));
	follower.abort();
}
