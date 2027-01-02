//! Exact nanosecond deadlines across Duration::MAX and u64::MAX boundaries.
use std::time::Duration;

use kio::clock::Instant;
use moq_demos_common::{AcceptResult, ExclusiveLease, LeaseCommand, Viewer};

#[test]
fn exact_deadlines_survive_the_clock_conversion() {
	let viewer = Viewer {
		id: "alice".into(),
		identity: "publisher".parse().unwrap(),
	};
	let at = |ns| Instant::ZERO.saturating_add(Duration::from_nanos(ns));
	for start in [0, 999, 1000, u64::MAX - 1001] {
		for deadline in [1, 999, 1000, 1001] {
			let limit = Duration::from_nanos(deadline);
			for (watchdog, idle, reclaim) in [
				(limit, Duration::MAX, true),
				(Duration::MAX, limit, false),
				(limit, limit, false),
			] {
				let mut lease = ExclusiveLease::new(watchdog, idle);
				assert!(lease.accept(&viewer, LeaseCommand::Motion(1), at(start)).applied);
				assert!(!lease.expire(Instant::ZERO));
				assert!(!lease.expire(at(start + deadline - 1)));
				assert_eq!(
					lease.accept(&viewer, LeaseCommand::Motion(1), at(start + deadline)),
					AcceptResult {
						expired: true,
						applied: reclaim
					}
				);
			}
		}
	}
	let mut lease = ExclusiveLease::<()>::new(Duration::MAX, Duration::MAX);
	assert!(lease.accept(&viewer, LeaseCommand::Estop, Instant::ZERO).applied);
	assert!(!lease.expire(at(u64::MAX)));
}
