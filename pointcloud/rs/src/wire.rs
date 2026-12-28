//! The binary tile frame, as `pointcloud/README.md` documents it.

use serde::Serialize;

/// The layout this producer writes.
pub const VERSION: u8 = 1;
/// Bytes before the first record: version, flags, reserved, point count, timestamp.
pub const HEADER_LEN: usize = 16;
/// Bytes per point: three `u16` coordinates, three color channels, and intensity.
pub const RECORD_LEN: usize = 10;

/// Metres, Y-up.
pub type Vec3 = [f32; 3];

/// One packed point.
pub type Record = [u8; RECORD_LEN];

/// An axis-aligned box, in metres.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Aabb {
	pub min: Vec3,
	pub max: Vec3,
}

/// A colored point in world space.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
	pub position: Vec3,
	pub rgb: [u8; 3],
	pub intensity: u8,
}

/// Map `value` linearly from `min..=max` onto the whole `u16` range, clamping what lies outside.
fn quantize(value: f32, min: f32, max: f32) -> u16 {
	let unit = ((value - min) / (max - min)).clamp(0.0, 1.0);
	(unit * f32::from(u16::MAX)).round() as u16
}

/// Pack `point`, quantized over the box of the tile that carries it.
pub fn record(point: &Point, tile: &Aabb) -> Record {
	let mut record = [0; RECORD_LEN];
	for axis in 0..3 {
		let value = quantize(point.position[axis], tile.min[axis], tile.max[axis]);
		record[axis * 2..][..2].copy_from_slice(&value.to_le_bytes());
	}
	record[6..9].copy_from_slice(&point.rgb);
	record[9] = point.intensity;
	record
}

/// A whole frame holding every record of `parts`, in order.
pub fn frame(timestamp_us: u64, parts: &[&[Record]]) -> Vec<u8> {
	let count: usize = parts.iter().map(|part| part.len()).sum();
	let mut frame = Vec::with_capacity(HEADER_LEN + count * RECORD_LEN);
	// The flags and the reserved field stay zero.
	frame.extend([VERSION, 0, 0, 0]);
	frame.extend(
		u32::try_from(count)
			.expect("a tile's point budget fits a u32")
			.to_le_bytes(),
	);
	frame.extend(timestamp_us.to_le_bytes());
	for part in parts {
		frame.extend_from_slice(part.as_flattened());
	}
	frame
}

#[cfg(test)]
mod test;
