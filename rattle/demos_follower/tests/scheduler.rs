//! Exercise the Rust translation directly, including events the live origin
//! normally coalesces and trees large enough to split and merge nodes.
use demos_follower::{
	Action::{AbortWatch, CancelSlot, Idle, StartRead, StartWatch},
	Admission,
	Event::{Absent, Present, Rebind, TaskEnded, WatchChanged},
	Eviction,
	Reason::{Disconnected, Replaced},
	admit, clear_overflow, drain, evict_if_full, finished, mark_overflow, needs_rescan, new, overflowed,
	reject_if_full, step, tracked, waiting,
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
	assert_eq!(finished(&s), 0);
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
	assert_eq!(finished(&s), 0);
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
	assert_eq!(finished(&s), 4);
	assert_eq!(step(&mut s, 0, Present).action, AbortWatch);
	assert_eq!(step(&mut s, 1, WatchChanged(true)).action, Idle);
	assert!(step(&mut s, 2, WatchChanged(false)).forget);
	assert_eq!(finished(&s), 1);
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
		assert!(!reject_if_full(&mut s));
		let fx = step(&mut s, path, Present);
		assert_eq!(fx.action, Idle);
		assert!(!fx.forget);
	}
	assert_eq!(tracked(&s), MAX_PATHS);
	assert_eq!(waiting(&s), MAX_PATHS);
	assert_eq!(finished(&s), 0);
	assert!(!overflowed(&s));
	assert!(!needs_rescan(&s));

	// Re-announcing or rebinding already-tracked paths while full must not trip overflow.
	assert!(!step(&mut s, 0, Present).forget);
	assert!(!step(&mut s, 0, Rebind).forget);
	assert!(!overflowed(&s));
	assert_eq!(admit(&mut s).unwrap().path, 0);
	assert_eq!(tracked(&s), MAX_PATHS);
	assert_eq!(waiting(&s), MAX_PATHS - 1);

	// Constant-time rejection when full with zero finished watches.
	assert!(reject_if_full(&mut s));
	assert!(overflowed(&s));
	assert_eq!(evict_if_full(&mut s), None);

	// Direct step flood also rejects without growing paths/order or burning tickets.
	for flood in MAX_PATHS..MAX_PATHS + 10_000 {
		let fx = step(&mut s, flood, Present);
		assert_eq!(fx.action, Idle);
		assert!(fx.forget);
		assert_eq!(tracked(&s), MAX_PATHS);
		assert_eq!(waiting(&s), MAX_PATHS - 1);
	}
	assert!(overflowed(&s));
	assert!(!needs_rescan(&s), "still full with no finished watches");

	// Once a tracked path leaves, needs_rescan becomes true until cleared.
	assert!(step(&mut s, 1, Absent).forget);
	assert_eq!(tracked(&s), MAX_PATHS - 1);
	assert!(needs_rescan(&s));

	clear_overflow(&mut s);
	assert!(!overflowed(&s));
	assert!(!needs_rescan(&s));

	// Ticket counter was not burned by rejected announcements: next ticket is MAX_PATHS.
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
fn evict_if_full_reclaims_oldest_finished_watch_fifo() {
	let mut s = new(Some(2), 3);
	for path in [10, 20, 30] {
		step(&mut s, path, Present);
	}
	// Finish 20 before 10, then finish 30: finish order is 20 -> 10 -> 30.
	assert_eq!(admit(&mut s).unwrap().path, 10);
	assert_eq!(admit(&mut s).unwrap().path, 20);
	assert_eq!(step(&mut s, 20, TaskEnded).action, StartWatch);
	assert_eq!(admit(&mut s).unwrap().path, 30);
	assert_eq!(step(&mut s, 10, TaskEnded).action, StartWatch);
	assert_eq!(step(&mut s, 30, TaskEnded).action, StartWatch);
	assert_eq!(finished(&s), 3);

	// Full with finished watches: reject_if_full is false, evict_if_full reclaims oldest (20).
	assert!(!reject_if_full(&mut s));
	assert_eq!(evict_if_full(&mut s), Some(Eviction { path: 20, ticket: 0 }));
	assert_eq!(tracked(&s), 2);
	assert_eq!(finished(&s), 2);
	// Not full now: evict_if_full does nothing until full again.
	assert_eq!(evict_if_full(&mut s), None);

	// Fill again and verify needs_rescan fires whenever overflowed with finished watches,
	// even while all active slots are busy (active == max).
	step(&mut s, 40, Present);
	assert_eq!(evict_if_full(&mut s), Some(Eviction { path: 10, ticket: 1 }));
	step(&mut s, 50, Present);
	assert_eq!(admit(&mut s).unwrap().path, 40);
	assert_eq!(admit(&mut s).unwrap().path, 50);
	assert_eq!(tracked(&s), 3);
	assert_eq!(finished(&s), 1);
	mark_overflow(&mut s);
	assert!(
		needs_rescan(&s),
		"finished watches should trigger rescan even when active == max"
	);
	assert_eq!(evict_if_full(&mut s), Some(Eviction { path: 30, ticket: 2 }));
}

