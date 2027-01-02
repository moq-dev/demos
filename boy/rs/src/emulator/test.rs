use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

use boy_core::{Buttons, Command, Queue};

use super::Button::*;
use super::*;

const VOTE_WINDOW: Duration = Duration::from_secs(30);

/// What a [`FakeCore`] was told, shared with the test.
#[derive(Default)]
struct Log {
	held: BTreeMap<u8, Vec<Button>>,
	resets: usize,
}

/// A console that only records its input.
struct FakeCore {
	controllers: u8,
	log: Arc<Mutex<Log>>,
}

impl Core for FakeCore {
	fn width(&self) -> u32 {
		16
	}
	fn height(&self) -> u32 {
		16
	}
	fn frame_duration(&self) -> Duration {
		Duration::from_millis(16)
	}
	fn audio_sample_rate(&self) -> u32 {
		48_000
	}
	fn audio_layout(&self) -> moq_audio::Layout {
		moq_audio::Layout::Mono
	}
	fn controllers(&self) -> u8 {
		self.controllers
	}
	fn reset(&mut self) -> Result<()> {
		self.log.lock().unwrap().resets += 1;
		Ok(())
	}
	fn tick(&mut self) -> Result<()> {
		Ok(())
	}
	fn frame_i420(&mut self) -> Result<moq_video::I420> {
		let size = moq_video::Size::new(16, 16);
		Ok(moq_video::I420::new(size, vec![0x80; moq_video::I420::len(size)?])?.with_color(VIDEO_COLOR))
	}
	fn drain_audio(&mut self) -> Bytes {
		Bytes::new()
	}
	fn clear_audio(&mut self) {}
	fn set_buttons(&mut self, controller: u8, held: Held) {
		let held = held.buttons();
		self.log.lock().unwrap().held.insert(controller, held);
	}
}

fn emulator(controllers: u8) -> (Emulator, Arc<Mutex<Log>>) {
	let log = Arc::new(Mutex::new(Log::default()));
	let core = FakeCore {
		controllers,
		log: log.clone(),
	};
	(Emulator::with_core(Box::new(core)), log)
}

impl Emulator {
	pub(crate) fn for_test(controllers: u8) -> Self {
		emulator(controllers).0
	}

	fn snapshot(&self) -> Status {
		Status::new(self, crate::stats::Stats::new().report(), None)
	}

	fn pressed_buttons(&self) -> BTreeSet<Button> {
		self.snapshot().buttons.into_iter().collect()
	}

	fn viewer_buttons(&self) -> BTreeMap<String, Vec<Button>> {
		self.snapshot().inputs
	}

	fn slots(&self) -> BTreeMap<u8, BTreeMap<String, Vec<Button>>> {
		self.snapshot().slots
	}
}

fn buttons(controller: u8, held: impl IntoIterator<Item = Button>) -> Command {
	Command::Buttons(Buttons {
		controller,
		mask: held.into_iter().collect::<Held>().0,
		timestamps: boy_core::stages(vec![]),
		echo: Some(boy_core::Echo { seq: 1, sent_ms: 17 }),
	})
}

fn left() -> Command {
	Command::Left
}

fn vote() -> Command {
	Command::Reset
}

fn frame<const N: usize>(emu: &mut Emulator, now: Instant, status: &mut Status, changes: [(&str, Command); N]) -> bool {
	let mut queue = Queue::new();
	queue.resume();
	for (id, command) in changes {
		queue.record(id.into(), command);
	}
	emu.apply(queue.take(), now, Duration::ZERO, Duration::ZERO, status)
		.unwrap()
		.0
}

fn send(emu: &mut Emulator, id: &str, change: Command) {
	let mut status = Status::new(emu, crate::stats::Stats::new().report(), None);
	frame(emu, Instant::now(), &mut status, [(id, change)]);
}

