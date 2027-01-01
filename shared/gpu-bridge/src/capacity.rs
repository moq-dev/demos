//! A bridge-wide startup budget shared across cameras and worker connections.

use std::sync::Arc;

use anyhow::{Context, Result, ensure};
use parking_lot::Mutex;

use crate::protocol::{Event, Rendition};
use crate::{Device, Hardware};

/// Concurrent encoder sessions. Explicit zeros refuse demand.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EncoderCapacity {
	pub hd: usize,
	pub sd: usize,
}

/// How many encoders one bridge may run. A limited bridge is only for workers that
/// understand Fleet's Status event. Its streams use track names "hd" and "sd" and demand
/// before waiting for config.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Capacity {
	#[default]
	Unlimited,
	Limited(EncoderCapacity),
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Admission {
	pool: Option<Arc<Pool>>,
}

#[derive(Debug)]
struct Pool {
	limits: EncoderCapacity,
	free: Mutex<EncoderCapacity>,
	output: std::sync::Weak<crate::server::Output>,
	device: std::sync::OnceLock<Device>,
	catalog: Mutex<Option<bytes::Bytes>>,
}

/// Demand and the encoder thread each hold a reference. Parking a camera
/// or reconnecting cannot recycle a session while its encoder is draining.
#[derive(Debug)]
struct Permit {
	pool: Arc<Pool>,
	hd: bool,
}

impl Drop for Permit {
	fn drop(&mut self) {
		let mut free = self.pool.free.lock();
		if self.hd {
			free.hd += 1;
		} else {
			free.sd += 1;
		}
		drop(free);
		if let Some(output) = self.pool.output.upgrade() {
			output.available();
		}
	}
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Permits {
	hd: Option<Arc<Permit>>,
	sd: Option<Arc<Permit>>,
}

impl Admission {
	#[cfg(test)]
	pub fn new(capacity: Capacity) -> Self {
		Self::with_output(capacity, Default::default())
	}

	pub fn with_output(capacity: Capacity, output: std::sync::Weak<crate::server::Output>) -> Self {
		let Capacity::Limited(limits) = capacity else {
			return Self::default();
		};
		Self {
			pool: Some(Arc::new(Pool {
				limits,
				free: Mutex::new(limits),
				output,
				device: Default::default(),
				catalog: Default::default(),
			})),
		}
	}

	pub fn register(&self, device: Device) -> Result<()> {
		if let Some(pool) = &self.pool {
			ensure!(
				*pool.device.get_or_init(|| device) == device,
				"Fleet cameras must share a device"
			);
		}
		Ok(())
	}

	/// Resolve each catalog entry once, sequentially, on the renderer's device.
	/// Reconnecting workers reuse it even while old encoders drain.
	pub fn startup(&self, hardware: Hardware) -> Result<Event> {
		let pool = self.pool.as_ref().context("Fleet requires explicit limits")?;
		let device = *pool.device.get().context("no Fleet camera registered")?;
		let mut cached = pool.catalog.lock();
		if cached.is_none() {
			let [sd, hd] = crate::fleet_profiles();
			let config = |profile: &Rendition| -> Result<_> {
				let config = hardware.config(profile, device)?;
				pollster::block_on(config.probe()).with_context(|| format!("resolve {} catalog", profile.name))
			};
			*cached = Some(serde_json::to_vec(&[config(&sd)?, config(&hd)?])?.into());
		}
		Ok(Event::Limits {
			hd_max: pool.limits.hd.try_into()?,
			sd_max: pool.limits.sd.try_into()?,
			catalog: cached.clone().unwrap(),
		})
	}

	pub fn limited(&self) -> bool {
		self.pool.is_some()
	}

	pub fn validate(&self, tracks: &[Rendition]) -> Result<()> {
		if self.limited() {
			ensure!(
				tracks.iter().all(|r| matches!(r.name.as_str(), "hd" | "sd")),
				"limited streams support only hd and sd renditions"
			);
		}
		Ok(())
	}

	/// Keep each permit until both the demand and the encoder have gone.
	pub fn update(
		&self,
		id: u32,
		tracks: &[Rendition],
		permits: &mut Permits,
		requested: u8,
		covered: u8,
		reply: bool,
	) -> (u8, Option<Event>) {
		let Some(pool) = &self.pool else {
			return (requested & covered, None);
		};
		let bit = |name: &str| tracks.iter().position(|track| track.name == name).map_or(0, |i| 1 << i);
		let (hd, sd) = (bit("hd"), bit("sd"));
		let reserve = |grant: &mut Option<Arc<Permit>>, wanted: bool, hd: bool| {
			if !wanted {
				*grant = None;
			} else if grant.is_none() {
				let mut free = pool.free.lock();
				let count = if hd { &mut free.hd } else { &mut free.sd };
				if *count > 0 {
					*count -= 1;
					*grant = Some(Arc::new(Permit { pool: pool.clone(), hd }));
				}
			}
			grant.is_some()
		};
		let want_hd = requested & hd != 0;
		let use_hd = reserve(&mut permits.hd, want_hd && covered & hd != 0, true);
		let want_sd = requested & sd != 0 || (want_hd && !use_hd && sd != 0);
		let use_sd = reserve(&mut permits.sd, want_sd && covered & sd != 0, false);
		let mask = (hd * u8::from(use_hd)) | (sd * u8::from(use_sd));
		let message = match (want_hd && !use_hd, use_sd, requested & sd != 0) {
			(true, true, _) => "hd downgraded to sd",
			_ if covered == 0 => "no camera covers the requested tracks",
			_ if requested & !covered != 0 => "camera does not cover all requested tracks",
			(true, false, true) => "hd and sd refused: encoder capacity exhausted",
			(true, false, false) => "hd refused: encoder capacity exhausted",
			(false, false, true) => "sd refused: encoder capacity exhausted",
			_ => "demand admitted",
		};
		(
			mask,
			Some(Event::Status {
				id,
				reply,
				sd: use_sd,
				hd: use_hd,
				message: message.into(),
			}),
		)
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	use crate::fleet_profiles;

	#[test]
	fn draining_encoders_keep_their_permits() {
		let admission = Admission::new(Capacity::Limited(EncoderCapacity { hd: 1, sd: 1 }));
		let mut first = Permits::default();
		let mut second = Permits::default();
		let tracks = fleet_profiles();
		assert_eq!(admission.update(1, &tracks, &mut first, 3, 255, true).0, 3);
		let encoder = first.clone();
		drop(first);
		assert_eq!(admission.update(2, &tracks, &mut second, 3, 255, true).0, 0);
		drop(encoder);
		assert_eq!(admission.update(2, &tracks, &mut second, 3, 255, true).0, 3);
	}

	#[test]
	fn unsupported_hd_cannot_steal_sd_or_reserve_an_absent_track() {
		let capacity = EncoderCapacity { hd: 0, sd: 4 };
		let admission = Admission::new(Capacity::Limited(capacity));
		let [sd, hd] = fleet_profiles();
		let mut grants = Permits::default();
		assert_eq!(
			admission
				.update(1, std::slice::from_ref(&hd), &mut grants, 1, 255, true)
				.0,
			0
		);
		let tracks = [hd, sd];
		for _ in 0..2 {
			assert_eq!(admission.update(1, &tracks, &mut grants, 1, 255, true).0, 2);
		}
	}
}
