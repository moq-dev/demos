//! Video encoding pipeline: planar I420 framebuffer -> H.264 -> MoQ, via `moq-video`.
//!
//! `moq_video::encode::Producer` already runs OpenH264 on its own dedicated
//! `"moq-video-encode"` OS thread (`Sink`), so this module drives it from a
//! lightweight Tokio task instead of spawning a second OS thread. Frames arrive
//! on a bounded `mpsc(4)` channel; if the encoder falls behind, frames are
//! dropped before pixel conversion to keep latency low, while discontinuities
//! wait in order behind accepted frames.

use kio::clock::Instant;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use tokio::sync::mpsc::error::TrySendError;

use crate::emulator::{Core, VIDEO_COLOR};
use crate::playback::Track;

/// Bounded queue depth between the emulator loop and the encoder task.
const QUEUE_CAPACITY: usize = 4;

/// Pixel-art bitrate ceiling in bits per pixel per second (~922 kbps for GB 160x144,
/// ~2.46 Mbps for NES 256x240). Combined with `Qp::with_min(12)`, calm screens drop to
/// single-digit kbps while dense 60 Hz scrolling pixel art stays sharp (~38 dB Y-PSNR).
const PIXEL_ART_BPS_PER_PIXEL: u64 = 40;

/// Handle to the video encoding task.
///
/// Frames are submitted via `try_frame_with()` (non-blocking, drops before converting if full).
pub struct VideoEncoder {
	tx: tokio::sync::mpsc::Sender<EncoderMsg>,
	/// Watch-only handle to the video track, for monitoring used/unused.
	pub demand: moq_net::track::Demand,
	force_keyframe: bool,
	/// Latest encode duration in microseconds.
	encode_duration: Arc<AtomicU64>,
}

enum EncoderMsg {
	Frame {
		keyframe: bool,
		frame: moq_video::Frame,
	},
	/// Publish the pause marker. Goes down the same channel as the frames so it lands
	/// after the last one encoded, not racing ahead of it.
	Discontinuity,
}

/// Build the OpenH264 encoder configuration tuned for crisp pixel-art consoles.
pub fn encoder_config(size: moq_video::Size, framerate: u32) -> moq_video::encode::Config {
	// Force the openh264 software encoder, since hardware encoders can reject resolutions as
	// tiny as a Game Boy's 160x144.
	let mut config = moq_video::encode::Config::new(
		size.width,
		size.height,
		moq_video::FrameRate::new(framerate, 1).unwrap(),
	);
	config.backend = moq_video::encode::Backend::Software;
	config.color = Some(VIDEO_COLOR);
	config.frame_drops = moq_video::encode::FrameDrops::Never;
	config.qp = moq_video::encode::Qp::default().with_min(12);
	config.bitrate = Some(moq_net::bandwidth::Rate::from_bps(
		size.pixels() * PIXEL_ART_BPS_PER_PIXEL,
	));
	config
}

impl VideoEncoder {
	/// Publish the catalog rendition, then spawn the encoder task. The returned
	/// handle feeds it frames; the emulator never blocks on it.
	///
	/// The frames are at `core`'s native resolution.
	pub async fn spawn(
		broadcast: moq_net::broadcast::Producer,
		catalog: moq_mux::catalog::Producer,
		core: &dyn Core,
	) -> Self {
		let (tx, rx) = tokio::sync::mpsc::channel(QUEUE_CAPACITY);

		let size = moq_video::Size::new(core.width(), core.height());
		// Rounded: the encoder's time base and the framerate the catalog advertises.
		let framerate = (1.0 / core.frame_duration().as_secs_f64()).round() as u32;
		let config = encoder_config(size, framerate);

		// The rendition is probed before the emulator has run a frame, so a viewer can discover
		// (and unpause) a moq-boy that has published nothing.
		let options = moq_video::encode::Options::new(config);
		let producer = moq_video::encode::Producer::new(&broadcast, catalog, options)
			.await
			.expect("failed to open the H.264 encoder");
		let demand = producer.demand();

		let encode_duration = Arc::new(AtomicU64::new(0));
		let ed = encode_duration.clone();
		// `moq_video::encode::Producer` already drives OpenH264 on `Sink`'s dedicated OS
		// thread, so a Tokio task suffices here without an extra OS thread hop.
		tokio::spawn(encoder_task(rx, producer, ed));

		Self {
			tx,
			demand,
			force_keyframe: false,
			encode_duration,
		}
	}

