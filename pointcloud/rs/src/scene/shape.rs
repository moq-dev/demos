//! Axis-aligned boxes: how they are sampled, and where a ray meets them.

use crate::wire::{Aabb, Point, Vec3};

/// A colored box.
#[derive(Clone, Copy, Debug)]
pub struct Solid {
	pub aabb: Aabb,
	pub rgb: [u8; 3],
	/// Points per unit area, relative to other solids.
	pub weight: f32,
}

impl Solid {
	/// A box standing on `base`, the center of its bottom face.
	pub const fn new(base: Vec3, size: Vec3, rgb: [u8; 3]) -> Self {
		let (x, z) = (size[0] / 2.0, size[2] / 2.0);
		Self {
			aabb: Aabb {
				min: [base[0] - x, base[1], base[2] - z],
				max: [base[0] + x, base[1] + size[1], base[2] + z],
			},
			rgb,
			weight: 1.0,
		}
	}

	pub const fn weight(mut self, weight: f32) -> Self {
		self.weight = weight;
		self
	}

	pub fn faces(&self) -> impl Iterator<Item = Face> + use<> {
		let solid = *self;
		(0..6).map(move |side| {
			let (axis, top) = (side / 2, side % 2 == 1);
			let mut aabb = solid.aabb;
			if top {
				aabb.min[axis] = aabb.max[axis];
			} else {
				aabb.max[axis] = aabb.min[axis];
			}
			// A fixed key light, so the boxes read as solid without any normals on the wire.
			let light = [0.72, 0.84, 0.45, 1.0, 0.62, 0.92][side];
			Face {
				aabb,
				axis,
				rgb: solid.rgb.map(|channel| f32::from(channel) * light),
				intensity: 150.0 * light,
				weight: solid.weight,
			}
		})
	}

	/// Whether `point` is under the surface, where no sensor could see it.
	pub fn buries(&self, point: Vec3) -> bool {
		const SKIN: f32 = 1e-3;
		(0..3).all(|axis| self.aabb.min[axis] + SKIN < point[axis] && point[axis] < self.aabb.max[axis] - SKIN)
	}
}

/// Where a ray enters `aabb`, as a distance along `direction`. `None` when it misses, or when it
/// starts inside.
pub fn enter(aabb: &Aabb, origin: Vec3, direction: Vec3) -> Option<f32> {
	let (near, far) = span(aabb, origin, direction)?;
	(near > 0.0 && near <= far).then_some(near)
}

/// Whether the first `range` of a ray touches `aabb`.
pub fn touches(aabb: &Aabb, origin: Vec3, direction: Vec3, range: f32) -> bool {
	span(aabb, origin, direction).is_some_and(|(near, far)| near <= far && far >= 0.0 && near <= range)
}

/// The distances at which a ray's line crosses into and out of `aabb`.
fn span(aabb: &Aabb, origin: Vec3, direction: Vec3) -> Option<(f32, f32)> {
	let (mut near, mut far) = (f32::NEG_INFINITY, f32::INFINITY);
	for axis in 0..3 {
		if direction[axis].abs() < 1e-9 {
			if origin[axis] < aabb.min[axis] || origin[axis] > aabb.max[axis] {
				return None;
			}
			continue;
		}
		let a = (aabb.min[axis] - origin[axis]) / direction[axis];
		let b = (aabb.max[axis] - origin[axis]) / direction[axis];
		near = near.max(a.min(b));
		far = far.min(a.max(b));
	}
	Some((near, far))
}

/// One flat side of a [`Solid`].
#[derive(Clone, Copy, Debug)]
pub struct Face {
	/// Flat along `axis`.
	aabb: Aabb,
	axis: usize,
	rgb: [f32; 3],
	intensity: f32,
	weight: f32,
}

impl Face {
	/// The axes the face extends along.
	fn sides(&self) -> [usize; 2] {
		[(self.axis + 1) % 3, (self.axis + 2) % 3]
	}

	/// The part inside `bounds`, unless none is.
	pub fn clip(mut self, bounds: &Aabb) -> Option<Self> {
		for axis in 0..3 {
			self.aabb.min[axis] = self.aabb.min[axis].max(bounds.min[axis]);
			self.aabb.max[axis] = self.aabb.max[axis].min(bounds.max[axis]);
		}
		let flat = self.aabb.min[self.axis] <= self.aabb.max[self.axis];
		(flat
			&& self
				.sides()
				.iter()
				.all(|axis| self.aabb.min[*axis] < self.aabb.max[*axis]))
		.then_some(self)
	}

	pub fn center(&self) -> Vec3 {
		std::array::from_fn(|axis| (self.aabb.min[axis] + self.aabb.max[axis]) / 2.0)
	}

	pub fn area(&self) -> f32 {
		self.sides()
			.iter()
			.map(|axis| self.aabb.max[*axis] - self.aabb.min[*axis])
			.product()
	}

	/// The point at `uv`, both in `0..1`, with some `grain` in `0..1` so flat colors look scanned.
	fn point(&self, uv: [f64; 2], grain: f32) -> Point {
		let mut position = self.aabb.min;
		for (axis, along) in self.sides().into_iter().zip(uv) {
			position[axis] += along as f32 * (self.aabb.max[axis] - self.aabb.min[axis]);
		}
		let grain = 0.88 + 0.24 * grain;
		Point {
			position,
			rgb: self.rgb.map(|channel| (channel * grain) as u8),
			intensity: (self.intensity * grain) as u8,
		}
	}
}

/// An endless run of points over `faces`, by area and weight. Any prefix covers them evenly.
pub fn sample(faces: &[Face]) -> impl Iterator<Item = Point> + use<'_> {
	let mut total = 0.0;
	let ends: Vec<f64> = faces
		.iter()
		.map(|face| {
			total += f64::from(face.area() * face.weight);
			total
		})
		.collect();
	let mut taken = vec![0u32; faces.len()];
	let count = if faces.is_empty() { 0 } else { u32::MAX };
	(1..=count).map(move |index| {
		let at = radical_inverse(index) * total;
		let face = ends.partition_point(|end| *end <= at).min(faces.len() - 1);
		taken[face] += 1;
		// The R2 sequence, started somewhere else on each face.
		let step = f64::from(taken[face]) + face as f64 * 0.37;
		let uv = [
			(step * 0.754_877_666_246_693).fract(),
			(step * 0.569_840_290_998_053).fract(),
		];
		faces[face].point(uv, hash(index))
	})
}

/// `index` with its bits mirrored behind the point: 1/2, 1/4, 3/4, 1/8, and so on.
pub fn radical_inverse(index: u32) -> f64 {
	f64::from(index.reverse_bits()) / (f64::from(u32::MAX) + 1.0)
}

/// A repeatable value in `0..1` for `seed`.
pub fn hash(seed: u32) -> f32 {
	let mut value = seed.wrapping_add(0x9e37_79b9);
	value = (value ^ (value >> 16)).wrapping_mul(0x21f0_aaad);
	value = (value ^ (value >> 15)).wrapping_mul(0x735a_2d97);
	value ^= value >> 15;
	(value >> 8) as f32 / (1 << 24) as f32
}
