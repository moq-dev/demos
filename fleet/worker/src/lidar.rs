//! Bounded little-endian LiDAR transport. Only the payload crosses MoQ.
use std::path::Path as Socket;
use std::time::Duration;

use anyhow::{Context, Result, ensure};
use moq_mux::catalog::{self, Timebase};
use moq_net::{Path, Timescale, Timestamp, frame, origin, track};
use tokio::{
	io::{AsyncRead, AsyncReadExt},
	net::UnixStream,
};

const HEADER: usize = 84;
const STRIDE: usize = 10;
const MAX: usize = HEADER + 1536 * STRIDE;

pub struct Scan {
	pub index: usize,
	payload: Vec<u8>,
	capture: Timestamp,
}

/// Validate before allocating point storage or publishing a simulator frame.
pub fn validate(payload: &[u8]) -> Result<u64> {
	ensure!((HEADER..=MAX).contains(&payload.len()), "invalid lidar length");
	ensure!(payload[..2] == [1, 0], "unsupported lidar format");
	let capture = u64::from_le_bytes(payload[2..10].try_into()?);
	ensure!(capture < 1 << 53, "unsafe lidar timestamp");
	let count = u16::from_le_bytes(payload[82..84].try_into()?);
	ensure!(
		payload.len() == HEADER + usize::from(count) * STRIDE,
		"invalid point count"
	);
	let mut values = [0.; 18];
	for (value, chunk) in values.iter_mut().zip(payload[10..82].as_chunks::<4>().0) {
		*value = f32::from_le_bytes(*chunk);
		ensure!(value.abs() <= 1000., "invalid lidar coordinate");
	}
	let norm = values[7..11].iter().map(|v| v * v).sum::<f32>();
	ensure!(
		(0.99..=1.01).contains(&norm) && values[11] > 0. && values[11] < 180.,
		"invalid camera"
	);
	ensure!((12..15).all(|i| values[i] < values[i + 3]), "invalid bounds");
	ensure!(
		payload[HEADER..]
			.as_chunks::<STRIDE>()
			.0
			.iter()
			.all(|point| point[8] <= 2),
		"invalid surface"
	);
	Ok(capture)
}

async fn read(reader: &mut (impl AsyncRead + Unpin)) -> Result<Scan> {
	let index = usize::from(reader.read_u16_le().await?);
	let length = reader.read_u32_le().await? as usize;
	ensure!(
		index < 24 && (HEADER..=MAX).contains(&length),
		"invalid sensor envelope"
	);
	let mut payload = vec![0; length];
	reader.read_exact(&mut payload).await?;
	let capture = Timestamp::from_micros(validate(&payload)?)?;
	Ok(Scan {
		index,
		payload,
		capture,
	})
}

/// Keep a partial read alive across select branches.
pub async fn connect(path: &Socket) -> Result<tokio::sync::mpsc::Receiver<Result<Scan>>> {
	let mut socket = UnixStream::connect(path)
		.await
		.with_context(|| format!("connect to {}", path.display()))?;
	let (tx, rx) = tokio::sync::mpsc::channel(2);
	tokio::spawn(async move {
		loop {
			let scan = tokio::select! {
				() = tx.closed() => return,
				scan = read(&mut socket) => scan,
			};
			let failed = scan.is_err();
			if tx.send(scan).await.is_err() || failed {
				return;
			}
		}
	});
	Ok(rx)
}

pub struct Lidar {
	_route: origin::Route,
	track: track::Producer,
	pub demand: track::Demand,
	pub active: bool,
	newest: Option<Timestamp>,
}

impl Lidar {
	pub fn new(publish: &origin::Producer, id: &str, catalog: &mut Option<catalog::Producer>) -> Result<Self> {
		let route = publish.route(
			Path::new(&format!("fleet/{id}/sensors"))?,
			origin::RouteOptions::default(),
		)?;
		let mut broadcast = route.broadcast().clone();
		if catalog.is_none() {
			*catalog = Some(catalog::Producer::new(&mut broadcast, catalog::Config::default())?);
		}
		let info = track::Info::default()
			.with_timescale(Timescale::MICRO)
			.with_max_age(Duration::from_millis(250));
		let track = broadcast.create_track("lidar", info).context("duplicate lidar track")?;
		route.announce()?;
		Ok(Self {
			_route: route,
			demand: track.demand(),
			track,
			active: false,
			newest: None,
		})
	}

	pub fn publish(&mut self, mut scan: Scan, timebase: &Timebase) -> Result<()> {
		if !self.active || !self.demand.wanted() {
			return Ok(());
		}
		let timestamp = timebase.shift(scan.capture)?;
		if self.newest.is_some_and(|last| timestamp <= last) {
			return Ok(());
		}
		self.newest = Some(timestamp);
		let micros = u64::try_from(timestamp.as_micros()?)?;
		scan.payload[2..10].copy_from_slice(&micros.to_le_bytes());
		self.track.write_frame(frame::Frame::new(timestamp, scan.payload))?;
		Ok(())
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use proptest::prelude::*;

	fn vectors() -> serde_json::Value {
		serde_json::from_str(include_str!("../../fixtures/lidar.json")).unwrap()
	}

	#[tokio::test]
	async fn envelope_and_payload() {
		let fixture = vectors();
		let bytes = hex::decode(fixture["valid"].as_str().unwrap()).unwrap();
		let scan = read(&mut bytes.as_slice()).await.unwrap();
		assert_eq!((scan.index, scan.capture.as_micros().unwrap()), (0, 33999));
		for (reason, value) in fixture["hostile"].as_object().unwrap() {
			let bytes = hex::decode(value.as_str().unwrap()).unwrap();
			assert!(read(&mut bytes.as_slice()).await.is_err(), "{reason}");
		}
	}

	proptest! {
		#![proptest_config(crate::proptest_config())]
		#[test]
		fn mutated_scans_are_bounded(edits in prop::collection::vec((6..100usize, any::<u8>()),1..8)) {
			let mut bytes = hex::decode(vectors()["valid"].as_str().unwrap()).unwrap();
			for (offset,value) in edits {bytes[offset]=value;}
			if let Ok(time) = validate(&bytes[6..]) {
				prop_assert!(time < 1<<53);
				prop_assert_eq!(&bytes[88..90], &[1,0]);
			}
		}
	}
}
