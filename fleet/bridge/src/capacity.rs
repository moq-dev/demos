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
	shared_hd: bool,
	shared_sd: bool,
}
impl Admission {
	pub fn new(capacity: EncoderCapacity) -> Self {
		Self {
			capacity,
			used_hd: 0,
			used_sd: 0,
			shared_hd: false,
			shared_sd: false,
		}
	}
	pub fn capacity(&self) -> EncoderCapacity {
		self.capacity
	}
	/// Prefer a dedicated HD session, then dedicated SD. Once a rendition has
	/// an encoder, later cameras share it. This ordering makes saturation
	/// reproducible and keeps an extra HD request from crashing the process.
	pub fn request(&mut self, want_hd: bool) -> Decision {
		if want_hd && self.used_hd < self.capacity.hd {
			self.used_hd += 1;
			return Decision::Dedicated(Rendition::Hd);
		}
		if !want_hd && self.used_sd < self.capacity.sd {
			self.used_sd += 1;
			return Decision::Dedicated(Rendition::Sd);
		}
		if want_hd && self.used_sd < self.capacity.sd {
			self.used_sd += 1;
			return Decision::Dedicated(Rendition::Sd);
		}
		if want_hd && self.shared_hd {
			return Decision::Shared(Rendition::Hd);
		}
		if !want_hd && self.shared_sd {
			return Decision::Shared(Rendition::Sd);
		}
		if want_hd && self.used_hd > 0 {
			self.shared_hd = true;
			return Decision::Shared(Rendition::Hd);
		}
		if !want_hd && self.used_sd > 0 {
			self.shared_sd = true;
			return Decision::Shared(Rendition::Sd);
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

/// Parse the startup probe result supplied by the platform adapter. The
/// adapter may discover the limit by opening sessions until the backend
/// rejects one, then pass that count here. Environment overrides make CI and
/// saturation tests deterministic without touching a GPU.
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
	fn hd_saturates_then_downgrades_and_shares() {
		let mut a = Admission::new(EncoderCapacity::new(1, 1));
		assert_eq!(a.request(true), Decision::Dedicated(Rendition::Hd));
		assert_eq!(a.request(true), Decision::Dedicated(Rendition::Sd));
		assert_eq!(a.request(true), Decision::Shared(Rendition::Hd));
		assert_eq!(a.request(true), Decision::Shared(Rendition::Hd));
	}
	#[test]
	fn no_capacity_refuses_cleanly() {
		let mut a = Admission::new(EncoderCapacity::new(0, 0));
		assert_eq!(a.request(true), Decision::Refused);
		assert_eq!(a.request(false), Decision::Refused);
	}
}
