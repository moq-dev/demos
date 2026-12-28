use std::collections::HashSet;

use super::*;
use crate::grid::TILES;
use crate::wire::{HEADER_LEN, RECORD_LEN};

const BUDGET: Budget = Budget {
	coarse: 128,
	fine: 1024,
};

fn records(frame: &[u8]) -> HashSet<&[u8]> {
	frame[HEADER_LEN..].chunks(RECORD_LEN).collect()
}

#[test]
fn every_tile_fills_its_budget() {
	let scene = Scene::new(BUDGET);
	let wanted: Vec<_> = (0..TILES)
		.flat_map(|tile| [(tile, Lod::Coarse), (tile, Lod::Fine)])
		.collect();
	for (frame, (tile, lod)) in scene.render(3.0, 7, &wanted).iter().zip(&wanted) {
		let count = u32::from_le_bytes(frame[4..8].try_into().unwrap()) as usize;
		assert_eq!(count, BUDGET.points(*lod), "tile {tile}");
		assert_eq!(frame.len(), HEADER_LEN + count * RECORD_LEN);
	}
}

/// A tile's points do not depend on which others are watched, and the scene repeats exactly.
#[test]
fn a_tile_renders_the_same_alone() {
	let scene = Scene::new(BUDGET);
	let all: Vec<_> = (0..TILES).map(|tile| (tile, Lod::Fine)).collect();
	let together = scene.render(12.5, 7, &all);
	for tile in 0..TILES {
		assert_eq!(scene.render(12.5, 7, &all[tile..=tile]), together[tile..=tile]);
	}
}

/// Each tile changes over ten seconds, so no part of the scene looks like a static file, while
/// most of its points hold still from one frame to the next.
#[test]
fn every_tile_is_alive_and_stable() {
	let scene = Scene::new(BUDGET);
	let all: Vec<_> = (0..TILES).map(|tile| (tile, Lod::Fine)).collect();
	let start = scene.render(0.0, 0, &all);
	let next = scene.render(0.1, 0, &all);
	let mut changed = [false; TILES];
	for second in 1..=10 {
		for (tile, frame) in scene.render(f64::from(second), 0, &all).iter().enumerate() {
			changed[tile] |= *frame != start[tile];
		}
	}
	assert_eq!(changed, [true; TILES]);
	for tile in 0..TILES {
		let kept = records(&start[tile]).intersection(&records(&next[tile])).count();
		assert!(kept * 5 >= BUDGET.fine as usize, "tile {tile} kept only {kept} points");
	}
}

#[test]
fn a_ray_meets_the_near_side_of_a_box() {
	let solid = Solid::new([5.0, 0.0, 0.0], [2.0, 2.0, 2.0], [0; 3]);
	assert_eq!(shape::enter(&solid.aabb, [0.0, 1.0, 0.0], [1.0, 0.0, 0.0]), Some(4.0));
	assert_eq!(shape::enter(&solid.aabb, [0.0, 1.0, 0.0], [-1.0, 0.0, 0.0]), None);
	assert_eq!(shape::enter(&solid.aabb, [0.0, 3.0, 0.0], [1.0, 0.0, 0.0]), None);
	assert!(shape::touches(&solid.aabb, [5.0, 1.0, 0.0], [1.0, 0.0, 0.0], 1.0));
	assert!(!shape::touches(&solid.aabb, [0.0, 1.0, 0.0], [1.0, 0.0, 0.0], 3.0));
}

/// A box between the sensor and a wall takes the returns the wall would have had, and only rays
/// that can end in a watched tile are cast.
#[test]
fn the_lidar_casts_shadows_within_the_watched_tiles() {
	let actors = [Actor {
		model: actor::Model::new(vec![Solid::new([0.0; 3], [0.1; 3], [0; 3])], 0.0),
		motion: actor::Motion::Fixed([-18.0, 0.0, -18.0]),
		attachments: Vec::new(),
		lidar: Some(1.0),
	}];
	let posed: Vec<_> = actors.iter().flat_map(|actor| actor.pose(0.0)).collect();
	let wall = Solid::new([-10.0, 0.0, -18.0], [1.0, 8.0, 10.0], [0; 3]);
	let near = Solid::new([-14.0, 0.0, -18.0], [1.0, 8.0, 20.0], [0; 3]);
	let scan = |solids: &[Solid], tiles: &[usize]| {
		let tiles: Vec<_> = tiles.iter().copied().map(grid::tile).collect();
		let mut hits = Vec::new();
		lidar::scan(solids, &posed, &tiles, 0.0, |point, _| hits.push(point.position[0]));
		hits
	};
	let open = scan(&[wall], &[1]);
	assert!(!open.is_empty());
	assert!(open.iter().all(|x| *x >= -10.51), "{open:?}");
	let blocked = scan(&[wall, near], &[0, 1]);
	assert!(blocked.iter().any(|x| (x + 14.5).abs() < 0.01), "{blocked:?}");
	assert!(blocked.iter().all(|x| *x < -10.51), "the wall was seen through the box");
	assert!(scan(&[wall], &[15]).is_empty(), "cast toward a tile nobody watches");
}

/// Rounding can put a return just beneath the floor, which would drop a whole ring. Which heights do
/// that depends on the platform's `sin`, so try many.
#[test]
fn every_ground_return_lands_in_a_tile() {
	let ground = Solid::new([0.0, -0.1, 0.0], [48.0, 0.1, 48.0], [0; 3]);
	let tiles: Vec<_> = (0..TILES).map(grid::tile).collect();
	let model = actor::Model::new(vec![Solid::new([0.0; 3], [0.1; 3], [0; 3])], 0.0);
	for step in 0..50 {
		let actor = Actor {
			model: model.clone(),
			motion: actor::Motion::Fixed([0.0; 3]),
			attachments: Vec::new(),
			lidar: Some(1.0 + step as f32 * 0.02),
		};
		let posed: Vec<_> = actor.pose(0.0).collect();
		let mut returns = 0;
		lidar::scan(&[ground], &posed, &tiles, 0.0, |point, _| {
			returns += 1;
			assert!(grid::locate(point.position).is_some(), "{point:?}");
		});
		assert!(returns > 0);
	}
}
