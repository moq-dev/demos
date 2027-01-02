use std::hint::black_box;
use std::time::Duration;

use boy_core::{Batch, Buttons, Command, Crowd, Queue};
use moq_boy::audio::AudioEncoder;
use moq_boy::emulator::game_boy::GameBoyCore;
use moq_boy::emulator::nes::NesCore;
use moq_boy::emulator::{Core, Emulator};
use moq_boy::stats::Stats;
use moq_boy::status::{Status, StatusPublisher};
use moq_boy::video::encoder_config;
use swole::bench;

/// Real Game Boy Color ROM: scrolling crisp white/red/green/blue pixel-art tiles.
fn gb_scrolling_rom() -> Vec<u8> {
	let mut code: Vec<u8> = Vec::new();
	code.push(0xf3); // di
	code.extend_from_slice(&[0xf0, 0x44, 0xfe, 0x90, 0x20, 0xfa]); // wait LY == 144
	code.extend_from_slice(&[0xaf, 0xe0, 0x40, 0xe0, 0x4f]); // LCDC = 0, VRAM bank 0
	code.extend_from_slice(&[0x21, 0x00, 0x80]); // ld hl, $8000
	code.extend_from_slice(&[0x06, 0x10, 0xaf, 0x22, 0x05, 0x20, 0xfc]); // tile 0
	code.extend_from_slice(&[0x06, 0x08, 0x3e, 0xaa, 0x22, 0xaf, 0x22, 0x05, 0x20, 0xf8]); // tile 1
	code.extend_from_slice(&[0x06, 0x04]);
	let t2 = code.len();
	code.extend_from_slice(&[0xaf, 0x22, 0x3e, 0xaa, 0x22, 0xaf, 0x22, 0x3e, 0x55, 0x22, 0x05]);
	let rel_t2 = (t2 as isize - (code.len() as isize + 2)) as u8;
	code.extend_from_slice(&[0x20, rel_t2]);
	code.extend_from_slice(&[0x06, 0x08]);
	let t3 = code.len();
	code.extend_from_slice(&[0x3e, 0x99, 0x22, 0x3e, 0xc3, 0x22, 0x05]);
	let rel_t3 = (t3 as isize - (code.len() as isize + 2)) as u8;
	code.extend_from_slice(&[0x20, rel_t3]);
	code.extend_from_slice(&[0x21, 0x00, 0x98]);
	let tm = code.len();
	code.extend_from_slice(&[0x7d, 0x84, 0xe6, 0x03, 0x22, 0x7c, 0xfe, 0x9c]);
	let rel_tm = (tm as isize - (code.len() as isize + 2)) as u8;
	code.extend_from_slice(&[0x20, rel_tm]);
	code.extend_from_slice(&[
		0x3e, 0x80, 0xe0, 0x68, 0x3e, 0x1f, 0xe0, 0x69, 0x3e, 0x00, 0xe0, 0x69, 0x3e, 0xff, 0xe0, 0x69, 0x3e, 0x7f,
		0xe0, 0x69, 0x3e, 0xe0, 0xe0, 0x69, 0x3e, 0x03, 0xe0, 0x69, 0x3e, 0x00, 0xe0, 0x69, 0x3e, 0x7c, 0xe0, 0x69,
	]);
	code.extend_from_slice(&[0x3e, 0x91, 0xe0, 0x40]); // LCDC = on
	let frame = code.len();
	code.extend_from_slice(&[
		0xf0, 0x44, 0xfe, 0x90, 0x20, 0xfa, // wait LY == 144
		0xf0, 0x43, 0x3c, 0xe0, 0x43, // SCX += 1
		0xf0, 0x42, 0x3c, 0xe0, 0x42, // SCY += 1
		0xf0, 0x44, 0xfe, 0x90, 0x28, 0xfa, // wait LY != 144
	]);
	let rel_frame = (frame as isize - (code.len() as isize + 2)) as u8;
	code.extend_from_slice(&[0x18, rel_frame]);

	let mut rom = vec![0u8; 32 * 1024];
	rom[0x100..0x104].copy_from_slice(&[0x00, 0xc3, 0x50, 0x01]);
	rom[0x134..0x13c].copy_from_slice(b"MOQBENCH");
	rom[0x143] = 0x80;
	rom[0x14a] = 0x01;
	rom[0x14d] = rom[0x134..0x14d]
		.iter()
		.fold(0u8, |sum, &b| sum.wrapping_sub(b).wrapping_sub(1));
	rom[0x150..0x150 + code.len()].copy_from_slice(&code);
	let checksum = rom.iter().fold(0u16, |sum, &b| sum.wrapping_add(u16::from(b)));
	rom[0x14e] = (checksum >> 8) as u8;
	rom[0x14f] = checksum as u8;
	rom
}

