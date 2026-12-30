//! Status track: JSON state published to viewers each frame.
//!
//! Contains which buttons are held, per-viewer latency measurements,
//! encoding stats, and an optional location label. Published through
//! [`moq_json`], which skips unchanged values and emits merge-patch
//! deltas between snapshots so frequent small changes stay cheap.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::emulator::{Button, ResetVotes};
use crate::stats::StatsReport;

/// A single latency component measurement.
#[derive(Serialize)]
pub struct LatencyEntry {
	pub label: String,
	pub ms: u32,
}

/// Per-frame status broadcast to all viewers on the "status" track.
#[derive(Serialize)]
pub struct Status {
	/// Currently pressed buttons (union across all viewers).
	pub buttons: Vec<Button>,
	/// Nonempty held buttons by viewer. Keep the empty object when everyone releases.
	pub inputs: BTreeMap<crate::input::ViewerId, Vec<Button>>,
	/// How many controllers are plugged in.
	pub controllers: u8,
	/// Every controller, counted from 0, with its viewers and the buttons each holds. Unlike
	/// `inputs`, a viewer holding nothing is listed, so these count each controller's players.
	pub slots: BTreeMap<u8, BTreeMap<crate::input::ViewerId, Vec<Button>>>,
	/// The vote to reset in progress, if any.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub reset: Option<ResetVotes>,
	/// Per-viewer latency breakdown: viewer id to its ordered components. The player count is
	/// the number of keys.
	pub latency: BTreeMap<crate::input::ViewerId, Vec<LatencyEntry>>,
	/// Encoding and emulation performance stats.
	pub stats: StatsReport,
	/// Optional server location label (e.g. "Dallas, TX").
	#[serde(skip_serializing_if = "Option::is_none")]
	pub location: Option<String>,
}

/// Manages the status track, publishing snapshots and deltas via [`moq_json`].
pub struct StatusPublisher {
	producer: moq_json::snapshot::Producer<Status>,
	track: moq_net::track::Producer,
	last_tick: Option<u64>,
	generation: moq_net::Identity,
}

impl StatusPublisher {
	pub fn new(broadcast: &mut moq_net::broadcast::Producer, generation: moq_net::Identity) -> anyhow::Result<Self> {
		let track = broadcast
			.create_track(
				"status",
				moq_net::track::Info::default()
					.with_timescale(moq_net::Timescale::MILLI)
					// A joiner asks for a fresh snapshot once the deltas outweigh eight of them.
					.with_refresh(moq_net::track::Refresh::default().with_ratio(8)),
			)
			.ok_or_else(|| anyhow::anyhow!("the status track already exists"))?;

		Ok(Self {
			producer: moq_json::snapshot::Producer::new(track.clone(), moq_json::snapshot::Config::default()),
			track,
			last_tick: None,
			generation,
		})
	}

	/// Publish status, a no-op if unchanged since the last call.
	///
	/// Also restates the status in a fresh group when a joiner wants one. Status is published every
	/// frame, so checking here answers a joiner within a frame without a task of its own.
	pub fn publish(&mut self, status: &Status) {
		let elapsed = kio::clock::now().saturating_duration_since(kio::clock::origin().0);
		self.publish_at(status, elapsed.as_millis().try_into().unwrap_or(u64::MAX));
	}

	fn publish_at(&mut self, status: &Status, raw_ms: u64) {
		// Refresh can open a group past the last edit. Conversely, a delta advances the
		// edit timestamp without changing the group start reported by largest().
		let refresh = self.producer.poll_refresh(&kio::Waiter::noop());
		let largest = self.track.largest();
		let last_tick = self.last_tick;
		let previous = last_tick.max(largest.map(|position| position.group));
		let tick = previous.map_or(Some(raw_ms), |p| p.checked_add(1).map(|next| raw_ms.max(next)));
		if let std::task::Poll::Ready(Err(err)) = refresh {
			tracing::warn!(%err, generation = %self.generation, ?tick, ?last_tick, ?largest, "failed to refresh status");
		}
		let Some(at) = tick.and_then(|ms| moq_net::Timestamp::from_millis(ms).ok()) else {
			tracing::warn!(
				generation = %self.generation,
				raw_ms,
				?tick,
				?last_tick,
				?largest,
				"status timestamp overflow"
			);
			return;
		};
		match self.producer.update(status, at) {
			Ok(Some(_)) => self.last_tick = tick,
			Ok(None) => {}
			Err(err) => {
				tracing::warn!(%err, generation = %self.generation, ?tick, ?last_tick, ?largest, "failed to publish status")
			}
		}
	}
}

#[cfg(test)]
mod test;
