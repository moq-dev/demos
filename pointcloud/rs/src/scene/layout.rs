//! What stands where. X runs along the road and Z from the back wall out across it.

use std::sync::Arc;

use super::actor::{Actor, Attachment, Model, Motion, Rig};
use super::shape::{Solid, hash};

const CONCRETE: [u8; 3] = [104, 112, 122];
const ASPHALT: [u8; 3] = [52, 56, 66];
const PAVING: [u8; 3] = [132, 130, 124];
const PAINT: [u8; 3] = [236, 238, 240];
const YELLOW: [u8; 3] = [255, 196, 40];
const WALL: [u8; 3] = [92, 122, 150];
const DOOR: [u8; 3] = [60, 208, 214];
const STEEL: [u8; 3] = [150, 160, 172];
const UPRIGHT: [u8; 3] = [44, 98, 214];
const BEAM: [u8; 3] = [255, 122, 36];
const RUBBER: [u8; 3] = [40, 42, 48];
const GLASS: [u8; 3] = [88, 150, 190];
const HEADLIGHT: [u8; 3] = [255, 250, 214];
const TAILLIGHT: [u8; 3] = [255, 48, 48];
const CRATES: [[u8; 3]; 5] = [
	[196, 146, 92],
	[222, 176, 118],
	[164, 112, 70],
	[70, 170, 140],
	[206, 84, 92],
];

/// Paint is thin and small, so it needs far more points per area to be legible.
const LINE: f32 = 7.0;

/// Everything that never moves.
pub fn building() -> Vec<Solid> {
	let mut solids = vec![
		Solid::new([0.0, -0.1, -8.0], [48.0, 0.1, 32.0], CONCRETE).weight(0.4),
		Solid::new([0.0, -0.1, 14.0], [48.0, 0.1, 12.0], ASPHALT).weight(0.4),
		Solid::new([0.0, -0.1, 22.0], [48.0, 0.2, 4.0], PAVING).weight(0.5),
		// The back and left walls. The other two sides are open, to look in through.
		Solid::new([0.0, 0.0, -23.85], [48.0, 7.0, 0.3], WALL).weight(0.45),
		Solid::new([-23.85, 0.0, -10.0], [0.3, 7.0, 27.4], WALL).weight(0.45),
	];
	dock(&mut solids);
	frame(&mut solids);
	racks(&mut solids);
	road(&mut solids);
	solids
}

/// Shutters in the back wall, each with a painted bay before it, and pallets waiting outside.
fn dock(solids: &mut Vec<Solid>) {
	for x in [-18.0, -6.0, 6.0, 18.0] {
		solids.push(Solid::new([x, 0.0, -23.65], [3.6, 4.0, 0.1], DOOR));
		solids.push(Solid::new([x, 4.0, -23.6], [4.0, 0.3, 0.3], YELLOW).weight(2.0));
		solids.push(Solid::new([x, 0.0, 0.8], [1.4, 0.15, 1.2], CRATES[2]));
		solids.push(Solid::new(
			[x, 0.15, 0.8],
			[1.2, 1.0, 1.0],
			CRATES[(x.abs() as usize / 6) % 5],
		));
	}
	for z in [-17.0, -12.0, -7.0, -1.0] {
		solids.push(Solid::new([0.0, 0.0, z], [44.0, 0.01, 0.12], YELLOW).weight(LINE));
	}
}

/// Columns and roof beams.
fn frame(solids: &mut Vec<Solid>) {
	for x in [-23.0, -8.0, 8.0, 23.0] {
		solids.push(Solid::new([x, 0.0, 4.0], [0.4, 9.0, 0.4], STEEL).weight(1.5));
		solids.push(Solid::new([x, 9.0, -9.8], [0.25, 0.4, 28.0], STEEL));
	}
	for z in [-23.0, -10.0, 4.0] {
		solids.push(Solid::new([0.0, 9.0, z], [46.4, 0.4, 0.25], STEEL));
	}
}

