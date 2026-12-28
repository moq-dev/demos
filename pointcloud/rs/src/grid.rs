//! The spatial grid and the `manifest` that describes it.

use serde::Serialize;

use crate::wire::{Aabb, Vec3};

/// The whole scene.
pub const BOUNDS: Aabb = Aabb {
	min: [-24.0, 0.0, -24.0],
	max: [24.0, 12.0, 24.0],
};
/// Tiles along each of X and Z. A tile spans the scene's full height.
const SIDE: usize = 4;
/// Tiles in the scene.
pub const TILES: usize = SIDE * SIDE;

/// How densely a track samples its tile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lod {
	Coarse,
	Fine,
}

/// The most points each level of detail puts in one frame.
#[derive(Clone, Copy, Debug)]
pub struct Budget {
	pub coarse: u32,
	pub fine: u32,
}

impl Budget {
	pub fn points(&self, lod: Lod) -> usize {
		match lod {
			Lod::Coarse => self.coarse as usize,
			Lod::Fine => self.fine as usize,
		}
	}
}

/// The box of tile `index`, which counts along X first.
pub fn tile(index: usize) -> Aabb {
	let cell = [index % SIDE, 0, index / SIDE];
	let mut aabb = BOUNDS;
	for axis in [0, 2] {
		let size = (BOUNDS.max[axis] - BOUNDS.min[axis]) / SIDE as f32;
		aabb.min[axis] = BOUNDS.min[axis] + size * cell[axis] as f32;
		aabb.max[axis] = aabb.min[axis] + size;
	}
	aabb
}

/// The one tile holding `position`, or `None` outside the scene. A point on a shared edge belongs
/// to the tile it starts, and one on the scene's far edge to the last tile.
pub fn locate(position: Vec3) -> Option<usize> {
	let inside = (0..3).all(|axis| (BOUNDS.min[axis]..=BOUNDS.max[axis]).contains(&position[axis]));
	let cell = |axis: usize| {
		let unit = (position[axis] - BOUNDS.min[axis]) / (BOUNDS.max[axis] - BOUNDS.min[axis]);
		((unit * SIDE as f32) as usize).min(SIDE - 1)
	};
	inside.then(|| cell(2) * SIDE + cell(0))
}

/// The `manifest` track's value.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Manifest {
	version: u8,
	bounds: Aabb,
	target_hz: u16,
	tiles: Vec<Tile>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
struct Tile {
	id: String,
	#[serde(flatten)]
	aabb: Aabb,
	lods: Lods,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
struct Lods {
	coarse: Layer,
	fine: Layer,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
struct Layer {
	track: String,
	max_points: u32,
}

impl Manifest {
	pub fn new(target_hz: u16, budget: Budget) -> Self {
		let layer = |index, lod, max_points| Layer {
			track: track_name(index, lod),
			max_points,
		};
		let tiles = (0..TILES).map(|index| Tile {
			id: format!("{}:{}", index % SIDE, index / SIDE),
			aabb: tile(index),
			lods: Lods {
				coarse: layer(index, Lod::Coarse, budget.coarse),
				fine: layer(index, Lod::Fine, budget.fine),
			},
		});
		Self {
			version: crate::wire::VERSION,
			bounds: BOUNDS,
			target_hz,
			tiles: tiles.collect(),
		}
	}
}

/// The track carrying tile `index` at `lod`.
pub fn track_name(index: usize, lod: Lod) -> String {
	let lod = match lod {
		Lod::Coarse => "coarse",
		Lod::Fine => "fine",
	};
	format!("tile/{}/{}/{lod}", index % SIDE, index / SIDE)
}

#[cfg(test)]
mod test;
