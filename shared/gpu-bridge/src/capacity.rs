//! A bridge-wide startup budget shared across cameras and worker connections.

use std::sync::Arc;

use parking_lot::Mutex;

use crate::protocol::{Event, Rendition};

/// Concurrent encoder sessions measured at startup. Explicit zeros refuse demand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EncoderCapacity {
	pub hd: usize,
	pub sd: usize,
}

/// Without a budget the bridge accepts the entire v1 mask and sends no Status.
#[derive(Clone, Debug, Default)]
pub(crate) struct Admission(Option<Arc<Mutex<EncoderCapacity>>>);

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
		Self(capacity.map(|capacity| Arc::new(Mutex::new(capacity))))
	}

	pub fn limited(&self) -> bool {
		self.0.is_some()
	}

	/// Retain existing grants. Try HD before SD, with at most one SD
	/// reservation even when both tracks were requested. Bits follow Open.
	pub fn update(&self, id: u32, tracks: &[Rendition], permits: &mut Permits, requested: u8) -> (u8, Option<Event>) {
		let Some(pool) = &self.0 else {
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