#[test]
fn overlapping_inputs_follow_their_viewers() {
	let (mut emu, log) = emulator(1);
	send(&mut emu, "two", buttons(0, [B, A, Up]));
	send(&mut emu, "one", buttons(0, [Start, A]));
	assert_eq!(
		emu.viewer_buttons(),
		BTreeMap::from([("one".into(), vec![A, Start]), ("two".into(), vec![Up, A, B])])
	);
	assert_eq!(emu.pressed_buttons().into_iter().collect::<Vec<_>>(), [Up, A, B, Start]);
	assert_eq!(log.lock().unwrap().held[&0], [Up, A, B, Start]);

	send(&mut emu, "two", buttons(0, []));
	assert_eq!(emu.viewer_buttons(), BTreeMap::from([("one".into(), vec![A, Start])]));
	assert_eq!(emu.pressed_buttons(), [A, Start].into());
	send(&mut emu, "one", left());
	assert!(emu.viewer_buttons().is_empty());
	assert!(log.lock().unwrap().held[&0].is_empty());

	send(&mut emu, "one", buttons(0, [Down]));
	emu.reset().unwrap();
	assert!(emu.viewer_buttons().is_empty());
	assert!(log.lock().unwrap().held[&0].is_empty());
}

#[test]
fn each_controller_is_its_own_union() {
	let (mut emu, log) = emulator(3);
	send(&mut emu, "one", buttons(0, [Left, A]));
	send(&mut emu, "two", buttons(1, [Right]));
	send(&mut emu, "three", buttons(1, [Right, B]));
	assert_eq!(
		log.lock().unwrap().held,
		BTreeMap::from([(0, vec![Left, A]), (1, vec![Right, B]), (2, vec![])])
	);
	assert_eq!(
		emu.slots(),
		BTreeMap::from([
			(0, BTreeMap::from([("one".into(), vec![Left, A])])),
			(
				1,
				BTreeMap::from([("three".into(), vec![Right, B]), ("two".into(), vec![Right])])
			),
			(2, BTreeMap::new()),
		])
	);
	// Viewers that predate controllers read these, which span all of them.
	assert_eq!(emu.pressed_buttons(), [Left, Right, A, B].into());
	assert_eq!(emu.viewer_buttons()["three"], [Right, B]);

	// One of two holders letting go changes nothing, and stays listed as an idle player.
	send(&mut emu, "two", buttons(1, []));
	assert_eq!(log.lock().unwrap().held[&1], [Right, B]);
	assert_eq!(emu.slots()[&1]["two"], []);
	assert!(!emu.viewer_buttons().contains_key("two"));

	// Switching controllers takes the held buttons along.
	send(&mut emu, "three", buttons(2, [B]));
	assert_eq!(
		log.lock().unwrap().held,
		BTreeMap::from([(0, vec![Left, A]), (1, vec![]), (2, vec![B])])
	);

	send(&mut emu, "three", left());
	assert!(log.lock().unwrap().held[&2].is_empty());
	assert!(emu.slots()[&2].is_empty());

	// A controller that isn't plugged in releases what the viewer held.
	send(&mut emu, "one", buttons(3, [Up]));
	assert!(log.lock().unwrap().held.values().all(Vec::is_empty));
	assert_eq!(emu.slots().len(), 3);
}

#[test]
fn invalid_controllers_and_departures_evict_latency_and_votes() {
	let (mut emu, _) = emulator(2);
	let mut status = Status::new(&emu, crate::stats::Stats::new().report(), None);
	let now = Instant::now();
	frame(
		&mut emu,
		now,
		&mut status,
		[("a", buttons(0, [A])), ("b", buttons(1, [])), ("c", buttons(255, []))],
	);
	let wire: serde_json::Value = serde_json::from_str(include_str!("../../../wire.json")).unwrap();
	assert_eq!(serde_json::to_value(&status).unwrap()["echoes"]["a"], wire["echo"]);
	assert_eq!(status.latency.keys().collect::<Vec<_>>(), ["a", "b"]);
	assert!(!frame(&mut emu, now, &mut status, [("a", vote())]));
	assert!(status.reset.is_some());
	assert!(!frame(
		&mut emu,
		now,
		&mut status,
		[("a", buttons(2, [])), ("b", left())]
	));
	assert!(status.latency.is_empty());
	assert!(status.echoes.is_empty());
	assert!(status.buttons.is_empty());
	assert!(status.reset.is_none());
}

