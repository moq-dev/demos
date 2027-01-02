//! Cumulative performance stats since last emulator reset.
//!
//! Tracks how much wall-clock time is spent on emulation, video encoding,
//! and audio encoding. Published to viewers via the status track.

use kio::clock::Instant;
use serde::Serialize;

/// kio instants are u64 nanoseconds, including the offset at runtime startup.
pub fn nanos(at: Instant) -> u64 {
	(at - Instant::ZERO).as_nanos() as u64
}

pub struct Stats(boy_core::Stats);

impl Default for Stats {
	fn default() -> Self {
		Self::new()
	}
}

impl Stats {
	pub fn new() -> Self {
		Self(boy_core::Stats::new(nanos(Instant::now())))
	}

	pub fn tick(&mut self, video_active: bool, audio_active: bool) {
		self.0.frame(nanos(Instant::now()), video_active, audio_active);
	}

	pub fn reset_tick(&mut self) {
		self.0.resume(nanos(Instant::now()));
	}

	pub fn report(&self) -> StatsReport {
		let report = self.0.report(nanos(Instant::now()));
		StatsReport {
			video_secs: report.video_secs,
			audio_secs: report.audio_secs,
			emulation_secs: report.emulation_secs,
			wall_secs: report.wall_secs,
		}
	}
}

/// Serializable stats snapshot sent to viewers.
#[derive(Serialize, PartialEq, Eq)]
pub struct StatsReport {
	pub video_secs: u64,
	pub audio_secs: u64,
	pub emulation_secs: u64,
	pub wall_secs: u64,
}

#[cfg(test)]
mod tests {
	use std::time::Duration;

	#[test]
	fn pauses_count_only_toward_wall_time_and_track_totals_round_like_duration() {
		let mut stats = boy_core::Stats::new(0);
		stats.frame(499_999_999, true, false);
		stats.resume(2_499_999_999);
		stats.frame(2_999_999_999, false, true);
		let report = stats.report(2_999_999_999);
		assert_eq!(
			(
				report.emulation_secs,
				report.video_secs,
				report.audio_secs,
				report.wall_secs
			),
			(1, 0, 1, 3)
		);

		for ns in [0, 500_000_000, 1_500_000_000, u64::MAX - 1, u64::MAX] {
			let mut stats = boy_core::Stats::new(0);
			stats.frame(ns, true, true);
			let report = stats.report(ns);
			let expected = Duration::from_nanos(ns).as_secs_f64().round() as u64;
			assert_eq!(report.wall_secs, expected);
			assert_eq!(report.emulation_secs, expected);
			assert_eq!(report.video_secs, expected);
			assert_eq!(report.audio_secs, expected);
		}
	}
}
