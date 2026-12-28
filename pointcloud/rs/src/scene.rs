//! A warehouse beside a road, sampled as an RGB-D rig and two spinning LiDARs would see it.
//!
//! The scene is a pure function of time, so nothing needs simulating while nobody watches. Each
//! frame of a tile holds, up to its point budget:
//!
//! - points fixed to whatever is moving through it,
//! - returns from the [`lidar`] rays that end in it,
//! - and points fixed to the building, which fill the rest.
//!
//! Every source is ordered so that any prefix covers its surfaces evenly. The coarse level is thus
//! a subset of the fine one, and points hold still when a viewer switches between them.

mod actor;
mod layout;
mod lidar;
mod shape;

use crate::grid::{self, Budget, Lod};
use crate::wire::{self, Point, Record};
use actor::{Actor, Posed};
use shape::{Face, Solid};

/// The point density models are authored for. A larger budget scales it up.
const REFERENCE_FINE: f32 = 4096.0;

/// A point competing for a place in a frame. The lowest ranks win.
struct Candidate {
	rank: f32,
	record: Record,
}

/// What moves through one tile at one moment.
#[derive(Default)]
struct Live {
	actors: Vec<Candidate>,
	returns: Vec<Candidate>,
}

pub struct Scene {
	budget: Budget,
	solids: Vec<Solid>,
	actors: Vec<Actor>,
	/// Each tile's fixed points, already packed.
	fixed: Vec<Vec<Record>>,
}

impl Scene {
	pub fn new(budget: Budget) -> Self {
		let solids = layout::building();
		let count = budget.points(Lod::Coarse).max(budget.points(Lod::Fine));
		let fixed = (0..grid::TILES).map(|tile| fixed(&solids, tile, count)).collect();
		let detail = (count as f32 / REFERENCE_FINE).max(0.25);
		Self {
			budget,
			solids,
			actors: layout::actors(detail),
			fixed,
		}
	}

	/// The frame of every `(tile, lod)` in `wanted`, `seconds` into the scene. Only those tiles are
	/// computed.
	pub fn render(&self, seconds: f64, timestamp_us: u64, wanted: &[(usize, Lod)]) -> Vec<Vec<u8>> {
		let mut live: Vec<Option<Live>> = (0..grid::TILES).map(|_| None).collect();
		for (tile, _) in wanted {
			live[*tile] = Some(Live::default());
		}
		let posed: Vec<Posed> = self.actors.iter().flat_map(|actor| actor.pose(seconds)).collect();

		for part in &posed {
			for (index, point) in part.model.points.iter().enumerate() {
				let point = part.pose.place(point);
				let rank = index as f32 / part.model.points.len() as f32;
				push(&mut live, point, rank, |live| &mut live.actors);
			}
		}
		let tiles: Vec<_> = (0..grid::TILES)
			.filter(|tile| live[*tile].is_some())
			.map(grid::tile)
			.collect();
		lidar::scan(&self.solids, &posed, &tiles, seconds, |point, rank| {
			push(&mut live, point, rank, |live| &mut live.returns);
		});

		wanted
			.iter()
			.map(|(tile, lod)| {
				let limit = self.budget.points(*lod);
				let live = live[*tile].as_mut().expect("every wanted tile was computed");
				let actors = lowest(&mut live.actors, limit / 2);
				let returns = lowest(&mut live.returns, limit / 4);
				let rest = limit - actors.len() - returns.len();
				wire::frame(timestamp_us, &[&actors, &returns, &self.fixed[*tile][..rest]])
			})
			.collect()
	}
}

/// Offer `point` to its tile, if that tile is wanted.
fn push(live: &mut [Option<Live>], point: Point, rank: f32, kind: fn(&mut Live) -> &mut Vec<Candidate>) {
	let Some(tile) = grid::locate(point.position) else {
		return;
	};
	if let Some(live) = &mut live[tile] {
		let record = wire::record(&point, &grid::tile(tile));
		kind(live).push(Candidate { rank, record });
	}
}

/// The `limit` lowest-ranked records.
fn lowest(candidates: &mut [Candidate], limit: usize) -> Vec<Record> {
	if limit < candidates.len() {
		candidates.select_nth_unstable_by(limit, |a, b| a.rank.total_cmp(&b.rank));
	}
	candidates
		.iter()
		.take(limit)
		.map(|candidate| candidate.record)
		.collect()
}

/// Exactly `count` points on the surfaces of `solids` within `tile`.
fn fixed(solids: &[Solid], tile: usize, count: usize) -> Vec<Record> {
	let aabb = grid::tile(tile);
	let faces: Vec<Face> = solids
		.iter()
		.flat_map(Solid::faces)
		.filter_map(|face| face.clip(&aabb))
		// A face on a shared edge belongs to one tile.
		.filter(|face| grid::locate(face.center()) == Some(tile))
		.collect();
	shape::sample(&faces)
		.filter(|point| grid::locate(point.position) == Some(tile))
		.filter(|point| !solids.iter().any(|solid| solid.buries(point.position)))
		.map(|point| wire::record(&point, &aabb))
		.take(count)
		.collect()
}

#[cfg(test)]
mod test;
