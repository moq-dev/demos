//! Cross-check mir2rs generated Rust against Rattle's MIR interpreter (`mir/cases.txt`).
use demos_lease::{
	ExclusiveLease, LeaseCommand, MotionUpdate, Parked, accept, estopped, expire, lease_cases, left, new, pilot,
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

fn command_from(n: u8) -> LeaseCommand {
	match n % 4 {
		0 => LeaseCommand::Motion,
		1 => LeaseCommand::Estop,
		2 => LeaseCommand::ResetEstop,
		_ => LeaseCommand::Respawn,
	}
}

fn command_tag(c: LeaseCommand) -> u64 {
	match c {
		LeaseCommand::Motion => 1,
		LeaseCommand::Estop => 2,
		LeaseCommand::ResetEstop => 3,
		LeaseCommand::Respawn => 4,
	}
}

fn motion_tag(m: MotionUpdate) -> u64 {
	match m {
		MotionUpdate::Keep => 1,
		MotionUpdate::Clear => 2,
		MotionUpdate::Store => 3,
	}
}

fn fold_parked(mut hash: u64, p: Option<Parked>) -> u64 {
	match p {
		None => fold(hash, 0),
		Some(pk) => {
			hash = fold(hash, command_tag(pk.command));
			fold(hash, u64::from(pk.ignored))
		}
	}
}

fn step_ns(code: u8) -> u128 {
	match code {
		0 => 0,
		1 => 1,
		2 => 250_000_000,
		3 => 999_999_999,
		4 => 1_000_000_000,
		5 => 10_000_000_000,
		6 => 29_999_999_999,
		_ => 30_000_000_000,
	}
}

fn from_safe_rust(bytes: &[u8]) -> u64 {
	let mut lease: ExclusiveLease = new(1_000_000_000, 30_000_000_000);
	let mut parked: Option<Parked> = None;
	let mut now: u128 = 0;
	let mut hash: u64 = 0xcbf29ce484222325;

	for &b in bytes {
		now = now.saturating_add(step_ns(b >> 5));
		let op = b & 31;
		if op < 16 {
			let owner = (op & 1) != 0;
			let same = (op & 2) != 0;
			let cmd = command_from(op >> 2);
			let res = accept(&mut lease, owner, parked, cmd, same, now);
			if res.expiry.expired
				&& let Some(pk) = res.expiry.park
			{
				parked = Some(pk);
			}
			if res.applied && !owner {
				parked = None;
			}
			hash = fold(hash, u64::from(res.applied));
			hash = fold(hash, u64::from(res.expiry.expired));
			hash = fold(hash, motion_tag(res.motion));
			hash = fold_parked(hash, res.expiry.park);
		} else if op < 20 {
			let res = expire(&mut lease, now);
			if let Some(pk) = res.park {
				parked = Some(pk);
			}
			hash = fold(hash, u64::from(res.expired));
			hash = fold_parked(hash, res.park);
		} else if op < 24 {
			let owner = (op & 1) != 0;
			let takeover = (op & 2) != 0;
			if left(&mut lease, owner, takeover) {
				parked = None;
				hash = fold(hash, 101);
			} else {
				hash = fold(hash, 100);
			}
		} else if op < 28 {
			let watchdog = step_ns(op & 3);
			let idle = step_ns(((op & 3).wrapping_add(4)) & 7);
			lease = new(watchdog, idle);
			parked = None;
			now = 0;
			hash = fold(hash, 200u64.wrapping_add(u64::from(op)));
		} else {
			let cmd = command_from(op & 3);
			let same = (b & 32) != 0;
			let res = accept(&mut lease, false, parked, cmd, same, now);
			hash = fold(hash, u64::from(res.applied));
			hash = fold(hash, motion_tag(res.motion));
		}
		hash = fold(hash, u64::from(pilot(lease)));
		hash = fold(hash, if estopped(lease) { 2 } else { 0 });
	}
	hash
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
		assert_eq!(func, "lease_cases");
		let bytes = parse_hex(hex);
		assert_eq!(lease_cases(&bytes), expected, "mir2rs mismatch on {hex}");
		assert_eq!(from_safe_rust(&bytes), expected, "safe-rust mismatch on {hex}");
		count += 1;
	}
	assert!(count > 0, "mir/cases.txt must not be empty");
}
