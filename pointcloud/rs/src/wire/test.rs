use proptest::prelude::*;
use proptest::test_runner::RngSeed;
use serde::Deserialize;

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

/// `pointcloud/fixtures/tiles.json`, which the viewer decodes too.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Golden {
	name: String,
	tile: Bounds,
	max_points: usize,
	timestamp_us: String,
	points: Vec<GoldenPoint>,
	hex: String,
}

#[derive(Deserialize)]
struct Bounds {
	min: Vec3,
	max: Vec3,
}

#[derive(Deserialize)]
struct GoldenPoint {
	position: Vec3,
	rgb: [u8; 3],
	intensity: u8,
}

#[test]
fn golden_frames_encode_byte_for_byte() {
	let mut fixtures: serde_json::Value = serde_json::from_str(include_str!("../../../fixtures/tiles.json")).unwrap();
	let golden: Vec<Golden> = serde_json::from_value(fixtures["valid"].take()).unwrap();
	assert!(!golden.is_empty());
	for Golden {
		name,
		tile,
		max_points,
		timestamp_us,
		points,
		hex,
	} in golden
	{
		let tile = Aabb {
			min: tile.min,
			max: tile.max,
		};
		assert!(points.len() <= max_points, "{name}");
		let records: Vec<_> = points
			.iter()
			.map(
				|&GoldenPoint {
				     position,
				     rgb,
				     intensity,
				 }| {
					record(
						&Point {
							position,
							rgb,
							intensity,
						},
						&tile,
					)
				},
			)
			.collect();
		let bytes = frame(timestamp_us.parse().unwrap(), &[&records]);
		let bytes: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
		assert_eq!(bytes, hex, "{name}");
	}
}

/// A fixed seed keeps `just ci` repeatable. PROPTEST_CASES and PROPTEST_RNG_SEED widen it.
fn config() -> ProptestConfig {
	ProptestConfig {
		failure_persistence: None,
		rng_seed: match ProptestConfig::default().rng_seed {
			RngSeed::Random => RngSeed::Fixed(1),
			chosen => chosen,
		},
		..ProptestConfig::default()
	}
}

/// Any tile of the reference grid.
fn tiles() -> impl Strategy<Value = Aabb> {
	(0..crate::grid::TILES).prop_map(crate::grid::tile)
}

proptest! {
	#![proptest_config(config())]

	#[test]
	fn a_frame_is_its_header_then_every_record(
		timestamp in any::<u64>(),
		parts in prop::collection::vec(prop::collection::vec(any::<Record>(), 0..20), 0..5),
	) {
		let slices: Vec<&[Record]> = parts.iter().map(Vec::as_slice).collect();
		let bytes = frame(timestamp, &slices);
		let records = parts.concat();
		prop_assert_eq!(bytes.len(), HEADER_LEN + records.len() * RECORD_LEN);
		prop_assert_eq!(&bytes[..4], &[VERSION, 0, 0, 0]);
		prop_assert_eq!(&bytes[4..8], &(records.len() as u32).to_le_bytes());
		prop_assert_eq!(&bytes[8..16], &timestamp.to_le_bytes());
		prop_assert_eq!(&bytes[16..], records.as_flattened());
	}

	#[test]
	fn a_position_decodes_within_half_a_step_of_its_clamp(
		tile in tiles(),
		position in [-30f32..30.0, -5f32..17.0, -30f32..30.0],
		rgb in any::<[u8; 3]>(),
		intensity in any::<u8>(),
	) {
		let record = record(&Point { position, rgb, intensity }, &tile);
		prop_assert_eq!(&record[6..], &[rgb[0], rgb[1], rgb[2], intensity]);
		let decoded = dequantize(&record, &tile);
		for axis in 0..3 {
			let wanted = position[axis].clamp(tile.min[axis], tile.max[axis]);
			prop_assert!((decoded[axis] - wanted).abs() <= 12.0 / 65535.0 / 2.0 + 1e-5);
		}
	}

	#[test]
	fn quantization_is_monotonic_and_clamps_any_value(tile in tiles(), a in any::<f32>(), b in any::<f32>()) {
		prop_assume!(!a.is_nan() && !b.is_nan());
		let (min, max) = (tile.min[0], tile.max[0]);
		let (low, high) = (quantize(a.min(b), min, max), quantize(a.max(b), min, max));
		prop_assert!(low <= high);
		prop_assert!(a.min(b) > min || low == 0);
		prop_assert!(a.max(b) < max || high == u16::MAX);
	}
}
