//! Cross-check mir2rs generated Rust against Rattle's MIR interpreter (`mir/cases.txt`).
use demos_follower::{
	Action, Effects, Event, Reason, Scheduler, admit, clear_overflow, drain, evict_if_full, finished, follower_cases,
	mark_overflow, needs_rescan, new, overflowed, reject_if_full, step, tracked, waiting,
};

const CASES: &str = include_str!("../mir/cases.txt");

fn parse_hex(hex: &str) -> Vec<u8> {
	assert!(hex.len().is_multiple_of(2), "odd hex length: {hex}");
	(0..hex.len())
		.step_by(2)
		.map(|i| u8::from_str_radix(&hex[i..i + 2], 16).expect("valid hex byte"))
		.collect()
}

fn fold(hash: u64, word: u64) -> u64 {
	(hash ^ word).wrapping_mul(0x100000001b3)
}

fn action_tag(a: Action) -> u64 {
	match a {
		Action::Idle => 1,
		Action::StartRead => 2,
		Action::StartWatch => 3,
		Action::AbortWatch => 4,
		Action::CancelSlot(Reason::Replaced) => 5,
		Action::CancelSlot(Reason::Disconnected) => 6,
		Action::DrainAll => 7,
	}
}

fn fold_fx(mut hash: u64, fx: Effects) -> u64 {
	hash = fold(hash, action_tag(fx.action));
	fold(hash, u64::from(fx.forget))
}

fn fold_state(mut hash: u64, s: &Scheduler) -> u64 {
	hash = fold(hash, tracked(s) as u64);
	hash = fold(hash, waiting(s) as u64);
	hash = fold(hash, finished(s) as u64);
	hash = fold(hash, u64::from(overflowed(s)));
	hash = fold(hash, if needs_rescan(s) { 2 } else { 0 });
	hash
}

fn from_safe_rust(bytes: &[u8]) -> u64 {
	let mut s = new(Some(3), 24);
	let mut hash: u64 = 0xcbf29ce484222325;
	let mut seq: usize = 0;

	for &b in bytes {
		let op = b & 15;
		let arg = (b >> 4) as usize;
		let path = arg.wrapping_add(seq) % 28;
		seq = seq.wrapping_add(1);

		match op {
			0 => hash = fold_fx(hash, step(&mut s, path, Event::Present)),
			1 => hash = fold_fx(hash, step(&mut s, path, Event::Absent)),
			2 => hash = fold_fx(hash, step(&mut s, path, Event::TaskEnded)),
			3 => hash = fold_fx(hash, step(&mut s, path, Event::WatchChanged(true))),
			4 => hash = fold_fx(hash, step(&mut s, path, Event::WatchChanged(false))),
			5 => hash = fold_fx(hash, step(&mut s, path, Event::Rebind)),
			6 => hash = fold_fx(hash, step(&mut s, path, Event::Shutdown)),
			7 | 8 => match admit(&mut s) {
				None => hash = fold(hash, 10),
				Some(a) => {
					hash = fold(hash, 11);
					hash = fold(hash, a.path as u64);
					hash = fold(hash, a.ticket);
				}
			},
			9 => match evict_if_full(&mut s) {
				None => hash = fold(hash, 20),
				Some(e) => {
					hash = fold(hash, 21);
					hash = fold(hash, e.path as u64);
					hash = fold(hash, e.ticket);
				}
			},
			10 => match drain(&mut s) {
				None => hash = fold(hash, 30),
				Some(d) => {
					hash = fold(hash, 31);
					hash = fold(hash, d.path as u64);
					hash = fold(hash, action_tag(d.action));
				}
			},
			11 => hash = fold(hash, if reject_if_full(&mut s) { 41 } else { 40 }),
			12 => {
				mark_overflow(&mut s);
				hash = fold(hash, 50);
			}
			13 => {
				clear_overflow(&mut s);
				hash = fold(hash, 60);
			}
			14 => {
				let max = if arg.is_multiple_of(3) { None } else { Some(arg % 4) };
				let max_paths = if arg == 0 { 0 } else { 4usize.wrapping_add(arg) };
				s = new(max, max_paths);
				hash = fold(hash, 70u64.wrapping_add(arg as u64));
			}
			_ => {
				for i in 0..16usize {
					let p = i.wrapping_mul(3).wrapping_add(arg) % 24;
					hash = fold_fx(hash, step(&mut s, p, Event::Present));
				}
				for _ in 0..4usize {
					if let Some(a) = admit(&mut s) {
						hash = fold(hash, (a.path as u64) ^ a.ticket);
						hash = fold_fx(hash, step(&mut s, a.path, Event::TaskEnded));
					}
				}
				for i in 0..6usize {
					let p = i.wrapping_mul(2).wrapping_add(arg) % 24;
					hash = fold_fx(hash, step(&mut s, p, Event::Absent));
				}
			}
		}
		hash = fold_state(hash, &s);
	}

	if bytes.len() % 2 == 1 {
		for _ in 0..32usize {
			match drain(&mut s) {
				None => break,
				Some(d) => {
					hash = fold(hash, d.path as u64);
					hash = fold(hash, action_tag(d.action));
				}
			}
		}
	}
	fold_state(hash, &s)
}

#[test]
fn mir_interpreter_matches_generated_rust_and_safe_exports() {
	let mut count = 0;
	for line in CASES.lines() {
		let mut parts = line.split(' ');
		let func = parts.next().expect("function name");
		let hex = parts.next().expect("hex input");
		let expected: u64 = parts
			.next()
			.expect("recorded MIR interpreter answer")
			.parse()
			.expect("u64 answer");
		assert_eq!(func, "follower_cases");
		let bytes = parse_hex(hex);
		assert_eq!(follower_cases(&bytes), expected, "mir2rs mismatch on {hex}");
		assert_eq!(from_safe_rust(&bytes), expected, "safe-rust mismatch on {hex}");
		count += 1;
	}
	assert!(count > 0, "mir/cases.txt must not be empty");
}
