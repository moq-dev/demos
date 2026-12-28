//! Published `moq-video` integration points.
//!
//! The bridge intentionally depends only on the crates.io API. The Godot
//! adapter is blocked before this code is called until it can provide the
//! Vulkan handles described by `frame::vulkan::Slot`.

use moq_net::bandwidth::Rate;
use moq_video::FrameRate;
use moq_video::encode::{Backend, Codec, Config, Encoder, Preset};
use moq_video::frame::vulkan::Device;

pub const MOQ_VIDEO_VERSION: &str = "0.22.11";
pub const MOQ_NET_VERSION: &str = "0.22.6";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hardware {
	AmdRadv,
	NvidiaNvenc,
}
impl Hardware {
	pub fn backend(self) -> &'static str {
		match self {
			Self::AmdRadv => "vulkan",
			Self::NvidiaNvenc => "nvenc",
		}
	}
}

pub fn config(width: u32, height: u32, bitrate: u64, device: Device, hardware: Hardware) -> Config {
	let mut config = Config::new(width, height, FrameRate::new(30, 1).expect("constant frame rate"));
	config.codec = Codec::H264;
	config.backend = Backend::Named(hardware.backend().into());
	config.bitrate = Some(Rate::from_bps(bitrate));
	config.preset = Preset::LowLatency;
	config.input = Some(device);
	config
}

/// Probe one hardware session at startup. Errors are returned to the capacity
/// planner and become a status event, never a panic or process abort.
pub fn probe(config: &Config) -> Result<Encoder, moq_video::Error> {
	Encoder::new(config)
}
