//! Cross-check mir2rs generated Rust against Rattle's MIR interpreter (`mir/cases.txt`).
use std::num::NonZeroU8;

use boy_core::{
	Buttons, Command, Crowd, Label, Queue, Stats, Track, Wake, accepts, boy_cases, breakdown, echo, held, max_command,
	playing, press, reanchor, skipped, stages, tick, wake,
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

fn label_tag(l: Label) -> u64 {
	match l {
		Label::Encode => 1,
		Label::Received => 2,
		Label::Decoded => 3,
		Label::Rendered => 4,
		Label::Input => 5,
	}
}

fn wake_tag(w: Wake) -> u64 {
	match w {
		Wake::Resume => 1,
		Wake::Wait => 2,
		Wake::End => 3,
	}
}

fn viewer_name(idx: u8) -> String {
	let mut s = String::from("p");
	let hi = (idx / 10) % 10;
	let lo = idx % 10;
	s.push(b'0'.wrapping_add(hi) as char);
	s.push(b'0'.wrapping_add(lo) as char);
	s
}

fn make_buttons(arg: u8, now: u64) -> Buttons {
	let controller = arg % 3;
	let mut mask = 0u8;
	mask = press(mask, arg % 9);
	mask = press(mask, arg.wrapping_add(3) % 8);
	let mut raw: Vec<(String, f64)> = Vec::new();
	if arg & 1 != 0 {
		raw.push((String::from("received"), 10.0));
	}
	if arg & 2 != 0 {
		raw.push((String::from("decoded"), 20.0));
	}
	if arg & 4 != 0 {
		raw.push((String::from("rendered"), 30.0));
	}
	let ts = stages(raw);
	let ec = echo(Some(u32::from(arg)), Some(now / 1_000_000));
	Buttons {
		controller,
		mask,
		timestamps: ts,
		echo: ec,
	}
}

fn from_safe_rust(bytes: &[u8]) -> u64 {
	let mut hash: u64 = 0xcbf29ce484222325;
	let mut video = Track::Idle;
	let mut audio = Track::Idle;
	let mut queue = Queue::new();
	let mut stats = Stats::new(0);
	let two = NonZeroU8::new(2).unwrap();
	let one = NonZeroU8::new(1).unwrap();
	let mut crowd = Crowd::new(two);
	let mut now: u64 = 0;
	let mut last_tick: Option<u64> = None;

	queue.resume();
	hash = fold(hash, max_command() as u64);

	for &b in bytes {
		now = now.saturating_add((u64::from(b) & 7).wrapping_mul(6_000_000_000));
		let op = b & 15;
		let arg = b >> 4;

		match op {
			0 => {
				video = video.update((arg & 1) != 0);
				audio = audio.update((arg & 2) != 0);
				let sk = skipped(u128::from(arg).wrapping_mul(10), 50);
				hash = fold(hash, u64::from(video.active()));
				hash = fold(hash, if audio.active() { 2 } else { 0 });
				hash = fold(hash, if playing(video, audio) { 4 } else { 0 });
				hash = fold(hash, if sk { 8 } else { 0 });
				hash = fold(hash, if reanchor(audio, sk) { 16 } else { 0 });
				hash = fold(hash, wake_tag(wake((arg & 4) != 0, (arg & 8) != 0)));
			}
			1 => {
				if arg & 1 == 0 {
					queue.resume();
				} else {
					queue.park();
				}
				hash = fold(hash, if queue.accepting() { 11 } else { 10 });
			}
			2 | 3 => {
				let id = viewer_name(arg);
				let btns = make_buttons(arg, now);
				hash = fold(hash, u64::from(held(btns.mask, arg % 9)));
				hash = fold(hash, if accepts(&id) { 2 } else { 0 });
				queue.record(id, Command::Buttons(btns));
			}
			4 => {
				queue.record(viewer_name(arg), Command::Reset);
			}
			5 => {
				queue.record(viewer_name(arg), Command::Left);
			}
			6 | 7 => {
				let batch = queue.take();
				hash = fold(hash, batch.len() as u64);
				hash = fold(hash, u64::from(batch.is_empty()));
				hash = fold(hash, batch.keys().len() as u64);
				let tally = crowd.frame(batch, now, 100_000_000, 5_000_000);
				hash = fold(hash, tally.votes);
				hash = fold(hash, tally.needed);
				hash = fold(hash, u64::from(tally.passed()));
				hash = fold(hash, u64::from(crowd.union(None)));
				hash = fold(hash, u64::from(crowd.union(Some(0))));
				hash = fold(hash, u64::from(crowd.union(Some(1))));
				let probe = viewer_name(arg);
				if let Some(p) = crowd.player(&probe) {
					hash = fold(hash, u64::from(p.buttons.controller));
					hash = fold(hash, u64::from(p.buttons.mask));
				}
				hash = fold(hash, crowd.players().len() as u64);
			}
			8 => {
				let mut batch = queue.take();
				for _ in 0..4usize {
					match batch.pop_first() {
						None => break,
						Some((id, ch)) => {
							hash = fold(hash, id.len() as u64);
							hash = fold(hash, u64::from(ch.left));
							hash = fold(hash, if ch.reset { 2 } else { 0 });
							if let Some(bt) = ch.buttons {
								hash = fold(hash, u64::from(bt.mask));
							}
						}
					}
				}
			}
			9 => {
				if arg.is_multiple_of(3) {
					crowd.reset();
				} else if arg % 3 == 1 {
					crowd.park();
				} else {
					crowd = Crowd::new(if arg & 1 == 0 { one } else { two });
				}
				hash = fold(hash, crowd.players().len() as u64);
			}
			10 => {
				if arg & 4 != 0 {
					stats.resume(now);
				}
				stats.frame(now.saturating_add(500_000_000), (arg & 1) != 0, (arg & 2) != 0);
				let rep = stats.report(now.saturating_add(1_500_000_000));
				hash = fold(hash, rep.video_secs);
				hash = fold(hash, rep.audio_secs);
				hash = fold(hash, rep.emulation_secs);
				hash = fold(hash, rep.wall_secs);
			}
			11 => {
				let group = if arg & 1 != 0 {
					Some(u64::from(arg).wrapping_mul(10))
				} else {
					None
				};
				last_tick = tick(last_tick, group, u64::from(arg).wrapping_mul(7));
				hash = fold(hash, last_tick.unwrap_or(999));
				let btns = make_buttons(arg, now);
				let parts = breakdown(3_000_000, 50_000_000, btns.timestamps);
				hash = fold(hash, parts.len() as u64);
				for part in parts {
					hash = fold(hash, label_tag(part.label));
					hash = fold(hash, u64::from(part.ms));
				}
			}
			12 => {
				queue.resume();
				for i in 0..16u8 {
					let id = viewer_name(i);
					let btns = make_buttons(i & 1, now);
					queue.record(id.clone(), Command::Buttons(btns));
					if i.is_multiple_of(2) {
						queue.record(id, Command::Reset);
					}
				}
				let batch = queue.take();
				let tally = crowd.frame(batch, now, 80_000_000, 2_000_000);
				hash = fold(hash, tally.votes);
				hash = fold(hash, tally.needed);
				hash = fold(hash, crowd.players().len() as u64);
				now = now.saturating_add(31_000_000_000);
				let empty = queue.take();
				let after = crowd.frame(empty, now, 80_000_000, 2_000_000);
				hash = fold(hash, after.votes);
				hash = fold(hash, after.needed);
			}
			13 => {
				hash = fold(hash, u64::from(accepts("")));
				hash = fold(hash, if accepts("a/b") { 2 } else { 0 });
				hash = fold(hash, if accepts("a\\b") { 4 } else { 0 });
				hash = fold(hash, if accepts("alice") { 8 } else { 0 });
				let ok = echo(Some(1), Some((1u64 << 53) - 1));
				let bad = echo(Some(1), Some(1u64 << 53));
				hash = fold(hash, if ok.is_some() { 16 } else { 0 });
				hash = fold(hash, if bad.is_some() { 32 } else { 0 });
				let raw = vec![
					(String::from("decoded"), -1.0),
					(String::from("decoded"), 5.0),
					(String::from("rendered"), 15.0),
					(String::from("unknown"), 99.0),
				];
				let st = stages(raw);
				hash = fold(hash, u64::from(st.received.is_some()));
				hash = fold(hash, if st.decoded.is_some() { 2 } else { 0 });
				hash = fold(hash, if st.rendered.is_some() { 4 } else { 0 });
			}
			_ => {
				let id = viewer_name(arg);
				queue.record(id.clone(), Command::Buttons(make_buttons(0, now)));
				queue.record(id.clone(), Command::Reset);
				if arg & 1 != 0 {
					queue.record(id.clone(), Command::Left);
				}
				if arg & 2 != 0 {
					queue.record(id, Command::Buttons(make_buttons(1, now)));
				}
				hash = fold(hash, 99);
			}
		}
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
		assert_eq!(func, "boy_cases");
		let bytes = parse_hex(hex);
		assert_eq!(boy_cases(&bytes), expected, "mir2rs mismatch on {hex}");
		assert_eq!(from_safe_rust(&bytes), expected, "safe-rust mismatch on {hex}");
		count += 1;
	}
	assert!(count > 0, "mir/cases.txt must not be empty");
}
