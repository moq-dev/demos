//! Exercise the Rust translation directly, including events the live origin
//! normally coalesces and trees large enough to split and merge nodes.
use demos_follower::{
	Action::{AbortWatch, CancelSlot, Idle, StartRead, StartWatch},
	Admission,
	Event::{Absent, Present, Rebind, TaskEnded, WatchChanged},
	Reason::{Disconnected, Replaced},
	admit, clear_overflow, drain, needs_rescan, new, overflowed, step, tracked, waiting,
};

#[test]
fn one_cancel_until_cleanup_even_if_the_path_returns() {
	let mut s = new(Some(1), 16);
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
	const N: usize = 512;
	let mut s = new(Some(1), N);
	for path in (0..N).rev() {
		step(&mut s, path, Present);
	}
	assert_eq!(tracked(&s), N);
	assert_eq!(waiting(&s), N);
	assert!(!overflowed(&s));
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
	assert_eq!(tracked(&s), 0);
	assert_eq!(waiting(&s), 0);
	assert_eq!(admit(&mut s), None);
	assert_eq!(drain(&mut s), None);
}

#[test]
fn watches_and_tasks_end_exactly_once() {
	let mut s = new(None, 16);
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

#[test]
fn excess_paths_are_rejected_and_latch_overflow() {
	const MAX_PATHS: usize = 8;
	let mut s = new(Some(2), MAX_PATHS);
	for path in 0..MAX_PATHS {
		let fx = step(&mut s, path, Present);
		assert_eq!(fx.action, Idle);
		assert!(!fx.forget);
	}
	assert_eq!(tracked(&s), MAX_PATHS);
	assert_eq!(waiting(&s), MAX_PATHS);
	assert!(!overflowed(&s));
	assert!(!needs_rescan(&s));

	// Re-announcing or rebinding already-tracked paths while full must not trip overflow.
	assert!(!step(&mut s, 0, Present).forget);
	assert!(!step(&mut s, 0, Rebind).forget);
	assert!(!overflowed(&s));
	assert_eq!(admit(&mut s).unwrap().path, 0);
	assert_eq!(tracked(&s), MAX_PATHS);
	assert_eq!(waiting(&s), MAX_PATHS - 1);

	// A flood of excess announcements is rejected without growing paths or order,
	// and without burning tickets.
	for flood in MAX_PATHS..MAX_PATHS + 10_000 {
		let fx = step(&mut s, flood, Present);
		assert_eq!(fx.action, Idle);
		assert!(fx.forget);
		assert_eq!(tracked(&s), MAX_PATHS);
		assert_eq!(waiting(&s), MAX_PATHS - 1);
	}
	assert!(overflowed(&s));
	assert!(!needs_rescan(&s), "still full so no slot is open for rescan");

	// Once a tracked path leaves, needs_rescan becomes true until cleared.
	assert!(step(&mut s, 1, Absent).forget);
	assert_eq!(tracked(&s), MAX_PATHS - 1);
	assert!(needs_rescan(&s));

	clear_overflow(&mut s);
	assert!(!overflowed(&s));
	assert!(!needs_rescan(&s));

	// Ticket counter was not burned by the 10k rejected announcements: next ticket is MAX_PATHS.
	let reopened = step(&mut s, 999, Rebind);
	assert_eq!(reopened.action, Idle);
	assert!(!reopened.forget);
	assert_eq!(tracked(&s), MAX_PATHS);
	for _ in 0..MAX_PATHS - 2 {
		let a = admit(&mut s).unwrap();
		assert_eq!(step(&mut s, a.path, TaskEnded).action, StartWatch);
	}
	assert_eq!(
		admit(&mut s),
		Some(Admission {
			path: 999,
			ticket: MAX_PATHS as u64,
		})
	);
}

#[test]
fn zero_max_paths_rejects_everything_without_rescan_loop() {
	let mut s = new(Some(4), 0);
	let fx = step(&mut s, 0, Present);
	assert_eq!(fx.action, Idle);
	assert!(fx.forget);
	assert_eq!(tracked(&s), 0);
	assert_eq!(waiting(&s), 0);
	assert!(overflowed(&s));
	assert!(!needs_rescan(&s));
}

#[test]
fn rebind_preserves_live_reads_watches_and_revives_free_slots() {
	let mut s = new(Some(2), 4);
	// Path 0: active read (Slot::Watch) -> Rebind must not cancel it.
	step(&mut s, 0, Present);
	assert_eq!(admit(&mut s).unwrap().path, 0);
	let fx = step(&mut s, 0, Rebind);
	assert_eq!(fx.action, Idle);
	assert!(!fx.forget);

	// Path 1: finished watch -> Rebind must not abort the watch.
	step(&mut s, 1, Present);
	assert_eq!(admit(&mut s).unwrap().path, 1);
	assert_eq!(step(&mut s, 1, TaskEnded).action, StartWatch);
	let fx = step(&mut s, 1, Rebind);
	assert_eq!(fx.action, Idle);
	assert!(!fx.forget);
	// Watch is still alive and can fire normally.
	assert_eq!(step(&mut s, 1, WatchChanged(true)).action, Idle);
	assert_eq!(admit(&mut s).unwrap().path, 1);

	// Path 0 goes Absent (Slot::Free), then Rebind revives it to Slot::Wait without a second cancel.
	assert_eq!(step(&mut s, 0, Absent).action, CancelSlot(Disconnected));
	let fx = step(&mut s, 0, Rebind);
	assert_eq!(fx.action, Idle);
	assert!(!fx.forget);
	// When its task ends, it re-enqueues instead of being forgotten.
	let ended = step(&mut s, 0, TaskEnded);
	assert_eq!(ended.action, Idle);
	assert!(!ended.forget);
	assert_eq!(admit(&mut s).unwrap().path, 0);
}

#[test]
fn random_sequences_match_bounded_reference_model() {
	use std::collections::{BTreeMap, HashMap};

	#[derive(Clone, Copy, PartialEq, Eq)]
	enum Slot {
		Watch,
		Free,
		Wait,
		Read,
	}

	#[derive(Clone, Copy, PartialEq, Eq)]
	enum Place {
		Slot(Slot),
		Waiting(u64),
		Finished,
	}

	let mut seed: u64 = 0x5eed_cafe_1234_5678;
	let mut next_u64 = || {
		seed ^= seed << 13;
		seed ^= seed >> 7;
		seed ^= seed << 17;
		seed
	};

	for (max_viewers, max_paths) in [
		(Some(0), 0),
		(Some(1), 0),
		(Some(1), 1),
		(Some(1), 3),
		(Some(2), 4),
		(Some(4), 2),
		(None, 5),
	] {
		let mut s = new(max_viewers, max_paths);
		let max = max_viewers.unwrap_or(usize::MAX);
		let mut paths: HashMap<usize, Place> = HashMap::new();
		let mut order: BTreeMap<u64, usize> = BTreeMap::new();
		let mut active = 0usize;
		let mut ticket = 0u64;
		let mut overflowed_model = false;

		for _ in 0..8_000 {
			let kind = next_u64() % 10;
			match kind {
				0..=6 => {
					let path = (next_u64() as usize) % (max_paths + 4).max(4);
					let event = match kind {
						0 => Present,
						1 => Absent,
						2 => TaskEnded,
						3 => WatchChanged(true),
						4 => WatchChanged(false),
						5 => Rebind,
						_ => demos_follower::Event::Shutdown,
					};
					let old = paths.get(&path).copied();
					let full = paths.len() == max_paths;
					let (new_place, exp_action, exp_ovf) = match (event, old) {
						(Present, Some(Place::Slot(sl))) => {
							let act = if sl == Slot::Watch { CancelSlot(Replaced) } else { Idle };
							let nxt = match sl {
								Slot::Free | Slot::Wait => Slot::Wait,
								Slot::Watch | Slot::Read => Slot::Read,
							};
							(Some(Place::Slot(nxt)), act, false)
						}
						(Present, Some(Place::Waiting(t))) => (Some(Place::Waiting(t)), Idle, false),
						(Present, Some(Place::Finished)) => {
							let t = ticket;
							ticket += 1;
							(Some(Place::Waiting(t)), AbortWatch, false)
						}
						(Present | Rebind, None) if full => (None, Idle, true),
						(Present | Rebind, None) => {
							let t = ticket;
							ticket += 1;
							(Some(Place::Waiting(t)), Idle, false)
						}
						(Rebind, Some(Place::Slot(Slot::Free))) => (Some(Place::Slot(Slot::Wait)), Idle, false),
						(Rebind, Some(other)) => (Some(other), Idle, false),
						(Absent, Some(Place::Slot(sl))) => {
							let act = if sl == Slot::Watch {
								CancelSlot(Disconnected)
							} else {
								Idle
							};
							(Some(Place::Slot(Slot::Free)), act, false)
						}
						(demos_follower::Event::Shutdown, Some(Place::Slot(sl))) => {
							let act = if sl == Slot::Watch {
								CancelSlot(Disconnected)
							} else {
								Idle
							};
							(None, act, false)
						}
						(Absent | demos_follower::Event::Shutdown, Some(Place::Finished)) => (None, AbortWatch, false),
						(Absent | demos_follower::Event::Shutdown, _) => (None, Idle, false),
						(TaskEnded, Some(Place::Slot(Slot::Watch))) => (Some(Place::Finished), StartWatch, false),
						(TaskEnded, Some(Place::Slot(Slot::Free))) => (None, Idle, false),
						(TaskEnded, Some(Place::Slot(Slot::Wait))) => {
							let t = ticket;
							ticket += 1;
							(Some(Place::Waiting(t)), Idle, false)
						}
						(TaskEnded, Some(Place::Slot(Slot::Read))) => {
							(Some(Place::Slot(Slot::Watch)), StartRead, false)
						}
						(WatchChanged(true), Some(Place::Finished)) => {
							let t = ticket;
							ticket += 1;
							(Some(Place::Waiting(t)), Idle, false)
						}
						(WatchChanged(false), Some(Place::Finished)) => (None, Idle, false),
						(_, other) => (other, Idle, false),
					};
					if let Some(Place::Waiting(t)) = old
						&& !matches!(new_place, Some(Place::Waiting(_)))
					{
						assert_eq!(order.remove(&t), Some(path));
					}
					if let Some(Place::Waiting(t)) = new_place
						&& !matches!(old, Some(Place::Waiting(_)))
					{
						assert!(order.insert(t, path).is_none());
					}
					if matches!(old, Some(Place::Slot(_))) {
						active -= 1;
					}
					if matches!(new_place, Some(Place::Slot(_))) {
						active += 1;
					}
					match new_place {
						Some(p) => {
							paths.insert(path, p);
						}
						None => {
							paths.remove(&path);
						}
					}
					overflowed_model |= exp_ovf;

					let fx = step(&mut s, path, event);
					assert_eq!(fx.action, exp_action);
					assert_eq!(fx.forget, new_place.is_none());
				}
				7 | 8 => {
					let got = admit(&mut s);
					let exp = if active == max {
						None
					} else if let Some((&t, &p)) = order.first_key_value() {
						order.remove(&t);
						paths.insert(p, Place::Slot(Slot::Watch));
						active += 1;
						Some(Admission { path: p, ticket: t })
					} else {
						None
					};
					assert_eq!(got, exp);
				}
				_ => {
					clear_overflow(&mut s);
					overflowed_model = false;
				}
			}

			assert_eq!(tracked(&s), paths.len());
			assert_eq!(waiting(&s), order.len());
			assert!(tracked(&s) <= max_paths);
			assert!(waiting(&s) <= max_paths);
			assert!(active <= max);
			assert_eq!(overflowed(&s), overflowed_model);
			assert_eq!(needs_rescan(&s), overflowed_model && paths.len() < max_paths);
		}

		// Drain clears every remaining tracked path cleanly.
		let mut drained = 0usize;
		while let Some(end) = drain(&mut s) {
			let old = paths.remove(&end.path).unwrap();
			let exp_action = match old {
				Place::Slot(Slot::Watch) => CancelSlot(Disconnected),
				Place::Finished => AbortWatch,
				_ => Idle,
			};
			assert_eq!(end.action, exp_action);
			drained += 1;
		}
		assert!(paths.is_empty());
		assert_eq!(tracked(&s), 0);
		assert_eq!(waiting(&s), 0);
		assert!(drained <= max_paths);
	}
}
