//! The only timer lives inside a run of uninterrupted media demand.

use std::time::Duration;

use kio::clock;
use moq_demos_common::DemandGate;
use moq_net::track::Demand;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Track {
	#[default]
	Idle,
	Start,
	Playing,
	Stop,
}

impl Track {
	fn update(self, wanted: bool) -> Self {
		match (self.active(), wanted) {
			(false, false) => Self::Idle,
			(false, true) => Self::Start,
			(true, true) => Self::Playing,
			(true, false) => Self::Stop,
		}
	}

	pub fn active(self) -> bool {
		matches!(self, Self::Start | Self::Playing)
	}
}

/// Paces emulated frames. Frames missed in a stall are skipped, so the game and
/// its input never race to catch up.
pub struct Frames {
	interval: clock::Interval,
}

impl Frames {
	fn new(period: Duration) -> Self {
		let mut interval = clock::interval(period);
		interval.set_missed_tick_behavior(clock::MissedTickBehavior::Skip);
		Self { interval }
	}

	/// Wait for the next frame. Returns whether it is late enough that the frames
	/// after it are skipped, so the caller re-anchors audio, which is stamped by
	/// sample count, before this frame's samples land past the gap.
	pub async fn tick(&mut self) -> bool {
		let scheduled = self.interval.tick().await;
		clock::now().saturating_duration_since(scheduled) >= self.interval.period()
	}
}

pub struct Playback {
	video: Demand,
	audio: Demand,
	period: Duration,
}

impl Playback {
	pub fn new(video: Demand, audio: Demand, period: Duration) -> Self {
		Self { video, audio, period }
	}

	/// A gate ends on its first closed track. Give each rendition its own so
	/// losing an encoder still lets the other wake a parked game.
	pub async fn resume(&self) -> Option<Frames> {
		let mut video = DemandGate::new([self.video.clone()]);
		let mut audio = DemandGate::new([self.audio.clone()]);
		let ready = tokio::select! {
			v = video.wait() => v.is_ok() || audio.wait().await.is_ok(),
			a = audio.wait() => a.is_ok() || video.wait().await.is_ok(),
		};
		if !ready {
			return None;
		}
		Some(Frames::new(self.period))
	}

	pub fn update(&self, video: &mut Track, audio: &mut Track) {
		*video = video.update(self.video.wanted());
		*audio = audio.update(self.audio.wanted());
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use moq_net::{broadcast, track};

	#[tokio::test(start_paused = true)]
	async fn demand_edges_and_shutdown() {
		use Track::*;
		let broadcast = broadcast::Producer::new(Default::default());
		let v = broadcast.create_track("v", track::Info::default()).unwrap();
		let a = broadcast.create_track("a", track::Info::default()).unwrap();
		let period = Duration::from_millis(16);
		let playback = Playback::new(v.demand(), a.demand(), period);
		let parked = async || assert!(clock::timeout(period, playback.resume()).await.is_err());
		parked().await;
		let mut video = Idle;
		let mut audio = Idle;
		let mut check = |expected| {
			playback.update(&mut video, &mut audio);
			assert_eq!((video, audio), expected);
		};
		let v_sub = v.subscribe(None);
		let mut ticks = playback.resume().await.unwrap();
		ticks.tick().await;
		check((Start, Idle));
		let a_sub = a.subscribe(None);
		check((Playing, Start));
		drop(v_sub);
		check((Stop, Playing));
		check((Idle, Playing));
		let v_sub = v.subscribe(None);
		check((Start, Playing));
		drop(a_sub);
		check((Playing, Stop));
		drop(v_sub);
		check((Stop, Idle));
		parked().await;
		drop(v);
		parked().await;
		let _sub = a.subscribe(None);
		let mut resumed = playback.resume().await.unwrap();
		resumed.tick().await;
		check((Idle, Start));
		assert!(clock::timeout(period / 2, resumed.tick()).await.is_err());
		drop(a);
		assert!(playback.resume().await.is_none());
	}

	#[tokio::test(start_paused = true)]
	async fn a_stall_reports_skipped_frames_once() {
		let period = Duration::from_millis(16);
		let mut frames = Frames::new(period);
		for _ in 0..3 {
			assert!(!frames.tick().await, "on time");
		}
		tokio::time::advance(period + period / 2).await;
		assert!(!frames.tick().await, "late, with nothing skipped yet");
		assert!(!frames.tick().await, "back on schedule");
		tokio::time::advance(period * 5).await;
		assert!(frames.tick().await, "the overdue frame itself follows the gap");
		assert!(!frames.tick().await, "and only that one");
		assert!(!frames.tick().await, "still on schedule");

		// A frame counts as missed from the moment the one after it was due.
		let ms = Duration::from_millis(1);
		tokio::time::advance(period * 2 - ms).await;
		assert!(!frames.tick().await, "just short of missing one");
		assert!(!frames.tick().await, "back on schedule");
		tokio::time::advance(period * 2).await;
		assert!(frames.tick().await, "exactly one missed");
		assert!(!frames.tick().await, "back on schedule");
	}
}
