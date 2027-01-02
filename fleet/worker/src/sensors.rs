//! Independent tracks on one per-agent broadcast, sharing the camera's timebase.
use std::time::Duration;

use anyhow::{Context, Result, bail, ensure};
use moq_mux::catalog::{self, Timebase};
use moq_net::{Path, Timescale, Timestamp, frame, origin, track};

use crate::sim::{AgentPose, Command};

#[derive(Default)]
pub struct Sensors {
	_route: Option<origin::Route>,
	pub lidar: Option<Sensor>,
	pub overlay: Option<Sensor>,
}

impl Sensors {
	pub fn new(publish: &origin::Producer, agent: &AgentPose, catalog: &mut Option<catalog::Producer>) -> Result<Self> {
		let mut sensors = Self::default();
		if agent.sensors.is_empty() {
			return Ok(sensors);
		}
		let route = publish.route(
			Path::new(&format!("fleet/{}/sensors", agent.id))?,
			origin::RouteOptions::default(),
		)?;
		let mut broadcast = route.broadcast().clone();
		if catalog.is_none() {
			*catalog = Some(catalog::Producer::new(&mut broadcast, catalog::Config::default())?);
		}
		for name in &agent.sensors {
			let info = track::Info::default()
				.with_timescale(Timescale::MICRO)
				.with_max_age(Duration::from_millis(250));
			let (slot, id, info) = match name.as_str() {
				"lidar" => (&mut sensors.lidar, "lidar", info),
				"overlay" => (
					&mut sensors.overlay,
					"overlay",
					info.with_compression(track::Compression::Deflate),
				),
				_ => bail!("unknown sensor {name}"),
			};
			let track = broadcast.create_track(id, info).context("duplicate sensor track")?;
			*slot = Some(Sensor {
				id,
				demand: track.demand(),
				track,
				active: false,
				newest: None,
			});
		}
		route.announce()?;
		sensors._route = Some(route);
		Ok(sensors)
	}

	pub fn iter(&self) -> impl Iterator<Item = &Sensor> {
		self.lidar.iter().chain(&self.overlay)
	}

	pub fn demands(&mut self) -> impl Iterator<Item = &mut track::Demand> {
		self.lidar.iter_mut().chain(&mut self.overlay).map(|s| &mut s.demand)
	}

	/// The simulator outbox coalesces by agent, so always replace both bits together.
	pub fn update(&mut self, id: &str, awake: bool) -> Option<Command> {
		let mut changed = false;
		for sensor in self.lidar.iter_mut().chain(&mut self.overlay) {
			let active = awake && sensor.demand.wanted();
			changed |= active != sensor.active;
			sensor.active = active;
		}
		changed.then(|| Command::SensorDemand {
			agent: id.to_owned(),
			lidar: self.lidar.as_ref().is_some_and(|s| s.active),
			overlay: self.overlay.as_ref().is_some_and(|s| s.active),
		})
	}
}

pub struct Sensor {
	pub id: &'static str,
	pub demand: track::Demand,
	pub active: bool,
	track: track::Producer,
	newest: Option<Timestamp>,
}

impl Sensor {
	pub fn publish(
		&mut self,
		timebase: &Timebase,
		capture: Timestamp,
		encode: impl FnOnce(u64) -> Result<Option<Vec<u8>>>,
	) -> Result<()> {
		if !self.active || !self.demand.wanted() {
			return Ok(());
		}
		let timestamp = timebase.shift(capture)?;
		if self.newest.is_some_and(|last| timestamp <= last) {
			return Ok(());
		}
		let micros = u64::try_from(timestamp.as_micros()?)?;
		ensure!(micros < 1 << 53, "unsafe sensor timestamp");
		let Some(payload) = encode(micros)? else {
			return Ok(());
		};
		self.track.write_frame(frame::Frame::new(timestamp, payload))?;
		self.newest = Some(timestamp);
		Ok(())
	}
}