	/// Reserve a slot in the bounded queue and convert+send a frame only if space is available.
	///
	/// Non-blocking: drops the frame without running `make` if the channel is full (capacity=4)
	/// to keep latency low and avoid wasted pixel conversion under backpressure.
	pub fn try_frame_with(
		&mut self,
		ts: hang::container::Timestamp,
		make: impl FnOnce() -> anyhow::Result<moq_video::I420>,
	) {
		let permit = match self.tx.try_reserve() {
			Ok(permit) => permit,
			Err(TrySendError::Full(())) => {
				tracing::warn!("video frame dropped: encoder backpressure");
				return;
			}
			Err(TrySendError::Closed(())) => return,
		};
		let i420 = match make() {
			Ok(i420) => i420,
			Err(e) => {
				tracing::error!(error = %e, "I420 conversion error");
				return;
			}
		};
		// Attach the cut to the first accepted frame *after* the marker.
		permit.send(EncoderMsg::Frame {
			frame: moq_video::Frame::new(ts, moq_video::Surface::I420(i420)),
			keyframe: self.force_keyframe,
		});
		self.force_keyframe = false;
	}

	pub async fn transition(&mut self, video: Track) {
		match video {
			Track::Stop => self.discontinuity().await,
			Track::Start => self.force_keyframe(),
			_ => {}
		}
	}

	/// Publish a marker group marking a pause, so the PTS jump on resume reads as a break
	/// rather than one very long frame, and a viewer arriving mid-pause isn't served the
	/// pre-pause group as if it were live. The encoder closes until the next frame, so a
	/// paused emulator holds none.
	///
	/// Waits rather than dropping on a full channel: a dropped frame costs one frame, a
	/// dropped marker silently reinstates the bug it exists to prevent.
	async fn discontinuity(&self) {
		if self.tx.send(EncoderMsg::Discontinuity).await.is_err() {
			tracing::warn!("video discontinuity dropped: encoder gone");
		}
	}

	/// Force the next encoded frame to be a keyframe (I-frame).
	/// Used on resume after pause so new viewers can start decoding.
	fn force_keyframe(&mut self) {
		self.force_keyframe = true;
	}

	/// Latest per-frame encode duration.
	pub fn encode_duration(&self) -> Duration {
		Duration::from_micros(self.encode_duration.load(Ordering::Relaxed))
	}
}

