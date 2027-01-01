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

/// How many encoders one bridge may run. A limited bridge is only for workers that
/// understand Fleet's Status event. Its streams use track names "hd" and "sd" and demand
/// before waiting for config.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Capacity {
	#[default]
	Unlimited,
	Limited(EncoderCapacity),
	/// Open real sessions when the first source registers, up to this many, and allow what
	/// the hardware sustained. A renderer sharing its GPU sets a low ceiling, because the
	/// probe briefly holds every session at once.
	Probe(EncoderCapacity),
}

/// A single mixed probe measures both pools while all sessions are alive.
/// The pool starts empty, so a connection racing the probe can never bypass it.
#[derive(Clone, Debug, Default)]
pub(crate) struct Admission {
	pool: Option<Arc<Mutex<EncoderCapacity>>>,
	probe: Option<Probe>,
}

#[derive(Clone, Debug)]
struct Probe {
	ceiling: EncoderCapacity,
	/// The device measured, once one is.
	device: Arc<Mutex<Option<Device>>>,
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

/// Alternate between the renditions, so running out leaves a usable mix of both.
fn measure<E>(ceiling: EncoderCapacity, mut open: impl FnMut(&Rendition) -> Result<E>) -> EncoderCapacity {
	let [sd, hd] = fleet_profiles();
	let mut sessions = Vec::new();
	let mut capacity = EncoderCapacity::default();
	let mut limit = ceiling;
	while capacity != limit {
		for (profile, count, limit) in [
			(&hd, &mut capacity.hd, &mut limit.hd),
			(&sd, &mut capacity.sd, &mut limit.sd),
		] {
			if count == limit {
				continue;
			}
			match open(profile) {
				Ok(session) => {
					sessions.push(session);
					*count += 1;
				}
				Err(err) => {
					*limit = *count;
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
	pub fn new(capacity: Capacity) -> Self {
		match capacity {
			Capacity::Unlimited => Self::default(),
			Capacity::Limited(capacity) => Self {
				pool: Some(Arc::new(Mutex::new(capacity))),
				probe: None,
			},
			Capacity::Probe(ceiling) => Self {
				pool: Some(Arc::default()),
				probe: Some(Probe {
					ceiling,
					device: Arc::default(),
				}),
			},
		}
	}

	pub fn limited(&self) -> bool {
		self.pool.is_some()
	}

	pub fn validate(&self, tracks: &[Rendition]) -> Result<()> {
		if self.probe.is_some() {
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
		let Some(probe) = &self.probe else {
			return Ok(());
		};
		let mut probed = probe.device.lock();
		if let Some(current) = *probed {
			ensure!(current == device, "bridge capacity was measured on another device");
		} else {
			let capacity = measure(probe.ceiling, |profile| hardware.probe(profile, device));
			tracing::info!(hd = capacity.hd, sd = capacity.sd, "Fleet concurrent encoder probe");
			*self.pool.as_ref().expect("measured pool").lock() = capacity;
			*probed = Some(device);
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

	const CEILING: EncoderCapacity = EncoderCapacity { hd: 4, sd: 4 };

	#[test]
	fn a_probe_never_opens_more_than_its_ceiling() {
		for (hd, sd) in [(0, 0), (1, 0), (0, 3), (16, 16), (2, 5)] {
			let ceiling = EncoderCapacity { hd, sd };
			let mut opened = 0;
			let measured = measure(ceiling, |_| {
				opened += 1;
				Ok(())
			});
			assert_eq!(measured, ceiling);
			assert_eq!(opened, hd + sd);
		}
	}

	#[test]
	fn mixed_probe_cannot_double_count_device_slots() {
		let live = Arc::new(());
		let measured = measure(CEILING, |_| {
			ensure!(Arc::strong_count(&live) <= 3, "saturated");
			Ok(live.clone())
		});
		assert_eq!(measured, EncoderCapacity { hd: 2, sd: 1 });
		assert_eq!(Arc::strong_count(&live), 1);
		let admission = Admission::new(Capacity::Limited(measured));
		let mut first = Permits::default();
		let mut second = Permits::default();
		let tracks = fleet_profiles();
		assert_eq!(admission.update(1, &tracks, &mut first, 3, 255, true).0, 3);
		assert_eq!(admission.update(2, &tracks, &mut second, 3, 255, true).0, 2);
		drop(first);
		assert_eq!(admission.update(2, &tracks, &mut second, 3, 255, true).0, 3);
	}

	#[test]
	fn probe_fails_closed_and_only_accepts_measured_profiles() {
		let admission = Admission::new(Capacity::Probe(CEILING));
		let mut tracks = fleet_profiles();
		assert_eq!(admission.update(1, &tracks, &mut Permits::default(), 3, 255, true).0, 0);
		assert_eq!(
			measure::<()>(CEILING, |_| anyhow::bail!("unavailable")),
			EncoderCapacity::default()
		);
		admission.validate(&tracks).unwrap();
		tracks[0].width *= 2;
		assert!(admission.validate(&tracks).is_err());
	}

	#[test]
	fn unsupported_hd_cannot_steal_sd_or_reserve_an_absent_track() {
		let capacity = measure(CEILING, |profile| {
			ensure!(profile.name == "sd", "no HD");
			Ok(())
		});
		assert_eq!(capacity, EncoderCapacity { hd: 0, sd: 4 });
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
