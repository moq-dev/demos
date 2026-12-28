//! The producer side of published `moq-video`'s Vulkan slot contract.
//!
//! The Godot adapter must fill these values only after its queue submission has
//! transitioned the dedicated image to `GENERAL` and released it to
//! `VK_QUEUE_FAMILY_EXTERNAL`. This wrapper keeps that contract visible without
//! inventing a private copy of `moq-video`.

use moq_video::frame::vulkan::{self, Device, Format, Handles, Image, Memory, Slot, Timeline};
use moq_video::{Error, Size};
use std::os::fd::OwnedFd;

#[derive(Debug)]
pub struct ProducerGuard {
	pub sequence: u64,
}

pub fn import_export(
	handles: Handles,
	device: Device,
	size: Size,
	format: Format,
	allocation_size: u64,
	memory_type: u32,
	sequence: u64,
) -> Result<Slot<ProducerGuard>, Error> {
	Slot::new(
		handles,
		Image {
			device,
			memory: Memory::OpaqueFd { memory_type },
			size,
			allocation_size,
			format,
		},
		ProducerGuard { sequence },
	)
}

/// Convert the Godot-exported descriptor pair into the published handle type.
/// The caller owns both descriptors and must pass fresh OPAQUE_FD exports.
pub fn handles(memory: OwnedFd, timeline: OwnedFd) -> Handles {
	Handles { memory, timeline }
}

pub fn timeline(ready: u64, complete: u64) -> Result<Timeline, Error> {
	Timeline::new(ready, complete)
}

#[allow(
	dead_code,
	reason = "the completion type is part of the adapter's public handoff contract"
)]
pub type Completion = vulkan::Completion<ProducerGuard>;

#[cfg(test)]
mod tests {
	use super::*;
	#[test]
	fn timeline_requires_consumer_completion_after_producer_ready() {
		assert!(timeline(7, 7).is_err());
		assert!(timeline(7, 8).is_ok());
	}
}