/// Four rows of shelving, broken by an aisle down the middle.
fn racks(solids: &mut Vec<Solid>) {
	const LEVELS: [f32; 3] = [0.15, 2.0, 3.85];
	let mut seed = 0;
	for z in [-19.5, -14.5, -9.5, -4.5] {
		for center in [-12.0f32, 12.0] {
			for end in 0..5 {
				let x = center - 8.0 + end as f32 * 4.0;
				for side in [-0.6, 0.6] {
					solids.push(Solid::new([x, 0.0, z + side], [0.12, 5.6, 0.12], UPRIGHT).weight(2.5));
				}
			}
			for level in LEVELS {
				solids.push(Solid::new([center, level - 0.12, z], [16.0, 0.12, 1.2], BEAM).weight(0.6));
				for bay in 0..8 {
					seed += 1;
					// Some bays are empty.
					if hash(seed) < 0.2 {
						continue;
					}
					let x = center - 7.0 + bay as f32 * 2.0;
					let size = [
						1.1 + 0.6 * hash(seed + 1000),
						0.7 + 0.8 * hash(seed + 2000),
						0.8 + 0.3 * hash(seed + 3000),
					];
					let color = CRATES[(hash(seed + 4000) * CRATES.len() as f32) as usize];
					solids.push(Solid::new([x, level, z], size, color).weight(1.4));
				}
			}
		}
	}
}

/// Lane paint, a crossing, street lamps, and a trailer at the curb.
fn road(solids: &mut Vec<Solid>) {
	for z in [9.0, 19.0] {
		solids.push(Solid::new([0.0, 0.0, z], [48.0, 0.01, 0.12], PAINT).weight(LINE));
	}
	for dash in 0..12 {
		let x = -22.0 + dash as f32 * 4.0;
		solids.push(Solid::new([x, 0.0, 14.0], [2.0, 0.01, 0.15], PAINT).weight(LINE));
	}
	for stripe in 0..9 {
		let z = 10.0 + stripe as f32;
		solids.push(Solid::new([0.0, 0.0, z], [3.0, 0.01, 0.5], PAINT).weight(2.5));
	}
	for x in [-18.0, -6.0, 6.0, 18.0] {
		solids.push(Solid::new([x, 0.1, 20.6], [0.16, 6.0, 0.16], STEEL).weight(3.0));
		solids.push(Solid::new([x, 6.1, 19.9], [0.3, 0.15, 1.6], HEADLIGHT).weight(4.0));
	}
	for x in [-12.5, 0.8, 11.5] {
		solids.push(Solid::new([x, 0.1, 22.4], [0.3, 1.6, 0.3], CRATES[2]).weight(2.0));
		solids.push(Solid::new([x, 1.7, 22.4], [2.0, 1.4, 2.0], [66, 168, 88]));
		solids.push(Solid::new([x, 3.1, 22.4], [1.2, 0.9, 1.2], [92, 196, 104]));
	}
	solids.push(Solid::new([15.0, 0.9, 7.4], [8.0, 2.6, 2.3], [226, 230, 236]));
	for x in [12.2, 13.3, 18.0] {
		solids.push(Solid::new([x, 0.0, 7.4], [0.9, 0.9, 2.2], RUBBER));
	}
}

