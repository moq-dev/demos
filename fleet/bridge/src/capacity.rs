//! Deterministic admission for hardware encoder sessions.

use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EncoderCapacity {
	pub hd: usize,
	pub sd: usize,
}
impl EncoderCapacity {
	pub const fn new(hd: usize, sd: usize) -> Self {
		Self { hd, sd }
	}
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rendition {
	Hd,
	Sd,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
	Dedicated(Rendition),
	Shared(Rendition),
	Refused,
}
impl fmt::Display for Decision {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Self::Dedicated(Rendition::Hd) => f.write_str("hd"),
			Self::Dedicated(Rendition::Sd) => f.write_str("sd"),
			Self::Shared(Rendition::Hd) => f.write_str("shared-hd"),
			Self::Shared(Rendition::Sd) => f.write_str("shared-sd"),
			Self::Refused => f.write_str("refused"),
		}
	}
}

#[derive(Clone, Debug)]
pub struct Admission {
	capacity: EncoderCapacity,
	used_hd: usize,
	used_sd: usize,
}
impl Default for Admission {
	fn default() -> Self {
		Self::new(EncoderCapacity::new(0, 0))
	}
}
impl Admission {
	pub fn new(capacity: EncoderCapacity) -> Self {
		Self {
			capacity,
			used_hd: 0,
			used_sd: 0,
		}
	}
	pub fn capacity(&self) -> EncoderCapacity {
		self.capacity
	}
	/// Reserve a dedicated session. HD falls back to SD when the HD pool is
	/// full. A second camera is refused until a future shared-session API can
	/// retain camera identity and final-consumer lifetime correctly.
	pub fn request(&mut self, want_hd: bool) -> Decision {
		self.request_with_fallback(want_hd, true)
	}
	/// Reserve a session, optionally allowing an HD request to downgrade to SD.
	/// The fallback is only valid when the opened stream includes an SD rendition
	/// that the producer can actually configure and publish.
	pub fn request_with_fallback(&mut self, want_hd: bool, allow_sd_fallback: bool) -> Decision {
		if want_hd && self.used_hd < self.capacity.hd {
			self.used_hd += 1;
			return Decision::Dedicated(Rendition::Hd);
		}
		if (!want_hd || allow_sd_fallback) && self.used_sd < self.capacity.sd {
			self.used_sd += 1;
			return Decision::Dedicated(Rendition::Sd);
		}
		Decision::Refused
	}
	pub fn release(&mut self, decision: Decision) {
		if let Decision::Dedicated(kind) = decision {
			match kind {
				Rendition::Hd => self.used_hd = self.used_hd.saturating_sub(1),
				Rendition::Sd => self.used_sd = self.used_sd.saturating_sub(1),
			}
		}
	}
}

/// Parse a hardware probe result. The platform adapter can replace these
/// defaults with the count of sessions that opened successfully.
pub fn capacity_from_env(default: EncoderCapacity) -> EncoderCapacity {
	let parse = |name: &str, fallback| {
		std::env::var(name)
			.ok()
			.and_then(|value| value.parse().ok())
			.unwrap_or(fallback)
	};
	EncoderCapacity::new(
		parse("FLEET_ENCODER_HD_CAPACITY", default.hd),
		parse("FLEET_ENCODER_SD_CAPACITY", default.sd),
	)
}

#[cfg(test)]
mod tests {
	use super::*;
	#[test]
	fn hd_saturates_then_downgrades_and_refuses() {
		let mut a = Admission::new(EncoderCapacity::new(1, 1));
		assert_eq!(a.request(true), Decision::Dedicated(Rendition::Hd));
		assert_eq!(a.request(true), Decision::Dedicated(Rendition::Sd));
		assert_eq!(a.request(true), Decision::Refused);
	}
	#[test]
	fn no_capacity_refuses_cleanly() {
		let mut a = Admission::new(EncoderCapacity::new(0, 0));
		assert_eq!(a.request(true), Decision::Refused);
		assert_eq!(a.request(false), Decision::Refused);
	}
	#[test]
	fn hd_downgrade_requires_an_open_sd_rendition() {
		let mut a = Admission::new(EncoderCapacity::new(0, 1));
		assert_eq!(a.request_with_fallback(true, false), Decision::Refused);
		assert_eq!(a.request_with_fallback(true, true), Decision::Dedicated(Rendition::Sd));
	}
}
