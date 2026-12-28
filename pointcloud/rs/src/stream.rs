//! Publishes the scene's tracks, computing only the tiles someone watches and nothing at all while
//! nobody does.

use std::num::{NonZeroU16, NonZeroU32};
use std::sync::Arc;
use std::task::Poll;
use std::time::Duration;

use anyhow::Context;
use kio::clock::{self, Instant, Wall};
use moq_net::{Timescale, Timestamp, frame, track};

use crate::grid::{self, Budget, Lod, Manifest};
use crate::scene::Scene;

/// The most points a tile may be given. 10 MB a frame is already far past any real link.
const MAX_POINTS: u32 = 1 << 20;

/// How long a superseded frame may still be delivered. Viewers skip to the newest by default, but one
/// on a link slower than its tiles can ask for this much slack, so each frame finishes instead of
/// being cut off by the next.
const MAX_AGE: Duration = Duration::from_secs(1);

/// How to publish the scene.
pub struct Options {
	/// Frames per second of each watched track.
	pub hz: NonZeroU16,
	pub coarse_points: NonZeroU32,
	pub fine_points: NonZeroU32,
}

/// One tile at one level of detail.
struct Layer {
	tile: usize,
	lod: Lod,
	track: track::Producer,
}

/// The scene's manifest and tile tracks.
pub struct Stream {
	scene: Arc<Scene>,
	layers: Vec<Layer>,
	/// The time between frames.
	period: Duration,
	/// When the scene started, on both clocks.
	started: (Instant, Wall),
	/// Held so the track stays open.
	_manifest: moq_json::snapshot::Producer<Manifest>,
}

impl Stream {
	/// Create the tracks on `broadcast`. No points are published until [`Self::run`].
	pub fn new(broadcast: &mut moq_net::broadcast::Producer, options: Options) -> anyhow::Result<Self> {
		let budget = Budget {
			coarse: options.coarse_points.get(),
			fine: options.fine_points.get(),
		};
		anyhow::ensure!(
			budget.coarse.max(budget.fine) <= MAX_POINTS,
			"a tile holds at most {MAX_POINTS} points"
		);
		let started = (clock::now(), clock::wall());
		let info = track::Info::default().with_timescale(Timescale::MICRO);

		let track = broadcast
			.create_track("manifest", info.clone().with_compression(track::Compression::Deflate))
			.context("duplicate manifest track")?;
		let config = moq_json::snapshot::Config::default().with_deltas(false);
		let mut manifest = moq_json::snapshot::Producer::new(track, config);
		let timestamp = Timestamp::from_micros(timestamp_us(started, started.0))?;
		manifest.update(&Manifest::new(options.hz.get(), budget), timestamp)?;

		let mut layers = Vec::new();
		for tile in 0..grid::TILES {
			for lod in [Lod::Coarse, Lod::Fine] {
				let name = grid::track_name(tile, lod);
				let track = broadcast
					.create_track(name.as_str(), info.clone().with_max_age(MAX_AGE))
					.with_context(|| format!("duplicate {name} track"))?;
				layers.push(Layer { tile, lod, track });
			}
		}

		Ok(Self {
			scene: Arc::new(Scene::new(budget)),
			layers,
			period: Duration::from_secs(1) / u32::from(options.hz.get()),
			started,
			_manifest: manifest,
		})
	}

	/// Publish until a track fails.
	pub async fn run(mut self) -> anyhow::Result<()> {
		let mut ticker = clock::interval(self.period);
		ticker.set_missed_tick_behavior(clock::MissedTickBehavior::Skip);
		loop {
			self.wanted().await?;
			ticker.tick().await;
			self.tick().await?;
			// A frame slower than the interval leaves the next tick ready, so give the session a turn.
			tokio::task::yield_now().await;
		}
	}

	/// Return at once while someone watches any tile. Otherwise sleep until someone does.
	async fn wanted(&self) -> anyhow::Result<()> {
		// Fresh handles, so the first poll of each reports its current state.
		let mut demands: Vec<_> = self.layers.iter().map(|layer| layer.track.demand()).collect();
		if demands.iter().any(track::Demand::wanted) {
			return Ok(());
		}
		tracing::info!("no viewers, pausing");
		kio::wait(move |waiter| {
			for demand in &mut demands {
				// Poll until pending, which is what arms the waiter.
				while let Poll::Ready(wanted) = demand.poll_wanted_changed(waiter) {
					match wanted {
						Ok(false) => {}
						Ok(true) => return Poll::Ready(Ok(())),
						Err(err) => return Poll::Ready(Err(err)),
					}
				}
			}
			Poll::Pending
		})
		.await?;
		tracing::info!("viewer subscribed, resuming");
		Ok(())
	}

	/// Publish one frame on every watched track.
	async fn tick(&mut self) -> anyhow::Result<()> {
		let mut layers: Vec<_> = self
			.layers
			.iter_mut()
			.filter(|layer| layer.track.demand().wanted())
			.collect();
		if layers.is_empty() {
			return Ok(());
		}
		let now = clock::now();
		let timestamp_us = timestamp_us(self.started, now);
		let seconds = now.saturating_duration_since(self.started.0).as_secs_f64();

		// Off the runtime, so the session keeps moving while the CPU casts rays.
		let scene = self.scene.clone();
		let wanted: Vec<_> = layers.iter().map(|layer| (layer.tile, layer.lod)).collect();
		let frames = tokio::task::spawn_blocking(move || scene.render(seconds, timestamp_us, &wanted)).await?;

		let timestamp = Timestamp::from_micros(timestamp_us)?;
		for (layer, payload) in layers.iter_mut().zip(frames) {
			layer.track.write_frame(frame::Frame::new(timestamp, payload))?;
		}
		Ok(())
	}
}

/// The Unix time of `now` in microseconds. It follows the monotonic clock from the start of the
/// scene, so a correction to the wall clock never rewinds a track.
fn timestamp_us((instant, wall): (Instant, Wall), now: Instant) -> u64 {
	let elapsed = now.saturating_duration_since(instant);
	let unix = wall.saturating_duration_since(Wall::UNIX_EPOCH) + elapsed;
	u64::try_from(unix.as_micros()).unwrap_or(u64::MAX)
}

#[cfg(test)]
mod test;