/// Drive `moq_video::encode::Producer` asynchronously on the Tokio runtime; the underlying
/// `Sink` owns the single OS thread that runs OpenH264.
async fn encoder_task(
	mut rx: tokio::sync::mpsc::Receiver<EncoderMsg>,
	mut producer: moq_video::encode::Producer,
	encode_duration: Arc<AtomicU64>,
) {
	while let Some(msg) = rx.recv().await {
		let (frame, keyframe) = match msg {
			EncoderMsg::Frame { frame, keyframe } => (frame, keyframe),
			EncoderMsg::Discontinuity => {
				// Marked even when the drain fails, which only loses the last frames.
				if let Err(e) = producer.discontinuity().await {
					tracing::warn!(error = %e, "failed to drain the video encoder at the discontinuity");
				}
				continue;
			}
		};

		// Asked for before encoding: the encoder holds the request until a frame actually
		// arrives. A refusal is terminal: only a backend that cannot cut at all gives one,
		// and this never selects one.
		if keyframe && let Err(e) = producer.cut().await {
			tracing::error!(error = %e, "H.264 encoder cannot cut a group; stopping encoder");
			return;
		}
		let start = Instant::now();
		// A frame of the configured size only fails to encode or publish once the codec or the
		// track is gone, which is terminal: stop rather than flooding logs every frame.
		if let Err(e) = producer.write(frame).await {
			tracing::error!(error = %e, "video encode failed; stopping encoder");
			// Returning drops the track unfinished.
			return;
		}
		encode_duration.store(start.elapsed().as_micros() as u64, Ordering::Relaxed);
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use std::sync::atomic::AtomicUsize;

	fn dummy_i420() -> moq_video::I420 {
		let size = moq_video::Size::new(16, 16);
		moq_video::I420::new(size, vec![0x80; moq_video::I420::len(size).unwrap()])
			.unwrap()
			.with_color(VIDEO_COLOR)
	}

	#[tokio::test]
	async fn a_queued_frame_cannot_steal_the_resume_keyframe() {
		let broadcast = moq_net::broadcast::Producer::new(Default::default());
		let track = broadcast.create_track("video", None).unwrap();
		let (tx, mut rx) = tokio::sync::mpsc::channel(2);
		let mut encoder = VideoEncoder {
			tx,
			demand: track.demand(),
			force_keyframe: false,
			encode_duration: Default::default(),
		};
		let converted = AtomicUsize::new(0);
		let frame = |encoder: &mut VideoEncoder| {
			encoder.try_frame_with(hang::container::Timestamp::from_micros(1).unwrap(), || {
				converted.fetch_add(1, Ordering::Relaxed);
				Ok(dummy_i420())
			});
		};
		frame(&mut encoder);
		encoder.transition(Track::Stop).await;
		encoder.transition(Track::Start).await;
		frame(&mut encoder); // Full queue. Keep the request and skip conversion.
		assert_eq!(converted.load(Ordering::Relaxed), 1);
		assert!(matches!(rx.try_recv(), Ok(EncoderMsg::Frame { keyframe: false, .. })));
		frame(&mut encoder);
		assert!(matches!(rx.try_recv(), Ok(EncoderMsg::Discontinuity)));
		frame(&mut encoder);
		assert!(matches!(rx.try_recv(), Ok(EncoderMsg::Frame { keyframe: true, .. })));
		assert!(matches!(rx.try_recv(), Ok(EncoderMsg::Frame { keyframe: false, .. })));
		assert_eq!(converted.load(Ordering::Relaxed), 3);
	}

	/// Under sustained backpressure on the bounded `mpsc(4)` queue, excess frames are
	/// dropped without blocking or converting, discontinuities wait behind all previously
	/// accepted frames without reordering, and every first frame accepted after `Track::Start`
	/// carries `keyframe == true`.
	#[tokio::test]
	async fn bounded_mpsc4_backpressure_and_discontinuity_ordering_under_stress() {
		let broadcast = moq_net::broadcast::Producer::new(Default::default());
		let track = broadcast.create_track("video", None).unwrap();
		let (tx, mut rx) = tokio::sync::mpsc::channel(QUEUE_CAPACITY);
		let mut encoder = VideoEncoder {
			tx,
			demand: track.demand(),
			force_keyframe: false,
			encode_duration: Default::default(),
		};

		let converted = Arc::new(AtomicUsize::new(0));
		let consumer = tokio::spawn(async move {
			let mut events = Vec::new();
			while let Some(msg) = rx.recv().await {
				// Simulate an encoder slower than the bursty producer.
				tokio::task::yield_now().await;
				match msg {
					EncoderMsg::Frame { frame, keyframe } => {
						events.push(Ok((frame.timestamp.as_micros().unwrap() as u64, keyframe)));
					}
					EncoderMsg::Discontinuity => events.push(Err(())),
				}
			}
			events
		});

		let mut ts = 1u64;
		let mut attempted = 0usize;
		let mut pauses = 0usize;
		for cycle in 0..40 {
			encoder.transition(Track::Start).await;
			// Burst 16 frames per cycle (> QUEUE_CAPACITY) so backpressure triggers every cycle.
			for _ in 0..16 {
				attempted += 1;
				let count = converted.clone();
				encoder.try_frame_with(hang::container::Timestamp::from_micros(ts).unwrap(), move || {
					count.fetch_add(1, Ordering::Relaxed);
					Ok(dummy_i420())
				});
				ts += 16_667;
			}
			// Every cycle ends with a blocking discontinuity that must land after accepted frames.
			encoder.transition(Track::Stop).await;
			pauses += 1;
			if cycle % 5 == 0 {
				tokio::task::yield_now().await;
			}
		}
		drop(encoder);

		let events = consumer.await.unwrap();
		let accepted = converted.load(Ordering::Relaxed);
		assert!(
			accepted > 0 && accepted < attempted,
			"expected partial backpressure drops ({accepted}/{attempted})"
		);

		let mut seen_discontinuities = 0usize;
		let mut last_ts = 0u64;
		let mut expect_keyframe = true;
		let mut frames_received = 0usize;
		for event in events {
			match event {
				Ok((frame_ts, keyframe)) => {
					frames_received += 1;
					assert!(frame_ts > last_ts, "timestamps reordered: {frame_ts} <= {last_ts}");
					last_ts = frame_ts;
					assert_eq!(
						keyframe, expect_keyframe,
						"unexpected keyframe flag at ts={frame_ts} (expected {expect_keyframe})"
					);
					expect_keyframe = false;
				}
				Err(()) => {
					seen_discontinuities += 1;
					expect_keyframe = true;
				}
			}
		}
		assert_eq!(frames_received, accepted);
		assert_eq!(seen_discontinuities, pauses);
	}
}
