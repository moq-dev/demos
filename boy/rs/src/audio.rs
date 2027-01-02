//! Audio: stereo signed-16-bit PCM (the console's APU) -> Opus -> MoQ.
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

/// 64 kbps is reasonable for stereo 8-bit console audio (simple waveforms).
const OPUS_BITRATE: moq_net::bandwidth::Rate = moq_net::bandwidth::Rate::from_kbps(64);

pub struct AudioEncoder {
	producer: moq_audio::encode::Producer,
}

impl AudioEncoder {
	pub fn new(
		broadcast: moq_net::broadcast::Producer,
		catalog: moq_mux::catalog::Producer,
		input_sample_rate: u32,
	) -> Result<Self> {
		let mut input = moq_audio::encode::Input::new(input_sample_rate, moq_audio::Layout::Stereo);
		input.format = moq_audio::Format::S16;
		let mut options = moq_audio::encode::Options::default();
		options.track = Some("audio".to_string());
		options.config = moq_audio::encode::Config::from_input(moq_audio::encode::Codec::Opus, &input);
		options.config.bitrate = Some(OPUS_BITRATE);

		let producer = moq_audio::encode::Producer::new(&broadcast, catalog, input, &options)?;
		Ok(Self { producer })
	}

	pub fn demand(&self) -> moq_net::track::Demand {
		self.producer.demand()
	}

	/// Re-anchor the timeline so a pause gap shows up in the audio PTS.
	pub fn reanchor(&mut self) {
		self.producer.reanchor();
	}

	/// Publish a marker group marking the pause, so the gap the reanchor is about
	/// to open reads as a break rather than one very long packet.
	pub fn discontinuity(&mut self) -> Result<()> {
		self.producer.discontinuity()?;
		Ok(())
	}

	/// Push interleaved signed-16-bit stereo PCM captured at `elapsed` (since
	/// the emulator started, shared with the video clock).
	pub fn push_samples(&mut self, samples: &[i16], elapsed: Duration) -> Result<()> {
		let mut data = Vec::with_capacity(samples.len() * 2);
		for sample in samples {
			data.extend_from_slice(&sample.to_le_bytes());
		}
		let frame = moq_audio::Frame::new(
			moq_net::Timestamp::from_micros(elapsed.as_micros() as u64)?,
			Bytes::from(data),
		);
		self.producer.write(&frame)?;
		Ok(())
	}
}
