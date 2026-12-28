use super::*;

const TILE: Aabb = Aabb {
	min: [-12.0, 0.0, 0.0],
	max: [0.0, 12.0, 12.0],
};

fn point(position: Vec3) -> Point {
	Point {
		position,
		rgb: [10, 20, 30],
		intensity: 40,
	}
}

/// What the viewer computes from a record.
fn dequantize(record: &Record, tile: &Aabb) -> Vec3 {
	std::array::from_fn(|axis| {
		let value = u16::from_le_bytes([record[axis * 2], record[axis * 2 + 1]]);
		tile.min[axis] + f32::from(value) / 65535.0 * (tile.max[axis] - tile.min[axis])
	})
}

#[test]
fn quantization_round_trips_within_half_a_step() {
	// Half a step of a 12 m tile, plus f32 slack.
	let tolerance = 12.0 / 65535.0 / 2.0 + 1e-5;
	for step in 0..=1000 {
		let along = step as f32 / 1000.0 * 12.0;
		let position = [along - 12.0, along, 12.0 - along];
		let decoded = dequantize(&record(&point(position), &TILE), &TILE);
		for axis in 0..3 {
			let error = (decoded[axis] - position[axis]).abs();
			assert!(error <= tolerance, "{position:?} decoded to {decoded:?}");
		}
	}
}

#[test]
fn quantization_covers_the_range_and_clamps() {
	assert_eq!(quantize(-12.0, -12.0, 0.0), 0);
	assert_eq!(quantize(0.0, -12.0, 0.0), 65535);
	assert_eq!(quantize(-6.0, -12.0, 0.0), 32768);
	assert_eq!(quantize(-13.0, -12.0, 0.0), 0);
	assert_eq!(quantize(1.0, -12.0, 0.0), 65535);
}

/// Every byte, written out by hand from the contract.
#[test]
fn a_frame_matches_the_documented_bytes() {
	let first = record(&point([-12.0, 12.0, 6.0]), &TILE);
	let second = record(&point([0.0, 0.0, 0.0]), &TILE);
	assert_eq!(
		frame(0x0102_0304_0506_0708, &[&[first], &[second]]),
		[
			1, 0, 0, 0, // version, flags, reserved
			2, 0, 0, 0, // point count
			8, 7, 6, 5, 4, 3, 2, 1, // timestamp
			0, 0, 0xff, 0xff, 0x00, 0x80, 10, 20, 30, 40, // the first point
			0xff, 0xff, 0, 0, 0, 0, 10, 20, 30, 40, // the second
		]
	);
}

#[test]
fn an_empty_frame_is_only_a_header() {
	assert_eq!(frame(0, &[]), [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
}
