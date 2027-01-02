//! The NES core, wrapping `tetanes-core`.

use std::time::Duration;

use anyhow::{Context, Result};
use bytes::Bytes;
use tetanes_core::common::NesRegion;
use tetanes_core::control_deck::{Config, ControlDeck, RamState};
use tetanes_core::input::{FourPlayer, JoypadBtn, Player};
use tetanes_core::video::VideoFilter;

use super::{Button, Core, Held, VIDEO_COLOR};

const WIDTH: u32 = 256;
const HEIGHT: u32 = 240;

/// Opus's own rate, so the encoder has nothing to resample.
const SAMPLE_RATE: u32 = 48_000;

/// Controllers plugged in unless `--controllers` says otherwise.
const DEFAULT_CONTROLLERS: u8 = 2;

const PLAYERS: [Player; 4] = [Player::One, Player::Two, Player::Three, Player::Four];

impl Button {
	fn to_joypad(self) -> JoypadBtn {
		match self {
			Button::Up => JoypadBtn::Up,
			Button::Down => JoypadBtn::Down,
			Button::Left => JoypadBtn::Left,
			Button::Right => JoypadBtn::Right,
			Button::A => JoypadBtn::A,
			Button::B => JoypadBtn::B,
			Button::Start => JoypadBtn::Start,
			Button::Select => JoypadBtn::Select,
		}
	}
}

/// An NES with one to four controllers. Three or more plug in through a Four Score adapter.
pub struct NesCore {
	deck: ControlDeck,
	rom: Vec<u8>,
	controllers: u8,
}

impl NesCore {
	pub fn new(rom: Vec<u8>, controllers: Option<u8>) -> Result<Self> {
		let controllers = controllers.unwrap_or(DEFAULT_CONTROLLERS);
		anyhow::ensure!(
			(1..=PLAYERS.len() as u8).contains(&controllers),
			"invalid --controllers {controllers}: an NES has 1 to 4"
		);

		let config = Config::default()
			// Crisp pixels: the encoder and browser do the scaling.
			.with_filter(VideoFilter::Pixellate)
			.with_ram_state(RamState::AllZeros)
			// Every viewer's hold counts, so opposite directions can be held at once.
			.with_concurrent_dpad(true)
			// Never touch the filesystem: a game starts fresh, as on the Game Boy.
			.with_sram_dir(None)
			// Games can misread the adapter as noise, so plug it in only when it's needed.
			.with_four_player(if controllers > 2 {
				FourPlayer::FourScore
			} else {
				FourPlayer::Disabled
			});
		let mut deck = ControlDeck::with_config(config);
		deck.set_sample_rate(SAMPLE_RATE as f32);

		let mut core = Self { deck, rom, controllers };
		core.reset()?;
		Ok(core)
	}
}

impl Core for NesCore {
	fn width(&self) -> u32 {
		WIDTH
	}

	fn height(&self) -> u32 {
		HEIGHT
	}

	/// The region comes from the ROM: a PAL game run at the NTSC rate would play 20% fast.
	///
	/// Paced to the exact duration of the 48 kHz audio `tetanes-core`'s 20-bit fixed-point
	/// `BandLimited` synthesizer emits per frame, rather than the nominal hardware period
	/// (`16,639,264 ns` NTSC / `19,997,209 ns` PAL). Because `BandLimited::set_rate` truncates
	/// `samples_per_cycle` downward (`28_121` NTSC, `30_272` PAL, `28_380` Dendy), pacing at the
	/// nominal period drifts audio behind video by `-24` to `-29 ppm` (`-86` to `-104 ms/hr`);
	/// matching the synthesizer's emitted sample period keeps A/V divergence under `1 ms/hr`
	/// with zero resampling (`48 kHz` straight to Opus) while shifting game speed by `< 29 ppm`.
	fn frame_duration(&self) -> Duration {
		match self.deck.region() {
			// 29,780.5 CPU cycles/frame (rendering on) * 28,121 / (2^20 * 48,000 Hz) = 16,638,784.4 ns.
			NesRegion::Ntsc | NesRegion::Auto => Duration::from_nanos(16_638_784),
			// PAL: 33,247.5 * 30,272 = Dendy: 35,464 * 28,380 = 1,006,468,320 -> 19,996,728.9 ns.
			NesRegion::Pal | NesRegion::Dendy => Duration::from_nanos(19_996_729),
		}
	}

