use std::time::Duration;

use kio::clock::Instant;
use moq_demos_common::{Departure, ExclusiveLease, LeaseCommand::*, Viewer, ViewerFollower, ViewerHandler};
use moq_net::{broadcast, origin};
use tokio::sync::mpsc;

fn at(ms: u64) -> Instant {
	Instant::ZERO.saturating_add(Duration::from_millis(ms))
}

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
	assert!(lease.accept(&owner, Motion(1), at(0)));
	assert!(lease.accept(&owner, Estop, at(250)));
	for other in [pilot("alice", "other"), pilot("bob", "owner")] {
		for command in [Motion(2), ResetEstop, Respawn, Estop] {
			assert!(!lease.accept(&other, command, at(999)));
		}
		assert!(!lease.release(&other));
	}
	assert!(lease.estopped());
	assert!(!lease.expire(at(1249)));
	assert!(lease.expire(at(1250)), "spectators cannot extend the watchdog");
	assert_eq!(lease.pilot(), None);
	assert!(!lease.estopped());
	let replacement = pilot("alice", "other");
	assert!(lease.accept(&replacement, Motion(1), at(1250)));
	assert!(!lease.release(&owner));
	assert_eq!(lease.pilot(), Some(&replacement));
}

#[test]
fn stop_is_latched_until_reset_respawn_or_release() {
	let owner = pilot("alice", "owner");
	let mut lease = ExclusiveLease::default();
	for command in [ResetEstop, Respawn] {
		assert!(lease.accept(&owner, Estop, at(0)));
		assert!(!lease.accept(&owner, Motion(1), at(0)));
		assert!(lease.estopped());
		assert!(lease.accept(&owner, command, at(0)));
		assert!(!lease.estopped());
	}
	assert!(lease.accept(&owner, Estop, at(0)));
	assert!(lease.release(&owner));
	assert!(!lease.estopped());
	assert!(!lease.release(&owner));
}

#[test]
fn only_a_changed_command_restarts_idle() {
	let mut lease = ExclusiveLease::default();
	let owner = pilot("alice", "owner");
	for t in (0..31_000).step_by(250) {
		assert!(lease.accept(&owner, Motion(t >= 1000), at(t)));
	}
	assert!(!lease.accept(&owner, Motion(true), at(31_000)));
	assert_eq!(lease.pilot(), None);
	assert!(!lease.accept(&owner, Motion(true), at(31_250)));
	assert!(lease.accept(&owner, Motion(false), at(31_500)));
}

#[test]
fn idle_stop_clears_and_another_pilot_can_take_over() {
	let mut lease = ExclusiveLease::<()>::new(Duration::from_millis(500), Duration::from_millis(750));
	let owner = pilot("alice", "owner");
	for t in [0, 250, 500] {
		assert!(lease.accept(&owner, Estop, at(t)));
	}
	assert!(lease.expire(at(750)));
	assert!(!lease.estopped());
	assert!(lease.accept(&pilot("bob", "other"), Motion(()), at(750)));
	assert!(lease.expire(at(1250)));
}

#[test]
fn motion_while_stopped_counts_as_activity_but_cannot_resume_the_agent() {
	let mut lease = ExclusiveLease::default();
	let owner = pilot("alice", "owner");
	assert!(lease.accept(&owner, Estop, at(0)));
	for t in (250..=31_000).step_by(250) {
		assert!(!lease.accept(&owner, Motion(t), at(t)));
		assert!(lease.estopped());
	}
	for t in (31_250..=61_250).step_by(250) {
		assert!(!lease.accept(&owner, Motion(31_000), at(t)));
	}
	assert_eq!(lease.pilot(), None);
	assert!(!lease.estopped());

	let other = pilot("bob", "other");
	assert!(lease.accept(&other, Motion(1), at(62_000)));
	assert!(lease.release(&other));
	assert!(!lease.accept(&owner, Motion(31_000), at(62_250)));
	assert!(lease.accept(&owner, Motion(0), at(62_500)));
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
	assert!(lease.accept(&first, Motion(1), at(0)));
	assert!(!lease.left(&first, Departure::Replaced));
	assert!(!lease.accept(&second, Motion(2), at(250)));
	assert!(lease.accept(&second, Motion(2), at(1000)));
	// With both routes still advertised, withdrawing the winner restores the first.
	new.withdraw();
	assert_eq!(rx.recv().await, Some(Event::Dropped(second.clone())));
	assert_eq!(rx.recv().await, Some(Event::Left(second.clone(), Departure::Replaced)));
	assert_eq!(rx.recv().await, Some(Event::Started(first.clone())));
	assert!(!lease.left(&second, Departure::Replaced));
	assert!(!lease.accept(&first, Motion(1), at(1250)));
	assert!(lease.accept(&first, Motion(1), at(2000)));

	old.withdraw();
	assert_eq!(rx.recv().await, Some(Event::Dropped(first.clone())));
	assert_eq!(
		rx.recv().await,
		Some(Event::Left(first.clone(), Departure::Disconnected))
	);
	assert!(lease.left(&first, Departure::Disconnected));
	follower.abort();
}
