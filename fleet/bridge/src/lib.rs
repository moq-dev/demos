//! Godot fleet bridge primitives.
//!
//! The public crate provides the bounded socket protocol, demand lifecycle,
//! encoder-capacity admission, and Vulkan slot-ring contract. The final Godot
//! handoff is intentionally stopped at [`godot::GodotVulkanAdapter`] because Godot 4's public GDExtension surface does not provide a supported
//! SubViewport transfer-source and renderer-submission synchronization contract
//! required by published `moq-video` without an upstream patch.
#![cfg_attr(not(target_os = "linux"), allow(dead_code))]

pub mod backend;
pub mod capacity;
pub mod demand;
mod ffi;
pub mod godot;
pub mod protocol;
pub mod slots;
mod socket;
pub mod vulkan;
pub use socket::{BridgeServer, CameraDemand, StreamConfig};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CaptureSample {
	pub capture_us: u64,
	pub encode_us: u64,
	pub publish_us: u64,
}
impl CaptureSample {
	pub fn total_us(self) -> u64 {
		self.capture_us + self.encode_us + self.publish_us
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	#[test]
	fn latency_sample_sums_stages() {
		assert_eq!(
			CaptureSample {
				capture_us: 1,
				encode_us: 2,
				publish_us: 3
			}
			.total_us(),
			6
		);
	}
}