#[test]
fn cooldown_survives_identity_churn_departures_and_parking() {
	for controllers in [1, 2] {
		let (mut emu, log) = emulator(controllers);
		let mut status = Status::new(&emu, crate::stats::Stats::new().report(), None);
		let now = Instant::now();
		if controllers == 1 {
			frame(&mut emu, now, &mut status, [("player", buttons(0, [A]))]);
		}
		assert!(frame(&mut emu, now, &mut status, [("first", vote())]));
		emu.park();
		for i in 1..1000 {
			let id = i.to_string();
			assert!(!frame(
				&mut emu,
				now.saturating_add(Duration::from_millis(i)),
				&mut status,
				[(&id, vote())]
			));
			assert!(status.reset.is_none());
		}
		let later = now.saturating_add(VOTE_WINDOW);
		assert!(!frame(&mut emu, later, &mut status, []));
		assert!(frame(&mut emu, later, &mut status, [("second", vote())]));
		assert_eq!(log.lock().unwrap().resets, 2);
	}
}

#[test]
fn reset_can_be_the_first_command_and_repeats_do_not_extend_the_window() {
	let (mut emu, log) = emulator(2);
	let mut status = Status::new(&emu, crate::stats::Stats::new().report(), None);
	let now = Instant::now();
	assert!(!frame(
		&mut emu,
		now,
		&mut status,
		[("idle", vote()), ("one", buttons(0, [A])), ("two", buttons(1, []))]
	));
	assert_eq!(status.reset, Some(ResetVotes { votes: 1, needed: 3 }));
	assert!(!frame(
		&mut emu,
		now.saturating_add(Duration::from_secs(29)),
		&mut status,
		[("idle", vote())]
	));
	let later = now.saturating_add(VOTE_WINDOW);
	assert!(!frame(&mut emu, later, &mut status, []));
	assert_eq!(status.reset, None);
	assert!(!frame(
		&mut emu,
		later,
		&mut status,
		[("one", vote()), ("idle", vote())]
	));
	assert_eq!(status.reset, Some(ResetVotes { votes: 2, needed: 3 }));
	assert!(frame(&mut emu, later, &mut status, [("two", vote())]));
	assert_eq!(status.reset, None);
	assert!(status.buttons.is_empty());
	assert!(status.slots[&0].contains_key("one"));
	assert_eq!(log.lock().unwrap().resets, 1);
}

#[test]
fn a_departure_can_settle_a_vote_but_a_park_discards_it() {
	let (mut emu, _) = emulator(2);
	let mut status = Status::new(&emu, crate::stats::Stats::new().report(), None);
	let now = Instant::now();
	for park in [true, false] {
		frame(
			&mut emu,
			now,
			&mut status,
			[("one", buttons(0, [A])), ("two", buttons(1, []))],
		);
		assert!(!frame(&mut emu, now, &mut status, [("one", vote())]));
		if park {
			emu.park();
			assert!(emu.pressed_buttons().is_empty());
		}
		assert_eq!(frame(&mut emu, now, &mut status, [("two", left())]), !park);
	}
}

