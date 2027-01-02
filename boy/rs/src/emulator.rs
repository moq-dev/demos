//! The emulated console, and who is holding which of its buttons.
//!
//! A [`Core`] is one console: `boytacean` for Game Boy ROMs, `tetanes-core` for NES ones.
//! [`Emulator`] adds the crowd: each viewer plays one controller, and a button is pressed on a
//! controller as long as at least one of its viewers holds it (union semantics - "anarchy mode").

use std::num::NonZeroU8;
use std::path::Path;
use std::time::Duration;

use anyhow::{Context, Result};
use boy_core::{Batch, Crowd};
use bytes::Bytes;
use kio::clock::Instant;

use crate::status::Status;

pub mod game_boy;
pub mod nes;

/// The eight buttons a Game Boy and an NES controller share.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
#[repr(u8)]
#[serde(rename_all = "lowercase")]
pub enum Button {
	Up,
	Down,
	Left,
	Right,
	A,
	B,
	Start,
	Select,
}

impl Button {
	const ALL: [Button; 8] = [
		Button::Up,
		Button::Down,
		Button::Left,
		Button::Right,
		Button::A,
		Button::B,
		Button::Start,
		Button::Select,
	];
}

/// The wire and both consoles use the same eight bits in Button::ALL order.
#[derive(Clone, Copy)]
pub struct Held(pub u8);

impl FromIterator<Button> for Held {
	fn from_iter<I: IntoIterator<Item = Button>>(buttons: I) -> Self {
		Self(buttons.into_iter().fold(0, |mask, b| boy_core::press(mask, b as u8)))
	}
}

impl Held {
	fn contains(self, button: Button) -> bool {
		boy_core::held(self.0, button as u8)
	}

	pub fn buttons(self) -> Vec<Button> {
		let mut out = Vec::new();
		self.write_buttons(&mut out);
		out
	}

	pub fn write_buttons(self, out: &mut Vec<Button>) {
		out.clear();
		for button in Button::ALL {
			if self.contains(button) {
				out.push(button);
			}
		}
	}
}

/// Color space used for all emulator video frames (sRGB pixel art -> BT.709 limited).
pub const VIDEO_COLOR: moq_video::Color = moq_video::Color::BT709;

/// One console with a ROM loaded. The encoders and the frame loop take their shape from it.
pub trait Core: Send {
	/// Width of the framebuffer in pixels.
	fn width(&self) -> u32;
	/// Height of the framebuffer in pixels.
	fn height(&self) -> u32;
	/// How long one [`tick`](Self::tick) lasts on the real hardware.
	fn frame_duration(&self) -> Duration;
	/// Sample rate of [`drain_audio`](Self::drain_audio).
	fn audio_sample_rate(&self) -> u32;
	/// Channel layout of [`drain_audio`](Self::drain_audio).
	fn audio_layout(&self) -> moq_audio::Layout;
	/// How many controllers are plugged in, at least one.
	fn controllers(&self) -> u8;

	/// Restart the game from scratch, with every button released.
	fn reset(&mut self) -> Result<()>;
	/// Advance by one frame.
	fn tick(&mut self) -> Result<()>;
	/// Convert the current frame directly to planar I420 in [`VIDEO_COLOR`].
	fn frame_i420(&mut self) -> Result<moq_video::I420>;
	/// Drain the audio produced since the last call as owned little-endian interleaved
	/// `f32` PCM bytes in `[-1.0, 1.0]` matching [`audio_layout`](Self::audio_layout).
	fn drain_audio(&mut self) -> Bytes;
	/// Discard pending audio samples without allocating or converting.
	fn clear_audio(&mut self);
	/// Hold exactly these buttons on a controller, counted from 0.
	fn set_buttons(&mut self, controller: u8, held: Held);
}

/// Load a ROM into the console its extension names: `.nes` for the NES, anything else a Game Boy.
fn load(path: &Path, controllers: Option<u8>) -> Result<Box<dyn Core>> {
	let rom = std::fs::read(path).with_context(|| format!("failed to read ROM: {}", path.display()))?;
	if path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("nes")) {
		return Ok(Box::new(nes::NesCore::new(rom, controllers)?));
	}
	anyhow::ensure!(
		controllers.is_none_or(|controllers| controllers == 1),
		"invalid --controllers: a Game Boy has 1"
	);
	Ok(Box::new(game_boy::GameBoyCore::new(rom)?))
}

/// Progress of a vote to reset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub struct ResetVotes {
	pub votes: u64,
	/// Votes needed to reset the current game.
	pub needed: u64,
}

/// A [`Core`] and the viewers playing it.
pub struct Emulator {
	core: Box<dyn Core>,
	crowd: Crowd,
}

impl Emulator {
	/// Load a ROM, with `controllers` plugged in or the console's default.
	pub fn new(rom_path: &Path, controllers: Option<u8>) -> Result<Self> {
		Ok(Self::with_core(load(rom_path, controllers)?))
	}

	pub fn with_core(core: Box<dyn Core>) -> Self {
		let controllers = NonZeroU8::new(core.controllers()).expect("console must have at least one controller");
		Self {
			crowd: Crowd::new(controllers),
			core,
		}
	}

	pub fn core(&self) -> &dyn Core {
		&*self.core
	}

	pub fn crowd(&self) -> &Crowd {
		&self.crowd
	}

	/// Restart the game. Every button is released, but the viewers keep their controllers.
	pub fn reset(&mut self) -> Result<()> {
		self.crowd.reset();
		self.core.reset()?;
		self.sync_buttons();
		Ok(())
	}

	pub fn park(&mut self) {
		self.crowd.park();
		self.sync_buttons();
	}

	/// Apply one frame's coalesced viewer commands. Returns `(reset_passed, status_changed)`.
	pub fn apply(
		&mut self,
		changes: Batch,
		now: Instant,
		elapsed: Duration,
		encode: Duration,
		status: &mut Status,
	) -> Result<(bool, bool)> {
		let changed = !changes.is_empty();
		let changed_ids = if changed { changes.keys() } else { Vec::new() };
		let tally = self
			.crowd
			.frame(changes, crate::stats::nanos(now), elapsed.as_nanos(), encode.as_nanos());
		let passed = tally.passed();
		if passed {
			self.core.reset()?;
		}
		if changed || passed {
			self.sync_buttons();
			if passed {
				status.update_buttons(self);
			} else {
				status.sync_players(self, &changed_ids);
			}
		}
		let reset = (!passed && tally.votes != 0).then_some(ResetVotes {
			votes: tally.votes,
			needed: tally.needed,
		});
		let reset_changed = status.reset != reset;
		status.reset = reset;
		Ok((passed, changed || passed || reset_changed))
	}

	/// Advance the emulator by one frame.
	pub fn tick(&mut self) -> Result<()> {
		self.core.tick()
	}

	/// Convert the current framebuffer directly to planar I420.
	pub fn frame_i420(&mut self) -> Result<moq_video::I420> {
		self.core.frame_i420()
	}

	/// Drain accumulated audio as owned little-endian interleaved `f32` PCM bytes.
	pub fn drain_audio(&mut self) -> Bytes {
		self.core.drain_audio()
	}

	/// Discard accumulated audio without allocating or converting.
	pub fn clear_audio(&mut self) {
		self.core.clear_audio();
	}

	fn sync_buttons(&mut self) {
		for controller in 0..self.core.controllers() {
			self.core
				.set_buttons(controller, Held(self.crowd.union(Some(controller))));
		}
	}
}

#[cfg(test)]
mod test;
