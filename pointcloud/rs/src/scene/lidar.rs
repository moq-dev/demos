//! Spinning LiDARs, cast against the scene so their rings bend over and are shadowed by it.

use std::f32::consts::TAU;

use super::actor::Posed;
use super::shape::{self, Solid};
use crate::grid::BOUNDS;
use crate::wire::{Aabb, Point, Vec3};

const BEAMS: usize = 16;
/// Directions per revolution. A power of two, so that any prefix of [`shape::radical_inverse`]
/// spaces them evenly.
const AZIMUTHS: u32 = 256;
/// The lowest and highest beams, in degrees above the horizon.
const ELEVATION: [f32; 2] = [-24.0, 9.0];
/// The farthest return, in metres.
const RANGE: f32 = 24.0;
/// Revolutions per second of the bright sweep. Slow enough to follow by eye.
const SWEEP: f64 = 0.5;

/// Cast every ray of every LiDAR among `posed` that can end in one of `tiles`, and hand each return
/// to `push` with its rank.
pub fn scan(solids: &[Solid], posed: &[Posed], tiles: &[Aabb], seconds: f64, mut push: impl FnMut(Point, f32)) {
	let head = (seconds * SWEEP).fract() as f32;
	let elevations: [_; BEAMS] = std::array::from_fn(|beam| {
		let slope = beam as f32 / (BEAMS - 1) as f32;
		(ELEVATION[0] + (ELEVATION[1] - ELEVATION[0]) * slope)
			.to_radians()
			.sin_cos()
	});
	let mut targets = Vec::new();
	for (carrier, height) in posed
		.iter()
		.enumerate()
		.filter_map(|(index, part)| part.lidar.map(|height| (index, height)))
	{
		let origin = posed[carrier].pose.transform([0.0, height, 0.0]);
		for step in 0..AZIMUTHS {
			let turn = step as f32 / AZIMUTHS as f32;
			let (sin, cos) = (turn * TAU).sin_cos();
			let level = [cos, 0.0, sin];
			if !tiles.iter().any(|tile| crosses(tile, origin, level)) {
				continue;
			}

			// Every beam of a step shares its heading, so find what stands that way only once.
			targets.clear();
			let fixed = solids.iter().map(|solid| Target {
				aabb: solid.aabb,
				origin,
				level,
			});
			// The carrier's own body does not block its sensor.
			let others = posed.iter().enumerate().filter(|(index, _)| *index != carrier);
			let moving = others.flat_map(|(_, part)| {
				let (origin, level) = (part.pose.untransform(origin), part.pose.unturn(level));
				part.model.solids.iter().map(move |solid| Target {
					aabb: solid.aabb,
					origin,
					level,
				})
			});
			targets.extend(
				fixed
					.chain(moving)
					.filter(|target| crosses(&target.aabb, target.origin, target.level)),
			);

			let rank = shape::radical_inverse(step) as f32;
			// The time since the head pointed this way, as a share of a revolution.
			let age = (head - turn).rem_euclid(1.0);
			for elevation in elevations {
				let (up, along) = elevation;
				let direction = [cos * along, up, sin * along];
				if !tiles.iter().any(|tile| shape::touches(tile, origin, direction, RANGE)) {
					continue;
				}
				let range = targets
					.iter()
					.filter_map(|target| target.range(elevation))
					.min_by(f32::total_cmp);
				if let Some(range) = range.filter(|range| *range <= RANGE) {
					let mut position: Vec3 = std::array::from_fn(|axis| origin[axis] + direction[axis] * range);
					// Rounding can put a return from the ground just beneath it, outside every tile.
					position[1] = position[1].max(BOUNDS.min[1]);
					push(shade(position, range / RANGE, age), rank);
				}
			}
		}
	}
}

/// A box in some part's frame, with one step's rays turned into that frame. Parts only turn around
/// Y, so an elevation means the same in all of them.
struct Target {
	aabb: Aabb,
	origin: Vec3,
	level: Vec3,
}

impl Target {
	/// How far the ray at the elevation with this sine and cosine travels to reach the box.
	fn range(&self, (up, along): (f32, f32)) -> Option<f32> {
		let direction = [self.level[0] * along, up, self.level[2] * along];
		shape::enter(&self.aabb, self.origin, direction)
	}
}

/// Whether a level ray passes over, under, or through `aabb` within [`RANGE`].
fn crosses(aabb: &Aabb, origin: Vec3, level: Vec3) -> bool {
	let mut tall = *aabb;
	(tall.min[1], tall.max[1]) = (f32::NEG_INFINITY, f32::INFINITY);
	shape::touches(&tall, origin, level, RANGE)
}

/// Color a return by its distance, from red through green to blue, and light it up as the sweep
/// passes.
fn shade(position: Vec3, distance: f32, age: f32) -> Point {
	const NEAR: [f32; 3] = [255.0, 92.0, 70.0];
	const MIDDLE: [f32; 3] = [90.0, 255.0, 150.0];
	const FAR: [f32; 3] = [70.0, 140.0, 255.0];
	let (from, to, along) = if distance < 0.4 {
		(NEAR, MIDDLE, distance / 0.4)
	} else {
		(MIDDLE, FAR, (distance - 0.4) / 0.6)
	};
	let glow = (-age * 5.0).exp();
	let light = 0.45 + 0.55 * glow;
	Point {
		position,
		rgb: std::array::from_fn(|channel| ((from[channel] + (to[channel] - from[channel]) * along) * light) as u8),
		intensity: (90.0 + 165.0 * glow) as u8,
	}
}
