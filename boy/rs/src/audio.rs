//! Audio: native `f32` PCM (the console's APU) -> Opus -> MoQ.
//!
//! A thin wrapper over [`moq_audio::encode::Producer`] using its default
//! [`moq_audio::encode::Clock::Samples`]: it resamples from the console's
//! declared APU rate to 48 kHz when they differ, encodes Opus, and advances
//! PTS by emitted sample count from an anchor rather than dynamically
//! resampling to the host clock. `push_samples` passes the shared emulator
//! clock as that anchor on start and after `reanchor` (pause/resume or a
//! stalled tick), so A/V sync depends on declaring each core's true output
//! rate and pacing frames accurately.

use std::time::Duration;

use anyhow::Result;
use bytes::Bytes;

/// 64 kbps is transparent for stereo 8-bit console audio; 48 kbps suffices for mono (NES).
const OPUS_BITRATE_STEREO: moq_net::bandwidth::Rate = moq_net::bandwidth::Rate::from_kbps(64);
const OPUS_BITRATE_MONO: moq_net::bandwidth::Rate = moq_net::bandwidth::Rate::from_kbps(48);

pub struct AudioEncoder {
	producer: Option<moq_audio::encode::Producer>,
	demand: moq_net::track::Demand,
}

impl AudioEncoder {
	pub fn new(
		broadcast: moq_net::broadcast::Producer,
		catalog: moq_mux::catalog::Producer,
		input_sample_rate: u32,
		layout: moq_audio::Layout,
	) -> Result<Self> {
		// Native interleaved `f32` avoids integer quantization and passes owned PCM bytes
		// straight into `moq_audio::Frame`; `moq-audio 0.22.11`'s `Producer::write` still
		// retains one internal `Vec<f32>` copy before Opus framing.
		let input = moq_audio::encode::Input::new(input_sample_rate, layout);
		let mut options = moq_audio::encode::Options::default();
		options.track = Some("audio".to_string());
		options.config = moq_audio::encode::Config::from_input(moq_audio::encode::Codec::Opus, &input);
		options.config.bitrate = Some(match layout {
			moq_audio::Layout::Mono => OPUS_BITRATE_MONO,
			_ => OPUS_BITRATE_STEREO,
		});

		let producer = moq_audio::encode::Producer::new(&broadcast, catalog, input, &options)?;
		let demand = producer.demand();
		Ok(Self {
			producer: Some(producer),
			demand,
		})
	}

	pub fn demand(&self) -> moq_net::track::Demand {
		self.demand.clone()
	}

	/// Re-anchor the timeline so a pause gap shows up in the audio PTS.
	pub fn reanchor(&mut self) {
		if let Some(producer) = &mut self.producer {
			producer.reanchor();
		}
	}

	/// Publish a marker group marking the pause, so the gap the reanchor is about
	/// to open reads as a break rather than one very long packet.
	///
	/// Drops the track on failure so a broken audio encoder stops rather than failing forever.
	pub fn discontinuity(&mut self) -> Result<()> {
		let Some(producer) = &mut self.producer else {
			return Ok(());
		};
		let res = producer.discontinuity();
		if res.is_err() {
			self.producer = None;
		}
		res?;
		Ok(())
	}

	/// Push owned little-endian interleaved `f32` PCM bytes captured at `elapsed`
	/// (since the emulator started, shared with the video clock).
	///
	/// Drops the track on failure so a broken audio encoder stops rather than failing at 60 Hz.
	pub fn push_pcm(&mut self, data: Bytes, elapsed: Duration) -> Result<()> {
		let Some(producer) = &mut self.producer else {
			return Ok(());
		};
		let res = (|| -> Result<()> {
			let frame = moq_audio::Frame::new(moq_net::Timestamp::from_micros(elapsed.as_micros() as u64)?, data);
			producer.write(&frame)?;
			Ok(())
		})();
		if res.is_err() {
			self.producer = None;
		}
		res
	}

	/// Convenience wrapper for tests that have an `f32` slice on hand.
	#[cfg(test)]
	pub fn push_samples(&mut self, samples: &[f32], elapsed: Duration) -> Result<()> {
		let mut data = Vec::with_capacity(std::mem::size_of_val(samples));
		for &sample in samples {
			data.extend_from_slice(&sample.to_le_bytes());
		}
		self.push_pcm(Bytes::from(data), elapsed)
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::playback::{Playback, Track};
	use moq_demos_common::DemandGate;

	#[tokio::test]
	async fn terminal_encode_failure_stops_track_and_silences_further_writes() {
		let mut broadcast = moq_net::broadcast::Producer::new(Default::default());
		let catalog = moq_mux::catalog::Producer::new(&mut broadcast, moq_mux::catalog::Config::default()).unwrap();
		let mut encoder = AudioEncoder::new(broadcast.clone(), catalog, 44_100, moq_audio::Layout::Stereo).unwrap();
		let demand = encoder.demand();
		let _sub = broadcast
			.consume()
			.track("audio")
			.unwrap()
			.subscribe(None)
			.await
			.unwrap();
		assert!(demand.wanted());

		let frame = vec![0.0f32; 739 * 2];
		encoder.push_samples(&frame, Duration::from_millis(16)).unwrap();
		assert!(demand.wanted());

		// An unaligned stereo sample slice triggers a terminal write error, which drops the track.
		assert!(encoder.push_samples(&[0.0f32; 1], Duration::from_millis(33)).is_err());
		assert!(!demand.wanted());
		assert!(DemandGate::new([demand]).wait().await.is_err());

		// Subsequent 60 Hz writes and pause hooks stay silent no-ops instead of failing forever.
		for tick in 0..60 {
			encoder
				.push_samples(&[0.0f32; 1], Duration::from_millis(50 + tick * 16))
				.unwrap();
		}
		encoder.reanchor();
		encoder.discontinuity().unwrap();
	}

	#[tokio::test]
	async fn failed_audio_encoder_stops_only_audio_while_video_keeps_playing() {
		let mut broadcast = moq_net::broadcast::Producer::new(Default::default());
		let catalog = moq_mux::catalog::Producer::new(&mut broadcast, moq_mux::catalog::Config::default()).unwrap();
		let video_track = broadcast
			.create_track("video", moq_net::track::Info::default())
			.unwrap();
		let mut audio_encoder =
			AudioEncoder::new(broadcast.clone(), catalog, 44_100, moq_audio::Layout::Stereo).unwrap();
		let playback = Playback::new(video_track.demand(), audio_encoder.demand(), Duration::from_millis(16));

		let _v_sub = video_track.subscribe(None);
		let _a_sub = broadcast
			.consume()
			.track("audio")
			.unwrap()
			.subscribe(None)
			.await
			.unwrap();
		let (mut video, mut audio) = (Track::Idle, Track::Idle);
		playback.update(&mut video, &mut audio);
		assert_eq!((video, audio), (Track::Start, Track::Start));
		playback.update(&mut video, &mut audio);
		assert_eq!((video, audio), (Track::Playing, Track::Playing));

		assert!(
			audio_encoder
				.push_samples(&[0.0f32; 1], Duration::from_millis(16))
				.is_err()
		);
		playback.update(&mut video, &mut audio);
		assert_eq!((video, audio), (Track::Playing, Track::Stop));
		audio_encoder.discontinuity().unwrap();
		playback.update(&mut video, &mut audio);
		assert_eq!((video, audio), (Track::Playing, Track::Idle));
	}
}
