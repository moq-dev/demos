//! Exercise the Rust translation directly, including events the live origin
//! normally coalesces and trees large enough to split and merge nodes.
use demos_follower::{
	Action::{AbortWatch, CancelSlot, Idle, StartRead, StartWatch},
	Admission,
	Event::{Absent, Present, TaskEnded, WatchChanged},
	Reason::{Disconnected, Replaced},
	admit, drain, new, step,
};

#[test]
fn one_cancel_until_cleanup_even_if_the_path_returns() {
	let mut s = new(Some(1));
	step(&mut s, 1, Present);
	assert_eq!(admit(&mut s).unwrap().path, 1);
	step(&mut s, 2, Present);
	assert_eq!(step(&mut s, 1, Present).action, CancelSlot(Replaced));
	assert_eq!(step(&mut s, 1, Present).action, Idle);
	assert_eq!(admit(&mut s), None);
	assert_eq!(step(&mut s, 1, TaskEnded).action, StartRead);

	assert_eq!(step(&mut s, 1, Absent).action, CancelSlot(Disconnected));
	assert_eq!(step(&mut s, 1, Present).action, Idle);
	assert_eq!(admit(&mut s), None);
	assert_eq!(step(&mut s, 1, TaskEnded).action, Idle);
	assert_eq!(admit(&mut s).unwrap().path, 2);
	assert_eq!(step(&mut s, 2, TaskEnded).action, StartWatch);
	assert_eq!(admit(&mut s).unwrap().path, 1);
}

#[test]
fn arrivals_keep_their_tickets_until_they_leave() {
	let mut s = new(Some(1));
	const N: usize = 512;
	for path in (0..N).rev() {
		step(&mut s, path, Present);
	}
	for path in 0..N {
		if path % 3 == 0 {
			assert!(step(&mut s, path, Absent).forget);
		}
		step(&mut s, path, Present);
	}
	let kept = (0..N).rev().enumerate().filter(|(_, path)| path % 3 != 0);
	let rejoined = (N..).zip((0..N).step_by(3));
	for (ticket, path) in kept.chain(rejoined) {
		assert_eq!(
			admit(&mut s),
			Some(Admission {
				path,
				ticket: ticket as u64
			})
		);
		assert_eq!(admit(&mut s), None);
		assert_eq!(step(&mut s, path, TaskEnded).action, StartWatch);
		let gone = step(&mut s, path, Absent);
		assert_eq!(gone.action, AbortWatch);
		assert!(gone.forget);
	}
	assert_eq!(admit(&mut s), None);
	assert_eq!(drain(&mut s), None);
}

#[test]
fn watches_and_tasks_end_exactly_once() {
	let mut s = new(None);
	for path in 0..4 {
		step(&mut s, path, Present);
		assert_eq!(admit(&mut s).unwrap().path, path);
		assert_eq!(step(&mut s, path, TaskEnded).action, StartWatch);
	}
	assert_eq!(step(&mut s, 0, Present).action, AbortWatch);
	assert_eq!(step(&mut s, 1, WatchChanged(true)).action, Idle);
	assert!(step(&mut s, 2, WatchChanged(false)).forget);
	assert_eq!(admit(&mut s).unwrap().path, 0);
	assert_eq!(admit(&mut s).unwrap().path, 1);
	assert_eq!(step(&mut s, 1, Present).action, CancelSlot(Replaced));
	let mut left = std::iter::from_fn(|| drain(&mut s)).collect::<Vec<_>>();
	left.sort_by_key(|end| end.path);
	assert_eq!(
		left.iter().map(|end| (end.path, end.action)).collect::<Vec<_>>(),
		[(0, CancelSlot(Disconnected)), (1, Idle), (3, AbortWatch)]
	);
}
