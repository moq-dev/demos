//! The emulated console, and who is holding which of its buttons.
//!
//! A [`Core`] is one console: `boytacean` for Game Boy ROMs, `tetanes-core` for NES ones.
//! [`Emulator`] adds the crowd: each viewer plays one controller, and a button is pressed on a
//! controller as long as at least one of its viewers holds it (union semantics - "anarchy mode").

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::Path;
use std::time::Duration;

use anyhow::{Context, Result};
use kio::clock::Instant;

use crate::input::{Batch, ViewerId};
use crate::status::{LatencyEntry, Status};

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
	/// First vote per path in this window. A publisher may announce several paths.
	votes: BTreeMap<ViewerId, (moq_net::Identity, Instant)>,
	last_reset: Option<Instant>,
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
			last_reset: None,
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

	/// Release all inputs and votes on pause, preserving the game and its cooldown.
	pub fn park(&mut self) {
		self.viewers.clear();
		self.votes.clear();
		self.sync_buttons();
	}

	/// Settle once against the whole frame's membership. In particular a reset
	/// must not win just because its path sorts before another player's join.
	pub fn apply(
		&mut self,
		changes: Batch,
		now: Instant,
		elapsed: Duration,
		encode: Duration,
		status: &mut Status,
	) -> Result<bool> {
		let changed = !changes.is_empty();
		self.votes
			.retain(|_, (_, at)| now.saturating_duration_since(*at) < VOTE_WINDOW);
		let cooling = self
			.last_reset
			.is_some_and(|at| now.saturating_duration_since(at) < VOTE_WINDOW);
		let mut requests = Vec::new();
		for (id, change) in changes {
			if change.left {
				self.viewer_left(&id);
				status.latency.remove(&id);
			}
			if let Some(input) = change.buttons {
				if input.controller >= self.core.controllers() {
					self.viewer_left(&id);
					status.latency.remove(&id);
					continue;
				}
				self.set_buttons(&id, input.controller, input.buttons.into_iter().collect());
				status
					.latency
					.insert(id.clone(), LatencyEntry::breakdown(encode, elapsed, input.timestamps));
			}
			if !cooling && let Some(identity) = change.reset {
				requests.push((id, identity));
			}
		}
		for (id, identity) in requests {
			// A reset-only path cannot join an existing multiplayer match by voting.
			if self.core.controllers() == 1 || self.viewers.is_empty() || self.viewers.contains_key(&id) {
				self.votes.entry(id).or_insert((identity, now));
			}
		}
		let tally = self.reset_votes();
		let passed = tally.is_some_and(|t| t.votes >= t.needed);
		if passed {
			self.reset()?;
			self.last_reset = Some(now);
		} else if changed {
			self.sync_buttons();
		}
		status.reset = if passed { None } else { tally };
		if changed || passed {
			status.update_buttons(self);
		}
		Ok(passed)
	}

	fn reset_votes(&self) -> Option<ResetVotes> {
		if self.votes.is_empty() {
			return None;
		}
		let identities: HashSet<_> = self.votes.values().map(|(identity, _)| identity).collect();
		Some(ResetVotes {
			votes: identities.len(),
			needed: if self.core.controllers() == 1 {
				1
			} else {
				self.viewers.len() / 2 + 1
			},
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

	/// Update membership first. Sync the controller unions once per frame.
	fn set_buttons(&mut self, viewer: &str, controller: u8, buttons: BTreeSet<Button>) {
		self.viewers.insert(viewer.to_string(), Viewer { controller, buttons });
	}

	fn viewer_left(&mut self, viewer: &str) {
		self.viewers.remove(viewer);
		self.votes.remove(viewer);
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