/// Everything that moves. `detail` scales how many points each model has.
pub fn actors(detail: f32) -> Vec<Actor> {
	let cart = |rgb, load| {
		Model::new(
			vec![
				Solid::new([0.0, 0.08, 0.0], [1.5, 0.35, 0.9], rgb).weight(2.0),
				Solid::new([0.0, 0.43, 0.0], [1.1, 0.7, 0.8], load).weight(2.0),
				Solid::new([0.7, 0.2, 0.0], [0.12, 0.12, 0.8], HEADLIGHT).weight(4.0),
			],
			detail,
		)
	};
	let car = |rgb| Model::new(car(rgb), detail);
	let van = Model::new(van(), detail);
	let rotor = Model::new(
		vec![
			Solid::new([0.0, 0.0, 0.0], [0.7, 0.03, 0.08], PAINT),
			Solid::new([0.0, 0.0, 0.0], [0.08, 0.03, 0.7], PAINT),
		],
		detail,
	);
	let route = |corners, speed, offset| Motion::Route { corners, speed, offset };
	let lane = |z, speed, offset| Motion::Lane { z, speed, offset };
	let plain = |model: Arc<Model>, motion| Actor {
		model,
		motion,
		attachments: Vec::new(),
		lidar: None,
	};

	let west = [[-22.0, -17.0], [-2.0, -17.0], [-2.0, -12.0], [-22.0, -12.0]];
	let east = [[2.0, -12.0], [22.0, -12.0], [22.0, -7.0], [2.0, -7.0]];
	let apron = [[-21.0, -1.0], [21.0, -1.0], [21.0, 2.5], [-21.0, 2.5]];
	let back = [[2.0, -17.0], [2.0, -22.0], [22.0, -22.0], [22.0, -17.0]];
	vec![
		plain(cart([255, 196, 40], CRATES[0]), route(west, 1.6, 0.0)),
		plain(cart([255, 196, 40], CRATES[3]), route(west, 1.6, 25.0)),
		plain(cart([60, 208, 214], CRATES[4]), route(east, 1.8, 10.0)),
		Actor {
			lidar: Some(1.5),
			..plain(cart([109, 227, 255], STEEL), route(apron, 1.5, 12.0))
		},
		Actor {
			attachments: vec![Attachment {
				model: Model::new(
					vec![
						Solid::new([1.7, 0.05, 0.0], [1.1, 0.08, 0.8], STEEL).weight(3.0),
						Solid::new([1.7, 0.13, 0.0], [1.0, 0.9, 1.0], CRATES[1]).weight(2.0),
					],
					detail,
				),
				offset: [0.0, 0.0, 0.0],
				rig: Rig::Lift(3.0),
			}],
			..plain(Model::new(forklift(), detail), route(back, 1.3, 5.0))
		},
		// A picking arm on its pedestal, between the pallets.
		Actor {
			attachments: vec![Attachment {
				model: Model::new(
					vec![
						Solid::new([0.7, 1.7, 0.0], [1.9, 0.25, 0.3], BEAM).weight(3.0),
						Solid::new([1.6, 0.9, 0.0], [0.2, 0.9, 0.2], STEEL).weight(4.0),
					],
					detail,
				),
				offset: [0.0, 0.0, 0.0],
				rig: Rig::Spin(0.12),
			}],
			..plain(
				Model::new(
					vec![
						Solid::new([0.0, 0.0, 0.0], [0.9, 0.3, 0.9], RUBBER),
						Solid::new([0.0, 0.3, 0.0], [0.4, 1.4, 0.4], BEAM).weight(2.0),
					],
					detail,
				),
				Motion::Fixed([0.0, 0.0, 0.8]),
			)
		},
		// The autonomous car.
		Actor {
			lidar: Some(1.9),
			..plain(car([238, 242, 248]), lane(11.5, 6.0, 8.0))
		},
		plain(van, lane(11.5, 6.0, 30.0)),
		plain(car([255, 150, 40]), lane(11.5, 6.0, 48.0)),
		plain(car([226, 62, 84]), lane(16.5, -7.0, 4.0)),
		plain(car([86, 126, 255]), lane(16.5, -7.0, 38.0)),
		drone([-11.0, 7.4, -11.0], [9.0, 0.7, 8.5], 0.4, &rotor, detail),
		drone([6.0, 7.0, 13.0], [14.0, 1.2, 6.5], 2.1, &rotor, detail),
	]
}

