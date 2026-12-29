//! A bridge-wide startup budget shared across cameras and worker connections.

use std::sync::{Arc, OnceLock};

use anyhow::{Context, Result};
use parking_lot::Mutex;

use crate::Device;
use crate::backend::Hardware;
use crate::protocol::{Event, Rendition};

/// Concurrent encoder sessions measured at startup. Explicit zeros refuse demand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EncoderCapacity {
	pub hd: usize,
	pub sd: usize,
}

/// Without a budget the bridge accepts the entire v1 mask and sends no Status.
/// A probe uses a OnceLock so every source and worker observes one measured
/// budget. The lock is initialized before a source is exposed to the worker.
#[derive(Clone, Debug, Default)]
pub(crate) struct Admission {
	pool: Arc<OnceLock<Arc<Mutex<EncoderCapacity>>>>,
	probe: bool,
	probe_lock: Arc<Mutex<()>>,
}

/// Demand and the encoder thread each hold a reference. Parking a camera
/// or reconnecting cannot recycle a session while its encoder is draining.
#[derive(Debug)]
struct Permit {
	pool: Arc<Mutex<EncoderCapacity>>,
	hd: bool,
}

impl Drop for Permit {
	fn drop(&mut self) {
		let mut free = self.pool.lock();
		if self.hd {
			free.hd += 1;
		} else {
			free.sd += 1;
		}
	}
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Permits {
	hd: Option<Arc<Permit>>,
	sd: Option<Arc<Permit>>,
}

impl Admission {
	#[allow(dead_code, reason = "kept as the small internal constructor for stream tests")]
	pub fn new(capacity: Option<EncoderCapacity>) -> Self {
		Self::with_probe(capacity, false)
	}

	pub fn with_probe(capacity: Option<EncoderCapacity>, probe: bool) -> Self {
		let pool = Arc::new(OnceLock::new());
		if let Some(capacity) = capacity {
			let _ = pool.set(Arc::new(Mutex::new(capacity)));
		}
		Self {
			pool,
			probe,
			probe_lock: Arc::new(Mutex::new(())),
		}
	}

	pub fn limited(&self) -> bool {
		self.probe || self.pool.get().is_some()
	}

	/// Measure the hardware session budget once, before registering the first
	/// producer. Each rendition is probed independently, and every successful
	/// throwaway encoder is dropped before demand can open a live session.
	pub fn probe(&self, hardware: Hardware, device: Device) -> Result<()> {
		if !self.probe || self.pool.get().is_some() {
			return Ok(());
		}
		let _probe_lock = self.probe_lock.lock();
		if self.pool.get().is_some() {
			return Ok(());
		}
		const MAX_SESSIONS_PER_RENDITION: usize = 8;
		let count = |rendition: Rendition| -> Result<usize> {
			let mut sessions = Vec::new();
			for _ in 0..MAX_SESSIONS_PER_RENDITION {
				match hardware.probe(&rendition, device) {
					Ok(encoder) => sessions.push(encoder),
					Err(_) => break,
				}
			}
			Ok(sessions.len())
		};
		let capacity = EncoderCapacity {
			hd: count(Rendition {
				name: "hd".into(),
				width: 1280,
				height: 720,
				bitrate: 4_000_000,
				framerate: 30,
			})?,
			sd: count(Rendition {
				name: "sd".into(),
				width: 426,
				height: 240,
				bitrate: 800_000,
				framerate: 30,
			})?,
		};
		self.pool
			.set(Arc::new(Mutex::new(capacity)))
			.map_err(|_| anyhow::anyhow!("encoder capacity was initialized concurrently"))
			.context("publish encoder capacity")
	}

	/// Retain existing grants. Try HD before SD, with at most one SD
	/// reservation even when both tracks were requested. Bits follow Open.
	pub fn update(&self, id: u32, tracks: &[Rendition], permits: &mut Permits, requested: u8) -> (u8, Option<Event>) {
		let Some(pool) = self.pool.get() else {
			return (requested, None);
		};
		let bit = |name: &str| tracks.iter().position(|track| track.name == name).map_or(0, |i| 1 << i);
		let (hd, sd) = (bit("hd"), bit("sd"));
		let reserve = |grant: &mut Option<Arc<Permit>>, wanted: bool, hd: bool| {
			if !wanted {
				*grant = None;
			} else if grant.is_none() {
				let mut free = pool.lock();
				let count = if hd { &mut free.hd } else { &mut free.sd };
				if *count > 0 {
					*count -= 1;
					*grant = Some(Arc::new(Permit { pool: pool.clone(), hd }));
				}
			}
			grant.is_some()
		};

		let want_hd = requested & hd != 0;
		let use_hd = reserve(&mut permits.hd, want_hd, true);
		let want_sd = requested & sd != 0 || (want_hd && !use_hd && sd != 0);
		let use_sd = reserve(&mut permits.sd, want_sd, false);
		let mask = (hd * u8::from(use_hd)) | (sd * u8::from(use_sd));
		let message = match (want_hd && !use_hd, use_sd, requested & sd != 0) {
			(true, true, _) => "hd downgraded to sd",
			(true, false, true) => "hd and sd refused: encoder capacity exhausted",
			(true, false, false) => "hd refused: encoder capacity exhausted",
			(false, false, true) => "sd refused: encoder capacity exhausted",
			_ => "demand admitted",
		};
		(
			mask,
			Some(Event::Status {
				id,
				sd: use_sd,
				hd: use_hd,
				message: message.into(),
			}),
		)
	}
}
