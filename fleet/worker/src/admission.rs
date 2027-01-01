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
	/// A release may race the Status that tells us we were refused.
	released: bool,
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
		self.released = false;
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

	pub fn available(&mut self) {
		self.released = true;
	}

	/// Coalesce releases while awaiting a reply. A settled refusal gets one
	/// retry per notification, even if the simulator sends no more poses.
	#[must_use]
	pub fn take_retry(&mut self) -> bool {
		if self.outstanding != 0 || !std::mem::take(&mut self.released) || self.missing() == 0 {
			return false;
		}
		self.outstanding = 1;
		true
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

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_release_racing_refusal_is_consumed_once() {
		let mut camera = Admission::default();
		assert!(camera.request(2));
		camera.available();
		camera.available();
		camera.status(0, false);
		assert!(!camera.take_retry());
		camera.status(1, true);
		assert!(camera.take_retry());
		camera.status(1, true);
		assert!(!camera.take_retry());
		camera.available();
		assert!(camera.request(0));
		camera.status(0, true);
		assert!(!camera.take_retry());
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