fn car(rgb: [u8; 3]) -> Vec<Solid> {
	let mut solids = vec![
		Solid::new([0.0, 0.35, 0.0], [4.4, 0.6, 1.8], rgb).weight(1.3),
		Solid::new([-0.3, 0.95, 0.0], [2.2, 0.55, 1.55], GLASS).weight(1.3),
		Solid::new([-0.3, 1.5, 0.0], [1.9, 0.08, 1.45], rgb).weight(1.3),
	];
	solids.extend(lights(2.2, 0.55, 1.6));
	solids.extend(wheels(1.4, 1.7));
	solids
}

fn van() -> Vec<Solid> {
	let mut solids = vec![
		Solid::new([-0.5, 0.45, 0.0], [4.6, 2.2, 2.0], [72, 200, 150]),
		Solid::new([2.3, 0.45, 0.0], [1.0, 1.2, 1.9], [72, 200, 150]),
		Solid::new([1.95, 1.65, 0.0], [0.5, 0.8, 1.8], GLASS),
	];
	solids.extend(lights(2.8, 0.7, 1.7));
	solids.extend(wheels(1.8, 1.9));
	solids
}

fn lights(front: f32, height: f32, width: f32) -> impl Iterator<Item = Solid> {
	[-0.5, 0.5].into_iter().flat_map(move |side| {
		let z = side * (width - 0.3);
		[
			Solid::new([front, height, z], [0.08, 0.18, 0.35], HEADLIGHT).weight(8.0),
			Solid::new([-front, height, z], [0.08, 0.18, 0.35], TAILLIGHT).weight(8.0),
		]
	})
}

fn wheels(axle: f32, width: f32) -> impl Iterator<Item = Solid> {
	[-axle, axle].into_iter().flat_map(move |x| {
		[-0.5, 0.5].map(|side| Solid::new([x, 0.0, side * width], [0.65, 0.65, 0.22], RUBBER).weight(1.5))
	})
}

fn forklift() -> Vec<Solid> {
	let mut solids = vec![
		Solid::new([-0.2, 0.25, 0.0], [1.9, 0.8, 1.1], BEAM).weight(1.5),
		Solid::new([-0.3, 2.0, 0.0], [1.2, 0.08, 1.0], RUBBER).weight(2.0),
		Solid::new([-0.9, 0.0, 0.0], [0.5, 0.5, 1.0], RUBBER),
		Solid::new([0.6, 0.0, 0.0], [0.5, 0.5, 1.1], RUBBER),
	];
	for z in [-0.4, 0.4] {
		solids.push(Solid::new([0.95, 0.1, z], [0.12, 3.6, 0.12], STEEL).weight(3.0));
		solids.push(Solid::new([-0.85, 1.05, z], [0.08, 0.95, 0.08], RUBBER).weight(3.0));
	}
	solids
}

fn drone(center: [f64; 3], reach: [f64; 3], phase: f64, rotor: &Arc<Model>, detail: f32) -> Actor {
	const ARM: f32 = 0.55;
	let body = Model::new(
		vec![
			Solid::new([0.0, 0.0, 0.0], [0.6, 0.2, 0.4], [255, 80, 160]).weight(6.0),
			Solid::new([0.0, 0.1, 0.0], [1.2, 0.05, 0.08], PAINT).weight(6.0),
			Solid::new([0.0, 0.1, 0.0], [0.08, 0.05, 1.2], PAINT).weight(6.0),
			Solid::new([0.3, 0.02, 0.0], [0.08, 0.1, 0.1], TAILLIGHT).weight(12.0),
		],
		// Small and far up, so it needs more points than its area earns.
		detail * 2.0,
	);
	let rotors = [[ARM, 0.0], [-ARM, 0.0], [0.0, ARM], [0.0, -ARM]];
	Actor {
		model: body,
		motion: Motion::Hover { center, reach, phase },
		attachments: rotors
			.map(|[x, z]| Attachment {
				model: rotor.clone(),
				offset: [x, 0.18, z],
				rig: Rig::Spin(2.3),
			})
			.into(),
		lidar: None,
	}
}
