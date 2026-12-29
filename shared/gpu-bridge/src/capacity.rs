//! One worker shares its startup encoder budget across all its cameras.

use std::sync::Arc;

use parking_lot::Mutex;

use crate::protocol::{Event, Rendition};

/// Concurrent encoder sessions measured at startup. Explicit zeros refuse demand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EncoderCapacity {
	pub hd: usize,
	pub sd: usize,
}

/// Without a budget the bridge accepts the entire v1 mask and sends no Status
/// events. Clones share the same remaining sessions within one connection.
#[derive(Clone, Debug, Default)]
pub(crate) struct Admission(Option<Arc<Mutex<EncoderCapacity>>>);

impl Admission {
	pub fn new(capacity: Option<EncoderCapacity>) -> Self {
		Self(capacity.map(|capacity| Arc::new(Mutex::new(capacity))))
	}

	pub fn limited(&self) -> bool {
		self.0.is_some()
	}

	/// Replace one stream's reservation, atomically returning its previous
	/// sessions before trying HD and then SD. Bits always follow Open order.
	pub fn update(&self, id: u32, tracks: &[Rendition], previous: u8, requested: u8) -> (u8, Option<Event>) {
		let Some(pool) = &self.0 else {
			return (requested, None);
		};
		let bit = |name: &str| tracks.iter().position(|track| track.name == name).map_or(0, |i| 1 << i);
		let (hd, sd) = (bit("hd"), bit("sd"));
		let mut free = pool.lock();
		free.hd += usize::from(previous & hd != 0);
		free.sd += usize::from(previous & sd != 0);

		let want_hd = requested & hd != 0;
		let use_hd = want_hd && free.hd > 0;
		let want_sd = requested & sd != 0 || (want_hd && !use_hd && sd != 0);
		let use_sd = want_sd && free.sd > 0;
		free.hd -= usize::from(use_hd);
		free.sd -= usize::from(use_sd);
		drop(free);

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