/// Real NES mapper-0 ROM: pulse tone + patterned scrolling background tiles.
fn nes_scrolling_rom() -> Vec<u8> {
	let mut prg = vec![0xea; 16 * 1024];
	let mut p = Vec::new();
	// $8000: SEI; disable PPU
	p.extend_from_slice(&[0x78, 0xa9, 0x00, 0x8d, 0x00, 0x20, 0x8d, 0x01, 0x20]);
	// Enable APU pulse 1 tone.
	p.extend_from_slice(&[
		0xa9, 0x01, 0x8d, 0x15, 0x40, 0xa9, 0xbf, 0x8d, 0x00, 0x40, 0xa9, 0xfd, 0x8d, 0x02, 0x40, 0xa9, 0x00, 0x8d,
		0x03, 0x40,
	]);
	// Write BG palette 0: dark blue, white, red, yellow.
	p.extend_from_slice(&[
		0xad, 0x02, 0x20, 0xa9, 0x3f, 0x8d, 0x06, 0x20, 0xa9, 0x00, 0x8d, 0x06, 0x20, 0xa9, 0x02, 0x8d, 0x07, 0x20,
		0xa9, 0x30, 0x8d, 0x07, 0x20, 0xa9, 0x16, 0x8d, 0x07, 0x20, 0xa9, 0x28, 0x8d, 0x07, 0x20,
	]);
	// Fill nametable $2000 with alternating tiles 0..3.
	p.extend_from_slice(&[
		0xa9, 0x20, 0x8d, 0x06, 0x20, 0xa9, 0x00, 0x8d, 0x06, 0x20, 0xa2, 0x04, 0xa0, 0x00, 0x98, 0x29, 0x03, 0x8d,
		0x07, 0x20, 0xc8, 0xd0, 0xf7, 0xca, 0xd0, 0xf4, 0xa9, 0x1e, 0x8d, 0x01, 0x20, 0xa2, 0x00,
	]);
	let loop_addr = 0x8000u16 + p.len() as u16;
	p.extend_from_slice(&[
		0xad,
		0x02,
		0x20,
		0x10,
		0xfb,
		0xe8,
		0x8e,
		0x05,
		0x20,
		0xa9,
		0x00,
		0x8d,
		0x05,
		0x20,
		0x4c,
		(loop_addr & 0xff) as u8,
		(loop_addr >> 8) as u8,
	]);
	prg[..p.len()].copy_from_slice(&p);
	prg[0x3ffc..0x3ffe].copy_from_slice(&[0x00, 0x80]);

	let mut rom = vec![0u8; 16];
	rom[..6].copy_from_slice(b"NES\x1a\x01\x01");
	rom[7] = 0x08; // iNES 2.0 NTSC
	rom.extend(prg);
	// CHR-ROM: 4 distinct 8x8 tiles (solid, stripes, checkerboard, diagonal).
	let mut chr = vec![0u8; 8 * 1024];
	for row in 0..8 {
		chr[16 + row] = 0xaa;
	}
	for row in 0..8 {
		chr[32 + 8 + row] = if row % 2 == 0 { 0xaa } else { 0x55 };
	}
	for row in 0..8 {
		let bits = if row == 0 || row == 7 { 0xff } else { 0x81 | (1 << row) };
		chr[48 + row] = bits;
		chr[48 + 8 + row] = bits;
	}
	rom.extend(chr);
	rom
}

