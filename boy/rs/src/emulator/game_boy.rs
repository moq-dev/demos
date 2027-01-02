//! The Game Boy (Color) core, wrapping `boytacean`.

use std::time::Duration;

use anyhow::Result;
use boytacean::gb::{AudioProvider, GameBoy, GameBoyMode};
use boytacean::pad::PadKey;
use bytes::Bytes;

use super::{Button, Core, Held, VIDEO_COLOR};

const WIDTH: u32 = 160;
const HEIGHT: u32 = 144;

/// 59.7275 Hz: a 4,194,304 Hz CPU at 70,224 cycles per frame (`16,742,706.3 ns`).
const FRAME_DURATION: Duration = Duration::from_nanos(16_742_706);

/// Boytacean's true APU output rate, rounded to the nearest integer Hz.
///
/// Boytacean's APU emits one stereo sample every `floor(4,194,304 / 44,100) = 95`
/// CPU cycles (`4,194,304 / 95 = 44,150.568 Hz`), not nominal `44,100 Hz`
/// (`+1,147 ppm`). `moq_audio::encode::Input` takes an integer `u32`, leaving
/// `-9.8 ppm` (`-35 ms/hour`) of residual drift.
const AUDIO_SAMPLE_RATE: u32 = 44_151;

/// Gain from raw APU levels to normalized `f32` PCM (`[-1.0, 1.0]`).
///
/// The APU emits the sum of four 4-bit channels (at most 60), not full-scale audio.
/// Boytacean's web player treats 100 as full scale.
const AUDIO_SCALE: f32 = 1.0 / 100.0;

impl Button {
	fn to_pad_key(self) -> PadKey {
		match self {
			Button::Up => PadKey::Up,
			Button::Down => PadKey::Down,
			Button::Left => PadKey::Left,
			Button::Right => PadKey::Right,
			Button::A => PadKey::A,
			Button::B => PadKey::B,
			Button::Start => PadKey::Start,
			Button::Select => PadKey::Select,
		}
	}
}

/// A Game Boy Color with its single built-in controller.
pub struct GameBoyCore {
	gb: GameBoy,
	rom: Vec<u8>,
}

impl GameBoyCore {
	pub fn new(rom: Vec<u8>) -> Result<Self> {
		let mut core = Self {
			gb: GameBoy::new(Some(GameBoyMode::Cgb)),
			rom,
		};
		core.load()?;
		Ok(core)
	}

	fn load(&mut self) -> Result<()> {
		self.gb
			.load(false)
			.map_err(|e| anyhow::anyhow!("failed to initialize emulator: {e}"))?;
		self.gb
			.load_rom(&self.rom, None)
			.map_err(|e| anyhow::anyhow!("failed to load ROM: {e}"))?;
		self.gb.load_boot_state();
		// A=0x11 signals CGB (Color Game Boy) mode to the ROM.
		// The boot ROM normally sets this, but we skip boot.
		self.gb.cpu().a = 0x11;
		Ok(())
	}
}

impl Core for GameBoyCore {
	fn width(&self) -> u32 {
		WIDTH
	}

	fn height(&self) -> u32 {
		HEIGHT
	}

	fn frame_duration(&self) -> Duration {
		FRAME_DURATION
	}

	fn audio_sample_rate(&self) -> u32 {
		AUDIO_SAMPLE_RATE
	}

	fn audio_layout(&self) -> moq_audio::Layout {
		moq_audio::Layout::Stereo
	}

	fn controllers(&self) -> u8 {
		1
	}

	fn reset(&mut self) -> Result<()> {
		self.gb.reset();
		self.load()
	}

	fn tick(&mut self) -> Result<()> {
		self.gb.next_frame();
		Ok(())
	}

	fn frame_i420(&mut self) -> Result<moq_video::I420> {
		let rgb = self.gb.frame_buffer();
		Ok(moq_video::I420::from_rgb(
			rgb,
			WIDTH * 3,
			moq_video::Size::new(WIDTH, HEIGHT),
			VIDEO_COLOR,
		)?)
	}

	fn drain_audio(&mut self) -> Bytes {
		let buf = self.gb.audio_buffer();
		let mut out = Vec::with_capacity(buf.len() * std::mem::size_of::<f32>());
		let (head, tail) = buf.as_slices();
		for &s in head.iter().chain(tail.iter()) {
			let sample = (f32::from(s) * AUDIO_SCALE).clamp(-1.0, 1.0);
			out.extend_from_slice(&sample.to_le_bytes());
		}
		self.gb.clear_audio_buffer();
		Bytes::from(out)
	}

	fn clear_audio(&mut self) {
		self.gb.clear_audio_buffer();
	}

	fn set_buttons(&mut self, _controller: u8, held: Held) {
		for button in Button::ALL {
			if held.contains(button) {
				self.gb.key_press(button.to_pad_key());
			} else {
				self.gb.key_lift(button.to_pad_key());
			}
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn describes_the_hardware() {
		// An empty ROM, as in GameBoy::load_rom_empty.
		let mut core = GameBoyCore::new(vec![0; 32 * 1024]).unwrap();
		assert_eq!((core.width(), core.height(), core.controllers()), (160, 144, 1));
		assert_eq!(core.frame_duration(), Duration::from_nanos(16_742_706));
		assert_eq!(core.audio_sample_rate(), 44_151);
		assert_eq!(core.audio_layout(), moq_audio::Layout::Stereo);
		core.tick().unwrap();
		let i420 = core.frame_i420().unwrap();
		assert_eq!(i420.data().len(), 160 * 144 * 3 / 2);
		assert_eq!(i420.color(), Some(VIDEO_COLOR));
	}

	#[test]
	fn audio_is_scaled_to_normalized_f32_pcm() {
		let mut core = GameBoyCore::new(vec![0; 32 * 1024]).unwrap();

		// Play a full-volume tone on channel 1: sound on, 50% duty, volume 15, trigger.
		for (register, value) in [
			(0xff26, 0x80),
			(0xff11, 0x80),
			(0xff12, 0xf0),
			(0xff13, 0),
			(0xff14, 0x87),
		] {
			core.gb.write_memory(register, value);
		}
		core.clear_audio();
		core.tick().unwrap();
		let bytes = core.drain_audio();
		let samples: Vec<f32> = bytes
			.as_chunks::<4>()
			.0
			.iter()
			.map(|&b| f32::from_le_bytes(b))
			.collect();
		let peak = samples.iter().map(|sample| sample.abs()).fold(0.0f32, f32::max);
		// One of four channels swings by 15 of the web player's 100 full scale.
		assert!((0.10..=0.20).contains(&peak), "peak {peak}");

		// All four channels at full volume fit, and anything louder clamps to [-1.0, 1.0].
		core.gb.apu().audio_buffer_mut().extend([60, -60, 101, -101]);
		let bytes = core.drain_audio();
		let samples: Vec<f32> = bytes
			.as_chunks::<4>()
			.0
			.iter()
			.map(|&b| f32::from_le_bytes(b))
			.collect();
		for (&actual, expected) in samples.iter().zip([0.6f32, -0.6, 1.0, -1.0]) {
			assert!((actual - expected).abs() < 1e-6, "{actual} != {expected}");
		}
		assert!(core.drain_audio().is_empty());
	}
}
