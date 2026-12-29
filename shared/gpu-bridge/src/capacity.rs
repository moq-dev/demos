//! A bridge-wide startup budget shared across cameras and worker connections.

use std::sync::Arc;

use anyhow::{Result, ensure};
use parking_lot::Mutex;

use crate::protocol::{Event, Rendition};
use crate::{Device, Hardware};

/// Concurrent encoder sessions. Explicit zeros refuse demand.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EncoderCapacity {
	pub hd: usize,
	pub sd: usize,
}

/// A single mixed probe measures both pools while all sessions are alive.
/// The pool starts empty, so a connection racing the probe can never bypass it.
#[derive(Clone, Debug, Default)]
pub(crate) struct Admission {
	pool: Option<Arc<Mutex<EncoderCapacity>>>,
	probe_device: Option<Arc<Mutex<Option<Device>>>>,
}

pub fn fleet_profiles() -> [Rendition; 2] {
	[
		Rendition {
			name: "sd".into(),
			width: 426,
			height: 240,
			bitrate: 800_000,
			framerate: 30,
		},
		Rendition {
			name: "hd".into(),
			width: 1280,
			height: 720,
			bitrate: 4_000_000,
			framerate: 30,
		},
	]
}

// The gate covers up to four simultaneous dual-rendition feeds. This is a
// conservative lower bound, never an attempt to allocate until VRAM runs out.
fn measure<E>(mut open: impl FnMut(&Rendition) -> Result<E>) -> EncoderCapacity {
	let [sd, hd] = fleet_profiles();
	let mut sessions = Vec::new();
	let mut capacity = EncoderCapacity::default();
	let (mut try_hd, mut try_sd) = (true, true);
	for _ in 0..4 {
		for (profile, count, available) in [
			(&hd, &mut capacity.hd, &mut try_hd),
			(&sd, &mut capacity.sd, &mut try_sd),
		] {
			if !*available {
				continue;
			}
			match open(profile) {
				Ok(session) => {
					sessions.push(session);
					*count += 1;
				}
				Err(err) => {
					*available = false;
					tracing::warn!(profile = %profile.name, %err, "encoder probe stopped");
				}
			}
		}
	}
	capacity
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
	pub fn new(capacity: Option<EncoderCapacity>) -> Self {
		Self {
			pool: capacity.map(|c| Arc::new(Mutex::new(c))),
			probe_device: None,
		}
	}

	pub fn measured() -> Self {
		Self {
			pool: Some(Arc::default()),
			probe_device: Some(Arc::default()),
		}
	}

	pub fn limited(&self) -> bool {
		self.pool.is_some()
	}

	pub fn validate(&self, tracks: &[Rendition]) -> Result<()> {
		if self.probe_device.is_some() {
			let profiles = fleet_profiles();
			ensure!(
				tracks.iter().all(|r| profiles.contains(r)),
				"unsupported Fleet probe profile"
			);
		} else if self.limited() {
			ensure!(
				tracks.iter().all(|r| matches!(r.name.as_str(), "hd" | "sd")),
				"limited streams support only hd and sd renditions"
			);
		}
		Ok(())
	}

	pub fn probe(&self, hardware: Hardware, device: Device) -> Result<()> {
		let Some(probe_device) = &self.probe_device else {
			return Ok(());
		};
		let mut probed = probe_device.lock();
		if let Some(current) = *probed {
			ensure!(current == device, "bridge capacity was measured on another device");
		} else {
			let capacity = measure(|profile| hardware.probe(profile, device));
			tracing::info!(hd = capacity.hd, sd = capacity.sd, "Fleet concurrent encoder probe");
			*self.pool.as_ref().expect("measured pool").lock() = capacity;
			*probed = Some(device);
		}
		Ok(())
	}

	/// Keep each permit until both the demand and the encoder have gone.
	pub fn update(&self, id: u32, tracks: &[Rendition], permits: &mut Permits, requested: u8) -> (u8, Option<Event>) {
		let Some(pool) = &self.pool else {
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

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn mixed_probe_cannot_double_count_device_slots() {
		let live = Arc::new(());
		let measured = measure(|_| {
			ensure!(Arc::strong_count(&live) <= 3, "saturated");
			Ok(live.clone())
		});
		assert_eq!(measured, EncoderCapacity { hd: 2, sd: 1 });
		assert_eq!(Arc::strong_count(&live), 1);
		let admission = Admission::new(Some(measured));
		let mut first = Permits::default();
		let mut second = Permits::default();
		let tracks = fleet_profiles();
		assert_eq!(admission.update(1, &tracks, &mut first, 3).0, 3);
		assert_eq!(admission.update(2, &tracks, &mut second, 3).0, 2);
		drop(first);
		assert_eq!(admission.update(2, &tracks, &mut second, 3).0, 3);
	}

	#[test]
	fn probe_fails_closed_and_only_accepts_measured_profiles() {
		let admission = Admission::measured();
		let mut tracks = fleet_profiles();
		assert_eq!(admission.update(1, &tracks, &mut Permits::default(), 3).0, 0);
		assert_eq!(
			measure::<()>(|_| anyhow::bail!("unavailable")),
			EncoderCapacity::default()
		);
		admission.validate(&tracks).unwrap();
		tracks[0].width *= 2;
		assert!(admission.validate(&tracks).is_err());
	}

	#[test]
	fn unsupported_hd_cannot_steal_sd_or_reserve_an_absent_track() {
		let capacity = measure(|profile| {
			ensure!(profile.name == "sd", "no HD");
			Ok(())
		});
		assert_eq!(capacity, EncoderCapacity { hd: 0, sd: 4 });
		let admission = Admission::new(Some(capacity));
		let [sd, hd] = fleet_profiles();
		let mut grants = Permits::default();
		assert_eq!(admission.update(1, std::slice::from_ref(&hd), &mut grants, 1).0, 0);
		let tracks = [hd, sd];
		for _ in 0..2 {
			assert_eq!(admission.update(1, &tracks, &mut grants, 1).0, 2);
		}
	}
}
