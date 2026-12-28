use std::collections::HashSet;

use super::*;

#[test]
fn the_tiles_cover_the_scene_exactly() {
	assert_eq!(tile(0).min, BOUNDS.min);
	assert_eq!(tile(TILES - 1).max, BOUNDS.max);
	let area: f32 = (0..TILES)
		.map(tile)
		.map(|tile| (tile.max[0] - tile.min[0]) * (tile.max[2] - tile.min[2]))
		.sum();
	assert_eq!(area, 48.0 * 48.0);
}

#[test]
fn every_point_lands_in_the_tile_that_holds_it() {
	for x in -48..=48 {
		for z in -48..=48 {
			let position = [x as f32 / 2.0, 3.0, z as f32 / 2.0];
			let aabb = tile(locate(position).expect("inside the scene"));
			for (axis, value) in position.into_iter().enumerate() {
				assert!(
					aabb.min[axis] <= value && value <= aabb.max[axis],
					"{position:?} in {aabb:?}"
				);
			}
		}
	}
}

#[test]
fn edges_belong_to_one_tile() {
	assert_eq!(locate([-24.0, 0.0, -24.0]), Some(0));
	// Tile 1 starts where tile 0 ends, along X, and tile 4 along Z.
	assert_eq!(locate([-12.0, 0.0, -24.0]), Some(1));
	assert_eq!(locate([-24.0, 0.0, -12.0]), Some(4));
	assert_eq!(locate([24.0, 12.0, 24.0]), Some(TILES - 1));
}

#[test]
fn points_outside_the_scene_have_no_tile() {
	for position in [
		[-24.1, 1.0, 0.0],
		[24.1, 1.0, 0.0],
		[0.0, -0.1, 0.0],
		[0.0, 12.1, 0.0],
		[0.0, 1.0, 24.1],
		[f32::NAN, 1.0, 0.0],
	] {
		assert_eq!(locate(position), None, "{position:?}");
	}
}

#[test]
fn the_manifest_matches_its_contract() {
	let budget = Budget {
		coarse: 2048,
		fine: 16384,
	};
	let manifest = serde_json::to_value(Manifest::new(20, budget)).unwrap();
	assert_eq!(manifest["version"], 1);
	assert_eq!(manifest["targetHz"], 20);
	assert_eq!(
		manifest["bounds"],
		serde_json::json!({ "min": [-24.0, 0.0, -24.0], "max": [24.0, 12.0, 24.0] })
	);
	let tiles = manifest["tiles"].as_array().unwrap();
	assert_eq!(tiles.len(), TILES);
	assert_eq!(
		tiles[0],
		serde_json::json!({
			"id": "0:0",
			"min": [-24.0, 0.0, -24.0],
			"max": [-12.0, 12.0, -12.0],
			"lods": {
				"coarse": { "track": "tile/0/0/coarse", "maxPoints": 2048 },
				"fine": { "track": "tile/0/0/fine", "maxPoints": 16384 },
			},
		})
	);
	// The first index is X and the second is Z.
	assert_eq!(tiles[6]["id"], "2:1");
	assert_eq!(tiles[6]["min"], serde_json::json!([0.0, 0.0, -12.0]));
	assert_eq!(tiles[6]["lods"]["fine"]["track"], "tile/2/1/fine");
	let ids: HashSet<_> = tiles.iter().map(|tile| tile["id"].as_str().unwrap()).collect();
	assert_eq!(ids.len(), TILES);
}
