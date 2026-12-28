//! The emulated console, and who is holding which of its buttons.
//!
//! A [`Core`] is one console: `boytacean` for Game Boy ROMs, `tetanes-core` for NES ones.
//! [`Emulator`] adds the crowd: each viewer plays one controller, and a button is pressed on a
//! controller as long as at least one of its viewers holds it (union semantics - "anarchy mode").

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::time::Duration;

use anyhow::{Context, Result};
use kio::clock::Instant;

use crate::input::ViewerId;

mod game_boy;
mod nes;

/// How long a vote to reset counts for.
const VOTE_WINDOW: Duration = Duration::from_secs(30);

/// The eight buttons a Game Boy and an NES controller share.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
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
	fn set_buttons(&mut self, controller: u8, held: &BTreeSet<Button>);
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

/// What one viewer is doing.
struct Viewer {
	controller: u8,
	buttons: BTreeSet<Button>,
}

/// Progress of a vote to reset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub struct ResetVotes {
	pub votes: usize,
	/// Votes that make a majority of the current players.
	pub needed: usize,
}

/// A [`Core`] and the viewers playing it.
pub struct Emulator {
	core: Box<dyn Core>,
	/// Every viewer that has sent input, including those holding nothing right now.
	viewers: BTreeMap<ViewerId, Viewer>,
	/// When each viewer last voted to reset.
	votes: BTreeMap<ViewerId, Instant>,
}

impl Emulator {
	/// Load a ROM, with `controllers` plugged in or the console's default.
	pub fn new(rom_path: &Path, controllers: Option<u8>) -> Result<Self> {
		Ok(Self::with_core(load(rom_path, controllers)?))
	}

	fn with_core(core: Box<dyn Core>) -> Self {
		Self {
			core,
			viewers: BTreeMap::new(),
			votes: BTreeMap::new(),
		}
	}

	pub fn core(&self) -> &dyn Core {
		&*self.core
	}

	/// Restart the game. Every button is released, but the viewers keep their controllers.
	pub fn reset(&mut self) -> Result<()> {
		self.votes.clear();
		for viewer in self.viewers.values_mut() {
			viewer.buttons.clear();
		}
		self.core.reset()?;
		self.sync_buttons();
		Ok(())
	}

	/// A viewer asked for a reset. Returns whether the game was reset.
	///
	/// With several controllers a stranger could wreck a match, so it takes a majority of the
	/// players. A single shared controller has no match to wreck: anyone resets it.
	pub fn vote_reset(&mut self, viewer: ViewerId, now: Instant) -> Result<bool> {
		if self.core.controllers() == 1 {
			self.reset()?;
			return Ok(true);
		}
		self.votes.insert(viewer, now);
		self.settle_votes(now)
	}

	/// Drop expired votes and reset if the rest are a majority, as when a player who had not voted
	/// leaves. Returns whether the game was reset.
	pub fn settle_votes(&mut self, now: Instant) -> Result<bool> {
		self.votes
			.retain(|_, at| now.saturating_duration_since(*at) < VOTE_WINDOW);
		let passed = self.reset_votes().is_some_and(|tally| tally.votes >= tally.needed);
		if passed {
			self.reset()?;
		}
		Ok(passed)
	}

	/// The vote in progress, if any.
	pub fn reset_votes(&self) -> Option<ResetVotes> {
		if self.votes.is_empty() {
			return None;
		}
		// A viewer whose first input is the vote counts as a player too.
		let players = self.viewers.keys().chain(self.votes.keys()).collect::<BTreeSet<_>>();
		Some(ResetVotes {
			votes: self.votes.len(),
			needed: players.len() / 2 + 1,
		})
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

	/// Get the union of all currently pressed buttons across every viewer and controller.
	pub fn pressed_buttons(&self) -> BTreeSet<Button> {
		self.viewers.values().flat_map(|v| &v.buttons).copied().collect()
	}

	/// Only viewers holding buttons, in stable order for JSON merge patches.
	pub fn viewer_buttons(&self) -> BTreeMap<ViewerId, Vec<Button>> {
		self.viewers
			.iter()
			.filter(|(_, viewer)| !viewer.buttons.is_empty())
			.map(|(id, viewer)| (id.clone(), viewer.buttons.iter().copied().collect()))
			.collect()
	}

	/// Every controller's viewers, idle ones included, and the buttons each holds.
	pub fn slots(&self) -> BTreeMap<u8, BTreeMap<ViewerId, Vec<Button>>> {
		let mut slots: BTreeMap<u8, BTreeMap<_, _>> = (0..self.core.controllers())
			.map(|controller| (controller, BTreeMap::new()))
			.collect();
		for (id, viewer) in &self.viewers {
			slots
				.entry(viewer.controller)
				.or_default()
				.insert(id.clone(), viewer.buttons.iter().copied().collect());
		}
		slots
	}

	/// Set the full button state for a viewer, replacing any previous state and controller.
	///
	/// A controller that isn't plugged in holds nothing, releasing what the viewer held before.
	pub fn set_buttons(&mut self, viewer: &str, controller: u8, buttons: BTreeSet<Button>) {
		if controller >= self.core.controllers() {
			tracing::warn!(%viewer, controller, "no such controller");
			self.viewers.remove(viewer);
		} else {
			self.viewers.insert(viewer.to_string(), Viewer { controller, buttons });
		}
		self.sync_buttons();
	}

	/// A viewer disconnected - remove their button state and vote.
	pub fn viewer_left(&mut self, viewer: &str) {
		self.viewers.remove(viewer);
		self.votes.remove(viewer);
		self.sync_buttons();
	}

	/// Recompute the union of each controller's viewers and sync with the core.
	fn sync_buttons(&mut self) {
		for controller in 0..self.core.controllers() {
			let held = self
				.viewers
				.values()
				.filter(|viewer| viewer.controller == controller)
				.flat_map(|viewer| &viewer.buttons)
				.copied()
				.collect();
			self.core.set_buttons(controller, &held);
		}
	}
}

#[cfg(test)]
mod test;