	fn audio_sample_rate(&self) -> u32 {
		SAMPLE_RATE
	}

	fn audio_layout(&self) -> moq_audio::Layout {
		moq_audio::Layout::Mono
	}

	fn controllers(&self) -> u8 {
		self.controllers
	}

	/// Reinserts the cartridge, since a reset alone keeps its battery-backed RAM.
	fn reset(&mut self) -> Result<()> {
		self.deck
			.load_rom("rom", &mut self.rom.as_slice())
			.context("failed to load ROM")?;
		Ok(())
	}

	fn tick(&mut self) -> Result<()> {
		// At normal speed a call is exactly one frame.
		let _ = self.deck.clock_frame().context("the game crashed")?;
		Ok(())
	}

	fn frame_i420(&mut self) -> Result<moq_video::I420> {
		let rgba = self.deck.frame_buffer();
		Ok(moq_video::I420::from_rgba(
			rgba,
			WIDTH * 4,
			moq_video::Size::new(WIDTH, HEIGHT),
			VIDEO_COLOR,
		)?)
	}

	/// The APU is natively 48 kHz mono `f32`; write owned LE PCM bytes directly without
	/// an intermediate sample vector or mono-to-stereo duplication.
	fn drain_audio(&mut self) -> Bytes {
		let samples = self.deck.audio_samples();
		let mut out = Vec::with_capacity(std::mem::size_of_val(samples));
		for &s in samples {
			out.extend_from_slice(&s.to_le_bytes());
		}
		self.deck.clear_audio_samples();
		Bytes::from(out)
	}

	fn clear_audio(&mut self) {
		self.deck.clear_audio_samples();
	}