fn setup_gb() -> GameBoyCore {
	let mut core = GameBoyCore::new(gb_scrolling_rom()).unwrap();
	for _ in 0..10 {
		core.tick().unwrap();
		core.clear_audio();
	}
	core
}

fn setup_nes() -> NesCore {
	let mut core = NesCore::new(nes_scrolling_rom(), None).unwrap();
	for _ in 0..10 {
		core.tick().unwrap();
		core.clear_audio();
	}
	core
}

fn advance_gb(core: &mut GameBoyCore) {
	core.tick().unwrap();
	core.clear_audio();
}

fn advance_nes(core: &mut NesCore) {
	core.tick().unwrap();
	core.clear_audio();
}

#[bench(setup = setup_gb, before = advance_gb)]
fn gb_frame_to_i420(core: &mut GameBoyCore) -> moq_video::Surface {
	moq_video::Surface::I420(core.frame_i420().unwrap())
}

#[bench(setup = setup_nes, before = advance_nes)]
fn nes_frame_to_i420(core: &mut NesCore) -> moq_video::Surface {
	moq_video::Surface::I420(core.frame_i420().unwrap())
}

struct EncodeState {
	encoder: moq_video::encode::Encoder,
	frames: Vec<moq_video::Frame>,
	idx: usize,
}

fn setup_encode_gb() -> EncodeState {
	let mut core = setup_gb();
	let size = moq_video::Size::new(core.width(), core.height());
	let config = encoder_config(size, 60);
	let encoder = moq_video::encode::Encoder::new(&config).unwrap();
	let mut frames = Vec::with_capacity(60);
	for i in 0..60u64 {
		core.tick().unwrap();
		let surface = moq_video::Surface::I420(core.frame_i420().unwrap());
		let ts = moq_net::Timestamp::from_micros(i * 16_743).unwrap();
		frames.push(moq_video::Frame::new(ts, surface));
	}
	EncodeState {
		encoder,
		frames,
		idx: 0,
	}
}

fn setup_encode_nes() -> EncodeState {
	let mut core = setup_nes();
	let size = moq_video::Size::new(core.width(), core.height());
	let config = encoder_config(size, 60);
	let encoder = moq_video::encode::Encoder::new(&config).unwrap();
	let mut frames = Vec::with_capacity(60);
	for i in 0..60u64 {
		core.tick().unwrap();
		let surface = moq_video::Surface::I420(core.frame_i420().unwrap());
		let ts = moq_net::Timestamp::from_micros(i * 16_639).unwrap();
		frames.push(moq_video::Frame::new(ts, surface));
	}
	EncodeState {
		encoder,
		frames,
		idx: 0,
	}
}

#[bench(setup = setup_encode_gb)]
fn gb_encode_openh264(state: &mut EncodeState) -> usize {
	let frame = &state.frames[state.idx % state.frames.len()];
	state.idx = state.idx.wrapping_add(1);
	state.encoder.encode(frame).unwrap();
	let mut bytes = 0usize;
	while let Some(unit) = state.encoder.receive().unwrap() {
		bytes += unit.payload.len();
	}
	bytes
}

#[bench(setup = setup_encode_nes)]
fn nes_encode_openh264(state: &mut EncodeState) -> usize {
	let frame = &state.frames[state.idx % state.frames.len()];
	state.idx = state.idx.wrapping_add(1);
	state.encoder.encode(frame).unwrap();
	let mut bytes = 0usize;
	while let Some(unit) = state.encoder.receive().unwrap() {
		bytes += unit.payload.len();
	}
	bytes
}

