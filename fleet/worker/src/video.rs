//! One camera's broadcast: a catalog advertised before any video exists, then the bridge's
//! packets.

use anyhow::{Context, Result, ensure};
use gpu_bridge::protocol::Frame;
use gpu_bridge::{Device, Hardware, fleet_profiles};
use hang::catalog::VideoConfig;
use moq_mux::catalog::{self, Timebase};
use moq_net::{Path, Timestamp, origin, track};
use moq_video::encode::{Encoded, Publisher};

/// The catalog entry of each [`fleet_profiles`] rendition.
pub type Catalog = [VideoConfig; 2];

/// Ask the encoder what it will emit, by opening the exact sessions the bridge opens.
/// Viewers discover tracks from the catalog, and the bridge encodes nothing until one
/// subscribes, so its own Config arrives too late.
pub async fn probe(hardware: Hardware, device: Device) -> Result<Catalog> {
	let [sd, hd] = fleet_profiles();
	// One at a time, so a probe never holds two of the device's sessions.
	let sd = hardware.config(&sd, device)?.probe().await.context("probe sd")?;
	let hd = hardware.config(&hd, device)?.probe().await.context("probe hd")?;
	Ok([sd, hd])
}

struct Rendition {
	expected: VideoConfig,
	publisher: Publisher,
	/// The bridge's Config matched the catalog, so its frames are what we advertised.
	verified: bool,
	/// Publishing a run of frames that began at an IDR.
	live: bool,
	/// The newest published frame.
	newest: Option<Timestamp>,
}

pub struct Video {
	renditions: [Rendition; 2],
	catalog: catalog::Producer,
	/// Maps simulation time, which stops while parked, onto the broadcast clock. Shared by
	/// both renditions so switching keeps the timeline, and replaced whenever we park.
	timebase: Timebase,
	_route: origin::Route,
}

impl Video {
	pub fn new(publish: &origin::Producer, path: &Path, expected: &Catalog) -> Result<Self> {
		let route = publish.route(path, origin::RouteOptions::default())?;
		let mut broadcast = route.broadcast().clone();
		let catalog = catalog::Producer::new(&mut broadcast, catalog::Config::default())?;
		// Both tracks go out in the first catalog.
		let reserved = catalog.reserve();
		let priority = hang::catalog::PRIORITY.video;
		let [sd, hd] = fleet_profiles();
		let rendition = |name: &str, priority, expected: &VideoConfig| -> Result<Rendition> {
			let track = broadcast
				.create_track(name, catalog.track_info(priority))
				.context("duplicate video track")?;
			Ok(Rendition {
				expected: expected.clone(),
				publisher: Publisher::new(track, reserved.clone(), expected.clone())?,
				verified: false,
				live: false,
				newest: None,
			})
		};
		let renditions = [
			rendition(&sd.name, priority, &expected[0])?,
			rendition(&hd.name, priority - 1, &expected[1])?,
		];
		drop(reserved);
		route.announce()?;
		Ok(Self {
			renditions,
			timebase: catalog.timebase(),
			catalog,
			_route: route,
		})
	}

	pub fn demands(&self) -> [track::Demand; 2] {
		self.renditions.each_ref().map(|rendition| rendition.publisher.demand())
	}

	/// The bridge opened a new stream, which sends its own Config.
	pub fn reopen(&mut self) {
		for rendition in &mut self.renditions {
			rendition.verified = false;
		}
	}

	/// Check the parameter sets of a rendition's first IDR against the catalog.
	pub fn configure(&mut self, rendition: u8, init: &[u8]) -> Result<()> {
		let rendition = self.rendition(rendition)?;
		let mut actual = moq_mux::codec::h264::config(init).context("parse the bridge's parameter sets")?;
		// The probe fills these from the encoder's settings, not from the bitstream.
		actual.bitrate = rendition.expected.bitrate;
		actual.framerate = rendition.expected.framerate;
		actual.reorder = rendition.expected.reorder;
		actual.delay = rendition.expected.delay;
		ensure!(
			actual == rendition.expected,
			"the bridge encodes {actual:?}, but the catalog advertises {:?}",
			rendition.expected
		);
		rendition.verified = true;
		Ok(())
	}

	pub fn publish(&mut self, frame: Frame) -> Result<()> {
		let timestamp = Timestamp::from_micros(frame.timestamp_us)?;
		let timebase = self.timebase.clone();
		let rendition = self.rendition(frame.rendition)?;
		ensure!(rendition.verified, "the bridge sent a frame before its config");
		// A straggler from before the last stop has nothing to refer to.
		if !rendition.live && !frame.keyframe {
			return Ok(());
		}
		let timestamp = timebase.shift(timestamp)?;
		// A new timebase starts at the frame's arrival, which a burst before parking can
		// have run past. A track cannot go back, so wait for an IDR that is ahead.
		if !rendition.live && rendition.newest.is_some_and(|newest| timestamp <= newest) {
			return Ok(());
		}
		rendition.live = true;
		rendition.newest = Some(timestamp);
		let encoded = Encoded::new(timestamp, frame.payload, frame.keyframe);
		rendition.publisher.publish(&encoded)?;
		Ok(())
	}

	/// End every run outside `running`, so a viewer never mistakes its last group for live
	/// video.
	pub fn stop(&mut self, running: u8) -> Result<()> {
		for (index, rendition) in self.renditions.iter_mut().enumerate() {
			if running & (1 << index) == 0 && std::mem::take(&mut rendition.live) {
				rendition.publisher.discontinuity()?;
			}
		}
		Ok(())
	}

	/// The simulation's clock is about to stop, so place it afresh once frames resume.
	pub fn park(&mut self) -> Result<()> {
		self.stop(0)?;
		self.timebase = self.catalog.timebase();
		Ok(())
	}

	fn rendition(&mut self, index: u8) -> Result<&mut Rendition> {
		self.renditions
			.get_mut(usize::from(index))
			.with_context(|| format!("the bridge named rendition {index}"))
	}
}
