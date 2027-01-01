//! The emulated console, and who is holding which of its buttons.
//!
//! A [`Core`] is one console: `boytacean` for Game Boy ROMs, `tetanes-core` for NES ones.
//! [`Emulator`] adds the crowd: each viewer plays one controller, and a button is pressed on a
//! controller as long as at least one of its viewers holds it (union semantics - "anarchy mode").

use std::path::Path;
use std::time::Duration;

use anyhow::{Context, Result};
use boy_core::{Batch, Crowd};
use kio::clock::Instant;

use crate::status::Status;

mod game_boy;
mod nes;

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
		Button::ALL.into_iter().filter(|&b| self.contains(b)).collect()
	}
}

/// One console with a ROM loaded. The encoders and the frame loop take their shape from it.
pub trait Core: Send {
	/// Width of the framebuffer in pixels.
	fn width(&self) -> u32;
	/// Height of the framebuffer in pixels.
	fn height(&self) -> u32;
	/// How long one [`tick`](Self::tick) lasts on the real hardware.
	fn frame_duration(&self) -> Duration;
	/// Sample rate of [`audio_samples`](Self::audio_samples).
	fn audio_sample_rate(&self) -> u32;
	/// How many controllers are plugged in, at least one.
	fn controllers(&self) -> u8;

	/// Restart the game from scratch, with every button released.
	fn reset(&mut self) -> Result<()>;
	/// Advance by one frame.
	fn tick(&mut self) -> Result<()>;
	/// The current frame as RGBA pixels.
	fn framebuffer(&mut self) -> Vec<u8>;
	/// Drain the audio produced since the last call, as interleaved stereo.
	fn audio_samples(&mut self) -> Vec<i16>;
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

	fn with_core(core: Box<dyn Core>) -> Self {
		Self {
			crowd: Crowd::new(core.controllers()),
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

	pub fn apply(
		&mut self,
		changes: Batch,
		now: Instant,
		elapsed: Duration,
		encode: Duration,
		status: &mut Status,
	) -> Result<bool> {
		let changed = !changes.is_empty();
		let tally = self
			.crowd
			.frame(changes, crate::stats::nanos(now), elapsed.as_nanos(), encode.as_nanos());
		let passed = tally.passed();
		if passed {
			self.core.reset()?;
		}
		if changed || passed {
			self.sync_buttons();
			status.update_buttons(self);
		}
		status.reset = (!passed && tally.votes != 0).then_some(ResetVotes {
			votes: tally.votes,
			needed: tally.needed,
		});
		Ok(passed)
	}

	/// Advance the emulator by one frame.
	pub fn tick(&mut self) -> Result<()> {
		self.core.tick()
	}

	/// Get the framebuffer as RGBA pixels.
	pub fn framebuffer(&mut self) -> Vec<u8> {
		self.core.framebuffer()
	}

	/// Drain accumulated audio, as interleaved stereo 16-bit PCM.
	pub fn audio_samples(&mut self) -> Vec<i16> {
		self.core.audio_samples()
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