#[test]
fn the_extension_picks_the_console() {
	let dir = std::env::temp_dir().join(format!("moq-boy-{}", std::process::id()));
	std::fs::create_dir_all(&dir).unwrap();
	let write = |name: &str, rom: &[u8]| {
		let path = dir.join(name);
		std::fs::write(&path, rom).unwrap();
		path
	};

	let blank = vec![0; 32 * 1024];
	for name in ["game.gb", "game.GBC", "game"] {
		let path = write(name, &blank);
		let emu = Emulator::new(&path, None).unwrap();
		assert_eq!((emu.core().width(), emu.core().controllers()), (160, 1));
		assert!(Emulator::new(&path, Some(1)).is_ok());
		assert!(Emulator::new(&path, Some(2)).is_err());
	}

	let mut nes = b"NES\x1a\x01\x01".to_vec();
	nes.resize(16 + 24 * 1024, 0);
	let emu = Emulator::new(&write("game.NES", &nes), None).unwrap();
	assert_eq!((emu.core().width(), emu.core().controllers()), (256, 2));

	std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn every_button_mask_round_trips_in_wire_order() {
	for mask in 0..=u8::MAX {
		let buttons: Vec<_> = [Up, Down, Left, Right, A, B, Start, Select]
			.into_iter()
			.enumerate()
			.filter_map(|(i, b)| (mask & (1 << i) != 0).then_some(b))
			.collect();
		assert_eq!(Held(mask).buttons(), buttons);
		assert_eq!(buttons.iter().chain(&buttons).copied().collect::<Held>().0, mask);
	}
}

#[test]
fn takeover_invalid_controller_and_vote_settle_against_the_whole_frame() {
	let (mut emu, log) = emulator(4);
	let mut status = emu.snapshot();
	let now = Instant::now();
	assert!(!frame(
		&mut emu,
		now,
		&mut status,
		[("a", vote()), ("z", buttons(3, [A])), ("a", buttons(2, [B])),]
	));
	assert_eq!(status.reset, Some(ResetVotes { votes: 1, needed: 2 }));
	// Replacement drops the old vote. The last button state wins even if invalid.
	assert!(!frame(
		&mut emu,
		now,
		&mut status,
		[
			("a", left()),
			("a", buttons(1, [Up])),
			("z", vote()),
			("z", buttons(0, [Right])),
			("z", buttons(4, [B])),
		]
	));
	assert_eq!(status.reset, None);
	assert_eq!(status.buttons, [Up]);
	assert_eq!(status.latency.keys().collect::<Vec<_>>(), ["a"]);
	assert_eq!(status.echoes.keys().collect::<Vec<_>>(), ["a"]);
	assert_eq!(log.lock().unwrap().held[&1], [Up]);
	assert!(frame(&mut emu, now, &mut status, [("a", vote())]));
	emu.park();
	status.update_buttons(&emu);
	assert!(status.latency.is_empty() && status.echoes.is_empty());
	assert!(status.slots.values().all(BTreeMap::is_empty));
	let before = now.saturating_add(VOTE_WINDOW - Duration::from_nanos(1));
	assert!(!frame(&mut emu, before, &mut status, [("b", vote())]));
	assert!(frame(
		&mut emu,
		now.saturating_add(VOTE_WINDOW),
		&mut status,
		[("b", vote())]
	));
}

/// A minimal mapper-0 NES ROM that enables PPU rendering (`$2001 = 0x1e`, so NTSC
/// runs the real-game 89,341.5-dot average frame) and runs a tight loop.
fn nes_rom(region_byte: u8) -> Vec<u8> {
	const PROGRAM: [u8; 13] = [
		0xa9, 0x01, 0x8d, 0x15, 0x40, // LDA #$01, STA $4015 (enable pulse 1)
		0xa9, 0x1e, 0x8d, 0x01, 0x20, // LDA #$1E, STA $2001 (enable BG + sprites)
		0x4c, 0x0a, 0x80, // JMP $800A
	];
	let mut rom = vec![0; 16];
	rom[..6].copy_from_slice(b"NES\x1a\x01\x01");
	rom[7] = 0x08;
	rom[12] = region_byte;
	let mut prg = vec![0xea; 16 * 1024];
	prg[..PROGRAM.len()].copy_from_slice(&PROGRAM);
	prg[0x3ffc..0x3ffe].copy_from_slice(&[0x00, 0x80]);
	rom.extend(prg);
	rom.extend(vec![0; 8 * 1024]);
	rom
}

/// Tick a real core for `frames` steady-state frames (after 2 warmup frames) and
/// return the total per-channel audio frames emitted.
fn measure_audio_frames(core: &mut dyn Core, frames: u64) -> u64 {
	let channels = core.audio_layout().channels() as usize;
	for _ in 0..2 {
		core.tick().unwrap();
		core.clear_audio();
	}
	let mut audio_frames = 0u64;
	let frame_bytes = channels * std::mem::size_of::<f32>();
	for _ in 0..frames {
		core.tick().unwrap();
		let pcm = core.drain_audio();
		assert_eq!(pcm.len() % frame_bytes, 0);
		audio_frames += (pcm.len() / frame_bytes) as u64;
	}
	audio_frames
}

/// Simulate one hour of Game Boy and NES (NTSC, PAL, Dendy) frames using each core's
/// `frame_duration()` and `audio_sample_rate()`, grounded against the real emulator
/// cores' emitted sample counts.
#[test]
fn one_hour_av_clock_drift_stays_within_budget() {
	const PROBE_FRAMES: u64 = 100;

	// Game Boy (`boytacean`): 70,224 CPU cycles/frame, one stereo sample every 95 cycles.
	let mut gb = game_boy::GameBoyCore::new(vec![0; 32 * 1024]).unwrap();
	let gb_probe = measure_audio_frames(&mut gb, PROBE_FRAMES);
	let expected_gb_probe = PROBE_FRAMES * 70_224 / 95;
	assert!(
		gb_probe.abs_diff(expected_gb_probe) <= 1,
		"boytacean emitted {gb_probe} stereo frames over {PROBE_FRAMES} frames, expected {expected_gb_probe}"
	);

	// Simulate 1 hour (215,019 frames) with boytacean's exact 95-cycle divider.
	let gb_hour_frames = 215_019u64;
	let mut gb_timer = 0u64;
	let mut gb_stereo = 0u64;
	for _ in 0..gb_hour_frames {
		gb_timer += 70_224;
		let emitted = gb_timer / 95;
		gb_timer %= 95;
		gb_stereo += emitted;
	}
	let gb_video_s = gb_hour_frames as f64 * gb.frame_duration().as_secs_f64();
	let gb_audio_s = gb_stereo as f64 / f64::from(gb.audio_sample_rate());
	let gb_drift_ms = (gb_audio_s - gb_video_s).abs() * 1e3;
	assert!(
		gb_drift_ms < 40.0,
		"Game Boy 1-hour A/V drift {gb_drift_ms:.3} ms exceeds 40 ms budget"
	);

	// NES (`tetanes-core`): 20-bit fixed-point `BandLimited` synthesizer (`FRAC_BITS = 20`).
	// Each entry: (label, iNES2 region byte, doubled CPU cycles/frame to stay integer,
	// `BandLimited` `samples_per_cycle`, 1-hour frame count).
	const FRAC_BITS: u32 = 20;
	const NES_CASES: [(&str, u8, u64, u64, u64); 3] = [
		// NTSC (rendering on): 89,341.5 PPU dots = 29,780.5 CPU cycles/frame; spc = 28,121.
		("NES NTSC", 0, 59_561, 28_121, 216_356),
		// PAL: 106,392 PPU dots = 33,247.5 CPU cycles/frame; spc = 30,272.
		("NES PAL", 1, 66_495, 30_272, 180_025),
		// Dendy: 106,392 PPU dots = 35,464 CPU cycles/frame; spc = 28,380.
		("NES Dendy", 3, 70_928, 28_380, 180_025),
	];

	for (label, region_byte, cycles_x2, spc, hour_frames) in NES_CASES {
		let mut nes = nes::NesCore::new(nes_rom(region_byte), None).unwrap();

		// Ground the model against the real `tetanes-core` emulator.
		let probe = measure_audio_frames(&mut nes, PROBE_FRAMES);
		let expected_probe = (PROBE_FRAMES * cycles_x2 * spc) >> (FRAC_BITS + 1);
		assert!(
			probe.abs_diff(expected_probe) <= 2,
			"{label} emitted {probe} mono frames over {PROBE_FRAMES} frames, expected {expected_probe}"
		);

		// Simulate 1 hour using `BandLimited`'s exact fixed-point accumulator.
		// Even/odd frames alternate `cycles_x2 / 2` and `(cycles_x2 + 1) / 2` cycles.
		let mut offset = 0u64;
		let mut audio_frames = 0u64;
		for frame in 0..hour_frames {
			let cycles = (cycles_x2 + (frame & 1)) / 2;
			let end = offset + cycles * spc;
			let count = end >> FRAC_BITS;
			offset = end - (count << FRAC_BITS);
			audio_frames += count;
		}
		let video_s = hour_frames as f64 * nes.frame_duration().as_secs_f64();
		let audio_s = audio_frames as f64 / f64::from(nes.audio_sample_rate());
		let drift_ms = (audio_s - video_s).abs() * 1e3;
		assert!(
			drift_ms < 5.0,
			"{label} 1-hour A/V drift {drift_ms:.3} ms exceeds 5 ms budget"
		);
	}
}

/// Verify `AudioEncoder` (`Clock::Samples`) accepts both cores' declared rates and
/// layouts (`44,151 Hz` stereo Game Boy and `48,000 Hz` mono NES), publishes Opus
/// packets whose timestamps stay aligned with video frames, and resumes cleanly in
/// sync without a burst of stale samples after a muted period using `clear_audio()`.
#[tokio::test]
async fn audio_encoder_tracks_emulator_clocks_and_resumes_cleanly_after_mute() {
	let cases: [(&str, Box<dyn Core>); 2] = [
		(
			"Game Boy",
			Box::new(game_boy::GameBoyCore::new(vec![0; 32 * 1024]).unwrap()),
		),
		("NES NTSC", Box::new(nes::NesCore::new(nes_rom(0), None).unwrap())),
	];

	for (label, mut core) in cases {
		// Warm up 2 frames so the NES short power-on frame is past.
		for _ in 0..2 {
			core.tick().unwrap();
			core.clear_audio();
		}

		let mut broadcast = moq_net::broadcast::Producer::new(Default::default());
		let consumer = broadcast.consume();
		let catalog = moq_mux::catalog::Producer::new(&mut broadcast, moq_mux::catalog::Config::default()).unwrap();
		let mut encoder = crate::audio::AudioEncoder::new(
			broadcast.clone(),
			catalog,
			core.audio_sample_rate(),
			core.audio_layout(),
		)
		.unwrap();
		let track = consumer.track("audio").unwrap().subscribe(None).await.unwrap();
		let mut reader =
			moq_mux::container::Consumer::new(track, moq_mux::container::legacy::Wire(moq_mux::container::Kind::Audio));

		let period = core.frame_duration();
		let channels = core.audio_layout().channels() as usize;
		let expected_frame_samples =
			(period.as_secs_f64() * f64::from(core.audio_sample_rate())).round() as usize * channels;
		let mut first_us = None;
		let mut last_us = None;
		let mut frame_idx = 0u32;

		// Phase 1: 60 frames unmuted.
		for _ in 0..60 {
			core.tick().unwrap();
			let pcm = core.drain_audio();
			let elapsed = period * frame_idx;
			encoder.push_pcm(pcm, elapsed).unwrap();
			frame_idx += 1;
			while let std::task::Poll::Ready(Ok(Some(read))) = reader.poll_read(&kio::Waiter::noop()) {
				if let moq_mux::container::Read::Frame { frame, .. } = read {
					let ts = frame.timestamp.as_micros().unwrap();
					first_us.get_or_insert(ts);
					last_us = Some(ts);
				}
			}
		}
		encoder.discontinuity().unwrap();
		while let Some(read) = std::future::poll_fn(|cx| {
			let waiter = kio::Waiter::new(cx.waker().clone());
			reader.poll_read(&waiter)
		})
		.await
		.unwrap()
		{
			match read {
				moq_mux::container::Read::Frame { frame, .. } => {
					let ts = frame.timestamp.as_micros().unwrap();
					first_us.get_or_insert(ts);
					last_us = Some(ts);
				}
				moq_mux::container::Read::End { .. } => break,
				_ => {}
			}
		}
		let first_us = first_us.expect("at least one encoded audio packet");
		let last_us = last_us.unwrap();
		let expected_end_us = (period * (frame_idx - 1)).as_micros();
		assert_eq!(first_us, 0, "{label}: audio timeline should anchor at 0");
		assert!(
			last_us.abs_diff(expected_end_us) < 40_000,
			"{label}: phase 1 audio PTS {last_us} us diverged from video {expected_end_us} us"
		);

		// Phase 2: 120 frames muted using the 0-allocation `clear_audio()` path.
		for _ in 0..120 {
			core.tick().unwrap();
			core.clear_audio();
			frame_idx += 1;
		}

		// Phase 3: unmute (`reanchor`) and verify no burst of stale samples + clean PTS sync.
		encoder.reanchor();
		let unmute_start_us = (period * frame_idx).as_micros();
		let mut resumed_first_us = None;
		let mut resumed_last_us = None;
		for resumed_frame in 0..30 {
			core.tick().unwrap();
			let pcm = core.drain_audio();
			let sample_count = pcm.len() / std::mem::size_of::<f32>();
			if resumed_frame == 0 {
				assert!(
					sample_count.abs_diff(expected_frame_samples) <= channels * 4,
					"{label}: first frame after unmute emitted {sample_count} samples, expected ~{expected_frame_samples} (stale burst?)"
				);
			}
			let elapsed = period * frame_idx;
			encoder.push_pcm(pcm, elapsed).unwrap();
			frame_idx += 1;
			while let std::task::Poll::Ready(Ok(Some(read))) = reader.poll_read(&kio::Waiter::noop()) {
				if let moq_mux::container::Read::Frame { frame, .. } = read {
					let ts = frame.timestamp.as_micros().unwrap();
					resumed_first_us.get_or_insert(ts);
					resumed_last_us = Some(ts);
				}
			}
		}
		encoder.discontinuity().unwrap();
		while let Some(read) = std::future::poll_fn(|cx| {
			let waiter = kio::Waiter::new(cx.waker().clone());
			reader.poll_read(&waiter)
		})
		.await
		.unwrap()
		{
			match read {
				moq_mux::container::Read::Frame { frame, .. } => {
					let ts = frame.timestamp.as_micros().unwrap();
					resumed_first_us.get_or_insert(ts);
					resumed_last_us = Some(ts);
				}
				moq_mux::container::Read::End { .. } => break,
				_ => {}
			}
		}
		let resumed_first_us = resumed_first_us.expect("audio packet after unmute");
		let resumed_last_us = resumed_last_us.unwrap();
		let expected_resumed_end_us = (period * (frame_idx - 1)).as_micros();
		assert!(
			resumed_first_us.abs_diff(unmute_start_us) < 5_000,
			"{label}: resumed audio PTS {resumed_first_us} us did not re-anchor to {unmute_start_us} us"
		);
		assert!(
			resumed_last_us.abs_diff(expected_resumed_end_us) < 40_000,
			"{label}: resumed final audio PTS {resumed_last_us} us diverged from video {expected_resumed_end_us} us"
		);
	}
}

/// Mechanical equivalence proof: incremental `Status::sync_players` matches a full
/// `Status::new` rebuild byte-for-byte in serialized JSON across randomized sequences of
/// joins, button presses/releases, controller switches, invalid controllers, leaves,
/// reset votes, passes, and parks.
#[test]
fn incremental_status_matches_full_rebuild_across_randomized_frames() {
	let (mut emu, _) = emulator(4);
	let stats = crate::stats::Stats::new().report();
	let mut incremental = Status::new(&emu, stats, Some("test".into()));
	let mut now = Instant::now();
	let mut rng = 0x5eed_cafe_1234_5678u64;
	let mut next_u64 = || {
		rng ^= rng << 13;
		rng ^= rng >> 7;
		rng ^= rng << 17;
		rng
	};
	let ids = ["v0", "v1", "v2", "v3", "v4", "v5", "v6", "v7"];

	for step in 0..400u64 {
		now = now.saturating_add(Duration::from_millis((next_u64() % 500) + 1));
		if step % 67 == 66 {
			emu.park();
			incremental.update_buttons(&emu);
			incremental.reset = None;
		} else {
			let mut queue = Queue::new();
			queue.resume();
			let count = (next_u64() % 5) + 1;
			for _ in 0..count {
				let id = ids[(next_u64() as usize) % ids.len()];
				let cmd = match next_u64() % 10 {
					0 => Command::Left,
					1 => Command::Reset,
					_ => Command::Buttons(Buttons {
						// Include controller 4 (invalid) to exercise eviction.
						controller: (next_u64() % 5) as u8,
						mask: (next_u64() % 256) as u8,
						timestamps: boy_core::stages(if next_u64() % 2 == 0 {
							vec![("rendered".into(), (step * 16) as f64)]
						} else {
							vec![]
						}),
						echo: (next_u64() % 3 != 0).then(|| boy_core::Echo {
							seq: step as u32,
							sent_ms: step * 16,
						}),
					}),
				};
				queue.record(id.into(), cmd);
			}
			let _ = emu
				.apply(
					queue.take(),
					now,
					Duration::from_millis(step * 16 + 50),
					Duration::from_millis(2),
					&mut incremental,
				)
				.unwrap();
		}

		let mut expected = Status::new(&emu, crate::stats::Stats::new().report(), Some("test".into()));
		expected.stats = crate::stats::StatsReport {
			video_secs: incremental.stats.video_secs,
			audio_secs: incremental.stats.audio_secs,
			emulation_secs: incremental.stats.emulation_secs,
			wall_secs: incremental.stats.wall_secs,
		};
		expected.reset = incremental.reset;
		assert_eq!(
			serde_json::to_value(&incremental).unwrap(),
			serde_json::to_value(&expected).unwrap(),
			"diverged at step {step}"
		);
	}
}