struct AudioState<C: Core> {
	core: C,
	encoder: AudioEncoder,
	_broadcast: moq_net::broadcast::Producer,
	frame: u64,
}

fn setup_gb_audio() -> AudioState<GameBoyCore> {
	let core = setup_gb();
	let mut broadcast = moq_net::broadcast::Producer::new(Default::default());
	let catalog = moq_mux::catalog::Producer::new(&mut broadcast, moq_mux::catalog::Config::default()).unwrap();
	let encoder = AudioEncoder::new(
		broadcast.clone(),
		catalog,
		core.audio_sample_rate(),
		core.audio_layout(),
	)
	.unwrap();
	AudioState {
		core,
		encoder,
		_broadcast: broadcast,
		frame: 0,
	}
}

fn setup_nes_audio() -> AudioState<NesCore> {
	let core = setup_nes();
	let mut broadcast = moq_net::broadcast::Producer::new(Default::default());
	let catalog = moq_mux::catalog::Producer::new(&mut broadcast, moq_mux::catalog::Config::default()).unwrap();
	let encoder = AudioEncoder::new(
		broadcast.clone(),
		catalog,
		core.audio_sample_rate(),
		core.audio_layout(),
	)
	.unwrap();
	AudioState {
		core,
		encoder,
		_broadcast: broadcast,
		frame: 0,
	}
}

#[bench(setup = setup_gb_audio)]
fn gb_audio_active(state: &mut AudioState<GameBoyCore>) {
	state.core.tick().unwrap();
	let pcm = state.core.drain_audio();
	let elapsed = state.core.frame_duration() * state.frame as u32;
	state.frame += 1;
	state.encoder.push_pcm(pcm, elapsed).unwrap();
}

#[bench(setup = setup_gb)]
fn gb_audio_muted(core: &mut GameBoyCore) {
	core.tick().unwrap();
	core.clear_audio();
}

#[bench(setup = setup_nes_audio)]
fn nes_audio_active(state: &mut AudioState<NesCore>) {
	state.core.tick().unwrap();
	let pcm = state.core.drain_audio();
	let elapsed = state.core.frame_duration() * state.frame as u32;
	state.frame += 1;
	state.encoder.push_pcm(pcm, elapsed).unwrap();
}

#[bench(setup = setup_nes)]
fn nes_audio_muted(core: &mut NesCore) {
	core.tick().unwrap();
	core.clear_audio();
}

struct StatusBench {
	emu: Emulator,
	status: Status,
	publisher: StatusPublisher,
	_broadcast: moq_net::broadcast::Producer,
	tick: u64,
}

fn setup_status_32_viewers() -> StatusBench {
	let core = setup_nes();
	let mut emu = Emulator::with_core(Box::new(core));
	let mut status = Status::new(&emu, Stats::new().report(), Some("Dallas, TX".into()));
	let mut queue = Queue::new();
	queue.resume();
	for i in 0..32u32 {
		queue.record(
			format!("viewer-{i:02}"),
			Command::Buttons(Buttons {
				controller: (i % 2) as u8,
				mask: (1 << (i % 8)) as u8,
				timestamps: boy_core::stages(vec![("rendered".into(), 100.0 + f64::from(i))]),
				echo: Some(boy_core::Echo {
					seq: i,
					sent_ms: 1000 + u64::from(i),
				}),
			}),
		);
	}
	emu.apply(
		queue.take(),
		kio::clock::now(),
		Duration::from_millis(200),
		Duration::from_millis(2),
		&mut status,
	)
	.unwrap();

	let mut broadcast = moq_net::broadcast::Producer::new(Default::default());
	let mut publisher = StatusPublisher::new(&mut broadcast, moq_net::Identity::random()).unwrap();
	publisher.publish(&status);
	StatusBench {
		emu,
		status,
		publisher,
		_broadcast: broadcast,
		tick: 0,
	}
}

#[bench(setup = setup_status_32_viewers)]
fn status_publish_idle_60_frames(state: &mut StatusBench) {
	for _ in 0..60 {
		state.publisher.poll_refresh();
	}
}