	fn set_buttons(&mut self, controller: u8, held: Held) {
		let Some(&player) = PLAYERS.get(usize::from(controller)) else {
			return;
		};
		let joypad = self.deck.joypad_mut(player);
		for button in Button::ALL {
			joypad.set_button(button.to_joypad(), held.contains(button));
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	/// A mapper-0 cartridge that plays a tone and shows a white screen while controller 2 holds A,
	/// black otherwise.
	fn rom(pal: bool) -> Vec<u8> {
		#[rustfmt::skip]
		const PROGRAM: [u8; 73] = [
			// $8000: pulse 1 on, at full volume and 440 Hz.
			0xa9, 0x01, 0x8d, 0x15, 0x40, // LDA #$01, STA $4015
			0xa9, 0xbf, 0x8d, 0x00, 0x40, // LDA #$BF, STA $4000
			0xa9, 0xfd, 0x8d, 0x02, 0x40, // LDA #$FD, STA $4002
			0xa9, 0x00, 0x8d, 0x03, 0x40, // LDA #$00, STA $4003
			// $8014: latch the controllers, then read controller 2's A.
			0xa9, 0x01, 0x8d, 0x16, 0x40, // LDA #$01, STA $4016
			0xa9, 0x00, 0x8d, 0x16, 0x40, // LDA #$00, STA $4016
			0xad, 0x17, 0x40, 0x29, 0x01, // LDA $4017, AND #$01
			0xaa,                         // TAX
			// $8024: write that button's color to the backdrop.
			0xad, 0x02, 0x20,             // LDA $2002
			0xa9, 0x3f, 0x8d, 0x06, 0x20, // LDA #$3F, STA $2006
			0xa9, 0x00, 0x8d, 0x06, 0x20, // LDA #$00, STA $2006
			0xbd, 0x47, 0x80,             // LDA $8047,X
			0x8d, 0x07, 0x20,             // STA $2007
			0xa9, 0x00, 0x8d, 0x06, 0x20, // LDA #$00, STA $2006
			0x8d, 0x06, 0x20,             // STA $2006
			// $803F: wait a while, so the address rarely points at the palette, then repeat.
			0xa0, 0x00,                   // LDY #$00
			0x88, 0xd0, 0xfd,             // DEY, BNE -3
			0x4c, 0x14, 0x80,             // JMP $8014
			// $8047: the colors, black and white.
			0x0f, 0x30,
		];

		let mut rom = vec![0; 16];
		rom[..6].copy_from_slice(b"NES\x1a\x01\x01");
		// A NES 2.0 header, whose byte 12 names the region.
		rom[7] = 0x08;
		rom[12] = u8::from(pal);
		let mut prg = vec![0xea; 16 * 1024];
		prg[..PROGRAM.len()].copy_from_slice(&PROGRAM);
		// The reset vector: $8000.
		prg[0x3ffc..0x3ffe].copy_from_slice(&[0x00, 0x80]);
		rom.extend(prg);
		rom.extend(vec![0; 8 * 1024]);
		rom
	}

	/// Whether most of the screen is white rather than black.
	fn white(core: &mut NesCore) -> bool {
		let i420 = core.frame_i420().unwrap();
		let mut luma: Vec<u8> = i420.y().to_vec();
		luma.sort_unstable();
		luma[luma.len() / 2] > 128
	}

	#[test]
	fn describes_the_hardware() {
		let mut core = NesCore::new(rom(false), None).unwrap();
		assert_eq!((core.width(), core.height(), core.controllers()), (256, 240, 2));
		assert_eq!(core.frame_duration(), Duration::from_nanos(16_638_784));
		assert_eq!(core.audio_sample_rate(), 48_000);
		assert_eq!(core.audio_layout(), moq_audio::Layout::Mono);
		core.tick().unwrap();
		let i420 = core.frame_i420().unwrap();
		assert_eq!(i420.data().len(), 256 * 240 * 3 / 2);
		assert_eq!(i420.color(), Some(VIDEO_COLOR));

		for controllers in 1..=4 {
			let core = NesCore::new(rom(false), Some(controllers)).unwrap();
			assert_eq!(core.controllers(), controllers);
		}
		for controllers in [0, 5] {
			assert!(NesCore::new(rom(false), Some(controllers)).is_err());
		}
		assert!(NesCore::new(b"not a ROM".to_vec(), None).is_err());
	}

	#[test]
	fn a_controller_reaches_only_its_own_port() {
		let mut core = NesCore::new(rom(false), Some(4)).unwrap();
		let mut run = |controller: u8, held: &[Button]| {
			core.set_buttons(controller, held.iter().copied().collect());
			for _ in 0..5 {
				core.tick().unwrap();
			}
			white(&mut core)
		};

		assert!(!run(0, &[]));
		assert!(!run(0, &[Button::A]));
		assert!(!run(2, &[Button::A]));
		assert!(!run(1, &[Button::B]));
		assert!(run(1, &[Button::A, Button::B]));
		assert!(!run(1, &[]));
	}

	/// Both directions stay held, whichever order they are applied in.
	#[test]
	fn opposite_directions_are_both_held() {
		let mut core = NesCore::new(rom(false), None).unwrap();
		core.set_buttons(0, [Button::Left, Button::Right].into_iter().collect());
		let joypad = core.deck.joypad(Player::One);
		assert!(joypad.button(JoypadBtn::Left.into()) && joypad.button(JoypadBtn::Right.into()));
	}

	#[test]
	fn audio_is_mono_f32_pcm_at_the_frame_rate() {
		for pal in [false, true] {
			let mut core = NesCore::new(rom(pal), None).unwrap();
			assert_eq!(
				core.frame_duration(),
				if pal {
					Duration::from_nanos(19_996_729)
				} else {
					Duration::from_nanos(16_638_784)
				}
			);

			// The first frame after power on is a short one.
			core.tick().unwrap();
			core.clear_audio();

			let mut samples = Vec::new();
			for _ in 0..50 {
				core.tick().unwrap();
				let bytes = core.drain_audio();
				samples.extend(bytes.as_chunks::<4>().0.iter().map(|&b| f32::from_le_bytes(b)));
			}

			let expected = core.frame_duration().as_secs_f64() * 50.0 * 48_000.0;
			let frames = samples.len() as f64;
			assert!((frames - expected).abs() < 5.0, "{frames} of {expected}");

			let peak = samples.iter().map(|sample| sample.abs()).fold(0.0f32, f32::max);
			assert!((0.03..=1.0).contains(&peak), "peak {peak}");
			assert!(core.drain_audio().is_empty());
		}
	}

	#[test]
	fn reset_restarts_the_game() {
		let mut core = NesCore::new(rom(false), None).unwrap();
		core.deck.set_sram(&[7]);
		core.tick().unwrap();
		core.reset().unwrap();
		assert!(core.deck.sram().iter().all(|&byte| byte == 0));
		core.tick().unwrap();
	}
}
