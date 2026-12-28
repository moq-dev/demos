//! Everything that moves, posed as a function of time.

use std::f64::consts::TAU;
use std::sync::Arc;

use super::shape::{self, Face, Solid};
use crate::wire::{Point, Vec3};

/// Points per square metre of a model at the reference budget.
const DENSITY: f32 = 45.0;
/// How far ahead and behind a vehicle on a route looks to turn, in metres.
const TURN: f64 = 0.8;

/// A rigid shape around its own origin, facing +X.
pub struct Model {
	pub solids: Vec<Solid>,
	pub points: Vec<Point>,
}

impl Model {
	pub fn new(solids: Vec<Solid>, detail: f32) -> Arc<Self> {
		let faces: Vec<Face> = solids.iter().flat_map(Solid::faces).collect();
		let area: f32 = faces.iter().map(Face::area).sum();
		let count = (area * DENSITY * detail).max(64.0) as usize;
		let points = shape::sample(&faces)
			// Bounded, in case a solid is entirely buried.
			.take(count * 4)
			.filter(|point| !solids.iter().any(|solid| solid.buries(point.position)))
			.take(count)
			.collect();
		Arc::new(Self { solids, points })
	}
}

/// Where a model stands, and its heading around Y.
#[derive(Clone, Copy, Debug)]
pub struct Pose {
	pub position: Vec3,
	cos: f32,
	sin: f32,
}

impl Pose {
	fn new(position: Vec3, yaw: f64) -> Self {
		let (sin, cos) = yaw.sin_cos();
		Self {
			position,
			cos: cos as f32,
			sin: sin as f32,
		}
	}

	/// Turn a direction from the model's frame into the world's. Heading 0 is +X, a quarter turn +Z.
	fn turn(&self, [x, y, z]: Vec3) -> Vec3 {
		[x * self.cos - z * self.sin, y, x * self.sin + z * self.cos]
	}

	/// The inverse of [`Self::turn`].
	pub fn unturn(&self, [x, y, z]: Vec3) -> Vec3 {
		[x * self.cos + z * self.sin, y, z * self.cos - x * self.sin]
	}

	pub fn transform(&self, local: Vec3) -> Vec3 {
		let turned = self.turn(local);
		std::array::from_fn(|axis| turned[axis] + self.position[axis])
	}

	/// The inverse of [`Self::transform`].
	pub fn untransform(&self, world: Vec3) -> Vec3 {
		self.unturn(std::array::from_fn(|axis| world[axis] - self.position[axis]))
	}

	pub fn place(&self, point: &Point) -> Point {
		Point {
			position: self.transform(point.position),
			..*point
		}
	}
}

/// How an actor travels.
pub enum Motion {
	Fixed(Vec3),
	/// Drive around a closed rectangle of `[x, z]` corners.
	Route {
		corners: [[f64; 2]; 4],
		speed: f64,
		offset: f64,
	},
	/// Drive along X at `z`, from past one end of the scene to past the other, and again. A negative
	/// `speed` drives the other way.
	Lane {
		z: f64,
		speed: f64,
		offset: f64,
	},
	/// Weave through a box around `center`.
	Hover {
		center: [f64; 3],
		reach: [f64; 3],
		phase: f64,
	},
}

/// The length of a lane, long enough that vehicles come and go out of sight.
const LANE: f64 = 62.0;

impl Motion {
	fn pose(&self, seconds: f64) -> Pose {
		match self {
			Self::Fixed(position) => Pose::new(*position, 0.0),
			Self::Route { corners, speed, offset } => {
				let distance = offset + speed * seconds;
				let at = along(corners, distance);
				let (behind, ahead) = (along(corners, distance - TURN), along(corners, distance + TURN));
				let yaw = (ahead[1] - behind[1]).atan2(ahead[0] - behind[0]);
				Pose::new([at[0] as f32, 0.0, at[1] as f32], yaw)
			}
			Self::Lane { z, speed, offset } => {
				let x = (offset + speed * seconds).rem_euclid(LANE) - LANE / 2.0;
				let yaw = if *speed < 0.0 { TAU / 2.0 } else { 0.0 };
				Pose::new([x as f32, 0.0, *z as f32], yaw)
			}
			Self::Hover { center, reach, phase } => {
				let at = |seconds: f64| -> [f64; 3] {
					let turn = [0.31, 0.83, 0.23].map(|rate| (rate * seconds + phase).sin());
					std::array::from_fn(|axis| center[axis] + reach[axis] * turn[axis])
				};
				let (here, ahead) = (at(seconds), at(seconds + 0.1));
				let yaw = (ahead[2] - here[2]).atan2(ahead[0] - here[0]);
				Pose::new(here.map(|value| value as f32), yaw)
			}
		}
	}
}

/// The point `distance` around a closed path.
fn along(corners: &[[f64; 2]; 4], distance: f64) -> [f64; 2] {
	let legs = || (0..corners.len()).map(|index| (corners[index], corners[(index + 1) % corners.len()]));
	let length = |(from, to): ([f64; 2], [f64; 2])| (to[0] - from[0]).hypot(to[1] - from[1]);
	let mut left = distance.rem_euclid(legs().map(length).sum());
	for (from, to) in legs() {
		let leg = length((from, to));
		if left < leg {
			let unit = left / leg;
			return [from[0] + (to[0] - from[0]) * unit, from[1] + (to[1] - from[1]) * unit];
		}
		left -= leg;
	}
	corners[0]
}

/// How an attachment moves against its actor.
pub enum Rig {
	/// Rise this many metres and come back, every so often.
	Lift(f64),
	/// Spin this many times per second.
	Spin(f64),
}

pub struct Attachment {
	pub model: Arc<Model>,
	pub offset: Vec3,
	pub rig: Rig,
}

pub struct Actor {
	pub model: Arc<Model>,
	pub motion: Motion,
	pub attachments: Vec<Attachment>,
	/// How high above its origin the actor carries a LiDAR, if it does.
	pub lidar: Option<f32>,
}

/// One rigid part of an actor at one moment.
pub struct Posed<'a> {
	pub model: &'a Model,
	pub pose: Pose,
	pub lidar: Option<f32>,
}

impl Actor {
	pub fn pose(&self, seconds: f64) -> impl Iterator<Item = Posed<'_>> {
		let base = self.motion.pose(seconds);
		let heading = f64::from(base.sin).atan2(f64::from(base.cos));
		let body = Posed {
			model: &self.model,
			pose: base,
			lidar: self.lidar,
		};
		std::iter::once(body).chain(self.attachments.iter().map(move |attachment| {
			let mut offset = attachment.offset;
			let mut yaw = heading;
			match attachment.rig {
				Rig::Lift(height) => offset[1] += (height * (0.5 - 0.5 * (seconds * 0.6).cos())) as f32,
				Rig::Spin(rate) => yaw += (seconds * rate).fract() * TAU,
			}
			Posed {
				model: &attachment.model,
				pose: Pose::new(base.transform(offset), yaw),
				lidar: None,
			}
		}))
	}
}