#[bench(setup = setup_status_32_viewers)]
fn status_update_single_viewer_of_32(state: &mut StatusBench) {
	state.tick = state.tick.wrapping_add(1);
	let mut queue = Queue::new();
	queue.resume();
	queue.record(
		"viewer-00".into(),
		Command::Buttons(Buttons {
			controller: 0,
			mask: (1 << (state.tick % 8)) as u8,
			timestamps: boy_core::stages(vec![("rendered".into(), 100.0 + state.tick as f64)]),
			echo: Some(boy_core::Echo {
				seq: state.tick as u32,
				sent_ms: 1000 + state.tick,
			}),
		}),
	);
	state
		.emu
		.apply(
			queue.take(),
			kio::clock::now(),
			Duration::from_millis(200 + state.tick),
			Duration::from_millis(2),
			&mut state.status,
		)
		.unwrap();
}

#[bench(setup = setup_status_32_viewers)]
fn status_publish_dirty_32_viewers(state: &mut StatusBench) {
	state.tick = state.tick.wrapping_add(1);
	let mut queue = Queue::new();
	queue.resume();
	queue.record(
		"viewer-00".into(),
		Command::Buttons(Buttons {
			controller: 0,
			mask: (1 << (state.tick % 8)) as u8,
			timestamps: boy_core::stages(vec![("rendered".into(), 100.0 + state.tick as f64)]),
			echo: Some(boy_core::Echo {
				seq: state.tick as u32,
				sent_ms: 1000 + state.tick,
			}),
		}),
	);
	state
		.emu
		.apply(
			queue.take(),
			kio::clock::now(),
			Duration::from_millis(200 + state.tick),
			Duration::from_millis(2),
			&mut state.status,
		)
		.unwrap();
	state.publisher.publish(&state.status);
}

struct CrowdBench {
	crowd: Crowd,
	batch: Option<Batch>,
	tick: u64,
}

fn setup_crowd_32() -> CrowdBench {
	let mut crowd = Crowd::new(std::num::NonZeroU8::new(2).unwrap());
	let mut queue = Queue::new();
	queue.resume();
	for i in 0..32u32 {
		queue.record(
			format!("viewer-{i:02}"),
			Command::Buttons(Buttons {
				controller: (i % 2) as u8,
				mask: 1,
				timestamps: boy_core::stages(vec![]),
				echo: None,
			}),
		);
	}
	crowd.frame(queue.take(), 1_000, 1_000, 100);
	CrowdBench {
		crowd,
		batch: None,
		tick: 1,
	}
}

fn prepare_crowd_batch(state: &mut CrowdBench) {
	state.tick += 1;
	let mut queue = Queue::new();
	queue.resume();
	queue.record(
		"viewer-00".into(),
		Command::Buttons(Buttons {
			controller: 0,
			mask: (state.tick & 0xff) as u8,
			timestamps: boy_core::stages(vec![]),
			echo: None,
		}),
	);
	state.batch = Some(queue.take());
}

#[bench(setup = setup_crowd_32)]
fn crowd_apply_existing_of_32(state: &mut CrowdBench) {
	state.tick += 1;
	let mut queue = Queue::new();
	queue.resume();
	queue.record(
		"viewer-00".into(),
		Command::Buttons(Buttons {
			controller: 0,
			mask: (state.tick & 0xff) as u8,
			timestamps: boy_core::stages(vec![]),
			echo: None,
		}),
	);
	black_box(state.crowd.frame(queue.take(), state.tick * 16_000_000, 1_000, 100));
}

#[bench(setup = setup_crowd_32, before = prepare_crowd_batch)]
fn crowd_frame_existing_only(state: &mut CrowdBench) {
	let batch = state.batch.take().unwrap();
	black_box(state.crowd.frame(batch, state.tick * 16_000_000, 1_000, 100));
}

fn main() {
	swole::main();
}
