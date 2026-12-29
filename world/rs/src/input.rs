//! Viewer discovery and control state.
//!
//! Each viewer publishes a broadcast directly beneath the viewer prefix, whose `control` track
//! holds its latest [`Control`]. Readers coalesce into [`Inputs`], which the render loop drains
//! once per frame.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard};

use kio::clock::{self, Instant};
use moq_demos_common::{Departure, Viewer as Publisher, ViewerFollower, ViewerHandler};
use serde::Deserialize;

/// Viewers read at once. Each costs a task and a subscription, so the rest wait for a slot.
pub const MAX_VIEWERS: usize = 16;

/// The longest viewer id accepted, in bytes, since `frame-timing` repeats it per frame. The browser
/// viewer's are 6.
const MAX_VIEWER_ID: usize = 64;

/// The largest `control` snapshot accepted, in bytes: eight key codes, two offsets, and a sequence
/// take about 150.
const MAX_CONTROL: usize = 1024;

/// A set of the control keys, by their index in [`Keys::CODES`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Keys(u8);

impl Keys {
	/// The `KeyboardEvent.code` values that steer the camera, a positive and negative one per axis.
	const CODES: [&str; 8] = [
		"KeyD",
		"KeyA",
		"KeyW",
		"KeyS",
		"ArrowRight",
		"ArrowLeft",
		"ArrowUp",
		"ArrowDown",
	];

	/// The keys held in either set.
	pub fn union(self, other: Self) -> Self {
		Self(self.0 | other.0)
	}

	/// The strafe, forward, yaw, and pitch axes, each -1, 0, or 1.
	pub fn axes(self) -> [f32; 4] {
		let held = |bit: usize| f32::from(self.0 >> bit & 1);
		std::array::from_fn(|axis| held(axis * 2) - held(axis * 2 + 1))
	}
}

impl<S: AsRef<str>> FromIterator<S> for Keys {
	/// Collect key codes, ignoring any that is not a control.
	fn from_iter<I: IntoIterator<Item = S>>(codes: I) -> Self {
		codes.into_iter().fold(Self::default(), |keys, code| {
			match Self::CODES.iter().position(|known| *known == code.as_ref()) {
				Some(bit) => Self(keys.0 | 1 << bit),
				None => keys,
			}
		})
	}
}

/// One `control` snapshot as a viewer publishes it.
#[derive(Deserialize)]
struct RawControl {
	sequence: u32,
	keys: Vec<String>,
	pointer: [i32; 2],
}

/// A viewer's whole control state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(from = "RawControl")]
pub struct Control {
	/// Counts the viewer's snapshots.
	pub sequence: u32,
	/// The keys held down.
	pub keys: Keys,
	/// Cumulative drag, so coalescing snapshots preserves the distance.
	pub pointer: [i32; 2],
}

impl From<RawControl> for Control {
	fn from(raw: RawControl) -> Self {
		Self {
			sequence: raw.sequence,
			keys: raw.keys.iter().collect(),
			pointer: raw.pointer,
		}
	}
}

/// What one viewer contributes to a frame.
#[derive(Clone, Debug, PartialEq)]
pub struct Input {
	pub viewer: String,
	pub sequence: u32,
	/// When the snapshot arrived.
	pub received: Instant,
	pub keys: Keys,
	/// How far the viewer dragged since the last frame.
	pub drag: [i32; 2],
}

struct Viewer {
	control: Control,
	received: Instant,
	/// The pointer already turned into drag.
	pointer: [i32; 2],
}

/// Every viewer's latest control, shared by the readers and the render loop.
#[derive(Clone, Default)]
pub struct Inputs(Arc<Mutex<BTreeMap<String, Viewer>>>);

impl Inputs {
	fn lock(&self) -> MutexGuard<'_, BTreeMap<String, Viewer>> {
		self.0.lock().expect("no holder panics")
	}

	/// Record a viewer's newest control. Its first one only sets where its drags start.
	pub fn update(&self, viewer: &str, control: Control) {
		let received = clock::now();
		self.lock()
			.entry(viewer.to_string())
			.and_modify(|state| {
				state.control = control;
				state.received = received;
			})
			.or_insert(Viewer {
				control,
				received,
				pointer: control.pointer,
			});
	}

	/// Forget a viewer, releasing its keys.
	pub fn leave(&self, viewer: &str) {
		self.lock().remove(viewer);
	}

	/// Take what each viewer contributes to the next frame.
	pub fn take(&self) -> Vec<Input> {
		self.lock()
			.iter_mut()
			.map(|(viewer, state)| {
				let control = state.control;
				let from = std::mem::replace(&mut state.pointer, control.pointer);
				Input {
					viewer: viewer.clone(),
					sequence: control.sequence,
					received: state.received,
					keys: control.keys,
					drag: std::array::from_fn(|i| control.pointer[i].saturating_sub(from[i])),
				}
			})
			.collect()
	}
}

/// The viewer `path` names, still escaped as announced: a direct child of the prefix. Anything
/// deeper belongs to a nested world.
fn viewer_id(path: &moq_net::Path) -> Option<&str> {
	(path.parts().count() == 1 && path.len() <= MAX_VIEWER_ID).then(|| path.as_str())
}

/// Read the controls of the viewers announced in `viewers`, at most [`MAX_VIEWERS`] at a time.
pub async fn follow_viewers(viewers: &moq_net::origin::Consumer, inputs: &Inputs) -> anyhow::Result<()> {
	ViewerFollower {
		max_viewers: Some(MAX_VIEWERS),
	}
	.run(viewers, inputs.clone())
	.await
}

impl ViewerHandler for Inputs {
	fn accepts(&self, path: &moq_net::Path) -> bool {
		viewer_id(path).is_some()
	}

	async fn left(&self, viewer: Publisher, _: Departure) {
		self.leave(&viewer.id);
	}

	async fn read(&self, viewer: &Publisher, broadcast: moq_net::broadcast::Consumer) -> anyhow::Result<()> {
		read_controls(&viewer.id, broadcast, self).await
	}
}

/// Record the newest control of one viewer broadcast until its track ends or fails. A snapshot that
/// is malformed or too large is skipped, hurting only its viewer.
async fn read_controls(viewer: &str, broadcast: moq_net::broadcast::Consumer, inputs: &Inputs) -> anyhow::Result<()> {
	let mut config = moq_json::snapshot::consumer::Config::default();
	config.max_size = Some(MAX_CONTROL);
	// Typed afterwards, since a value the consumer cannot type ends it.
	let mut controls = moq_json::snapshot::Consumer::<serde_json::Value>::new(broadcast.track("control")?, config);
	while let Some(control) = controls.latest().await? {
		match serde_json::from_value(control.value) {
			Ok(control) => inputs.update(viewer, control),
			Err(err) => tracing::debug!(%viewer, %err, "invalid control"),
		}
	}
	Ok(())
}

#[cfg(test)]
mod test;