#[test]
fn zero_max_paths_rejects_everything_without_rescan_loop() {
	let mut s = new(Some(4), 0);
	assert!(reject_if_full(&mut s));
	let fx = step(&mut s, 0, Present);
	assert_eq!(fx.action, Idle);
	assert!(fx.forget);
	assert_eq!(tracked(&s), 0);
	assert_eq!(waiting(&s), 0);
	assert_eq!(finished(&s), 0);
	assert!(overflowed(&s));
	assert!(!needs_rescan(&s));
	assert_eq!(evict_if_full(&mut s), None);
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
		Finished(u64),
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
		let mut watches: BTreeMap<u64, usize> = BTreeMap::new();
		let mut active = 0usize;
		let mut ticket = 0u64;
		let mut watch_ticket = 0u64;
		let mut overflowed_model = false;

		for _ in 0..8_000 {
			let kind = next_u64() % 13;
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
						(Present, Some(Place::Finished(_))) => {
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
						(Absent | demos_follower::Event::Shutdown, Some(Place::Finished(_))) => {
							(None, AbortWatch, false)
						}
						(Absent | demos_follower::Event::Shutdown, _) => (None, Idle, false),
						(TaskEnded, Some(Place::Slot(Slot::Watch))) => {
							let w = watch_ticket;
							watch_ticket += 1;
							(Some(Place::Finished(w)), StartWatch, false)
						}
						(TaskEnded, Some(Place::Slot(Slot::Free))) => (None, Idle, false),
						(TaskEnded, Some(Place::Slot(Slot::Wait))) => {
							let t = ticket;
							ticket += 1;
							(Some(Place::Waiting(t)), Idle, false)
						}
						(TaskEnded, Some(Place::Slot(Slot::Read))) => {
							(Some(Place::Slot(Slot::Watch)), StartRead, false)
						}
						(WatchChanged(true), Some(Place::Finished(_))) => {
							let t = ticket;
							ticket += 1;
							(Some(Place::Waiting(t)), Idle, false)
						}
						(WatchChanged(false), Some(Place::Finished(_))) => (None, Idle, false),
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
					if let Some(Place::Finished(w)) = old
						&& !matches!(new_place, Some(Place::Finished(_)))
					{
						assert_eq!(watches.remove(&w), Some(path));
					}
					if let Some(Place::Finished(w)) = new_place
						&& !matches!(old, Some(Place::Finished(_)))
					{
						assert!(watches.insert(w, path).is_none());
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
				9 => {
					let got = evict_if_full(&mut s);
					let exp = if paths.len() < max_paths {
						None
					} else if let Some((&w, &p)) = watches.first_key_value() {
						watches.remove(&w);
						assert!(matches!(paths.remove(&p), Some(Place::Finished(wt)) if wt == w));
						Some(Eviction { path: p, ticket: w })
					} else {
						None
					};
					assert_eq!(got, exp);
				}
				10 => {
					let got = reject_if_full(&mut s);
					let exp = paths.len() == max_paths && watches.is_empty();
					overflowed_model |= exp;
					assert_eq!(got, exp);
				}
				11 => {
					clear_overflow(&mut s);
					overflowed_model = false;
				}
				_ => {
					mark_overflow(&mut s);
					overflowed_model = true;
				}
			}

			assert_eq!(tracked(&s), paths.len());
			assert_eq!(waiting(&s), order.len());
			assert_eq!(finished(&s), watches.len());
			assert!(tracked(&s) <= max_paths);
			assert!(waiting(&s) <= max_paths);
			assert!(finished(&s) <= max_paths);
			assert!(active <= max);
			assert_eq!(overflowed(&s), overflowed_model);
			assert_eq!(
				needs_rescan(&s),
				overflowed_model && (paths.len() < max_paths || !watches.is_empty())
			);
		}

		// Drain clears every remaining tracked path cleanly.
		let mut drained = 0usize;
		while let Some(end) = drain(&mut s) {
			let old = paths.remove(&end.path).unwrap();
			let exp_action = match old {
				Place::Slot(Slot::Watch) => CancelSlot(Disconnected),
				Place::Finished(_) => AbortWatch,
				_ => Idle,
			};
			assert_eq!(end.action, exp_action);
			drained += 1;
		}
		assert!(paths.is_empty());
		assert_eq!(tracked(&s), 0);
		assert_eq!(waiting(&s), 0);
		assert_eq!(finished(&s), 0);
		assert!(drained <= max_paths);
	}
}
