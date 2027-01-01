//! What subscribers want from each camera, and what the bridge granted.

use crate::status::VideoState;

#[cfg(test)]
mod model;

/// Rendition indices in the bridge's `Open`, in [`gpu_bridge::fleet_profiles`] order.
pub const SD: usize = 0;
pub const HD: usize = 1;

/// One camera's subscriptions beside the bridge's answer to them.
#[derive(Debug, Default)]
pub struct Admission {
	requested: u8,
	granted: u8,
	/// Whether `granted` answers `requested`, rather than an earlier mask.
	settled: bool,
	/// Demands sent whose Status has not arrived.
	outstanding: u32,
}

impl Admission {
	pub fn requested(&self) -> u8 {
		self.requested
	}

	pub fn granted(&self) -> u8 {
		self.granted
	}

	/// Record new subscriptions. True when the bridge must be told.
	#[must_use]
	pub fn request(&mut self, mask: u8) -> bool {
		if self.requested == mask {
			return false;
		}
		// A viewer joining the fallback adds SD. That does not cure the HD
		// shortfall. Advertising Ok before the answer would send it back to HD.
		self.settled = self.state() == VideoState::SdFallback && mask & (1 << HD) != 0;
		self.requested = mask;
		self.outstanding += 1;
		true
	}

	/// Camera changes update the grant without acknowledging a Demand.
	pub fn status(&mut self, granted: u8, reply: bool) {
		if reply {
			self.outstanding = self.outstanding.saturating_sub(1);
		}
		self.granted = granted;
		self.settled |= self.outstanding == 0;
	}

	/// Subscribed renditions the bridge refused.
	pub fn missing(&self) -> u8 {
		if self.settled {
			self.requested & !self.granted
		} else {
			0
		}
	}

	pub fn state(&self) -> VideoState {
		if self.requested == 0 || self.missing() == 0 {
			VideoState::Ok
		} else if self.granted == 0 {
			VideoState::Unavailable
		} else if self.missing() & (1 << HD) != 0 {
			VideoState::SdFallback
		} else {
			VideoState::Ok
		}
	}
}

/// Takes turns asking again for refused renditions. A slot freed by a draining encoder is
/// not announced, so someone has to ask.
#[derive(Debug, Default)]
pub struct Renewals {
	cursor: usize,
}

impl Renewals {
	/// The next camera to ask for again, or `None` when all are admitted or still waiting for
	/// an answer. Call once per pose. The caller must send the camera's requested mask.
	pub fn next<'a>(&mut self, cameras: impl ExactSizeIterator<Item = &'a mut Admission>) -> Option<usize> {
		let count = cameras.len();
		let (index, camera) = cameras
			.enumerate()
			.filter(|(_, camera)| camera.outstanding == 0 && camera.missing() != 0)
			.min_by_key(|(index, _)| (index + count - self.cursor) % count)?;
		camera.outstanding += 1;
		self.cursor = (index + 1) % count;
		Some(index)
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn renewals_take_turns_and_wait_for_an_answer() {
		let mut cameras: [Admission; 3] = Default::default();
		let mut renewals = Renewals::default();
		for camera in &mut cameras {
			assert!(camera.request(0b10));
			assert!(!camera.request(0b10));
		}
		assert_eq!(renewals.next(cameras.iter_mut()), None, "nothing is answered yet");
		for camera in &mut cameras {
			camera.status(0, true);
		}
		for expected in [0, 1, 2] {
			assert_eq!(renewals.next(cameras.iter_mut()), Some(expected));
		}
		assert_eq!(renewals.next(cameras.iter_mut()), None, "all three are in flight");
		cameras[0].status(0, true);
		cameras[2].status(0b01, true);
		assert_eq!(renewals.next(cameras.iter_mut()), Some(0));
		assert_eq!(renewals.next(cameras.iter_mut()), Some(2));
		cameras[1].status(0b10, true);
		cameras[2].status(0b10, true);
		assert!(cameras[0].request(0));
		cameras[0].status(0, true);
		cameras[0].status(0, true);
		assert_eq!(renewals.next(cameras.iter_mut()), None, "admitted or unsubscribed");
	}

	#[test]
	fn camera_changes_do_not_settle_pending_demands() {
		let mut camera = Admission::default();
		let mut renewals = Renewals::default();
		assert!(camera.request(1));
		assert!(camera.request(2));
		camera.status(1, false);
		camera.status(0, true);
		camera.status(0, false);
		assert_eq!(camera.missing(), 0);
		assert_eq!(renewals.next(std::iter::once(&mut camera)), None);
		camera.status(1, true);
		assert_eq!(camera.state(), VideoState::SdFallback);
		assert_eq!(renewals.next(std::iter::once(&mut camera)), Some(0));
		camera.status(0, false);
		assert_eq!(camera.state(), VideoState::Unavailable);
		assert_eq!(renewals.next(std::iter::once(&mut camera)), None);
		camera.status(2, true);
		assert_eq!(camera.state(), VideoState::Ok);
	}

	#[test]
	fn state_reports_only_an_answered_shortfall() {
		let mut camera = Admission::default();
		assert_eq!(camera.state(), VideoState::Ok);
		assert!(camera.request(0b10));
		assert_eq!(camera.state(), VideoState::Ok, "not answered yet");
		for (granted, state) in [
			(0b00, VideoState::Unavailable),
			(0b01, VideoState::SdFallback),
			(0b10, VideoState::Ok),
		] {
			camera.status(granted, true);
			assert_eq!(camera.state(), state);
		}
		// The answer to the first mask says nothing about the second.
		assert!(camera.request(0b01));
		assert!(camera.request(0b11));
		camera.status(0, true);
		assert_eq!(camera.state(), VideoState::Ok);
		camera.status(0b10, true);
		assert_eq!((camera.state(), camera.missing()), (VideoState::Ok, 0b01));
	}
}
