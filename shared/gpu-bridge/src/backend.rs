//! Hardware selection is explicit. Never fall back to a CPU encoder.

use anyhow::{Context, Result, bail};
use moq_video::encode::{Backend, Config, Encoder};
use moq_video::{Color, FrameRate};

use crate::{Device, protocol::Rendition};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Hardware {
	#[cfg_attr(any(feature = "nvidia", not(feature = "vulkan-video")), default)]
	NvidiaNvenc,
	#[cfg_attr(all(feature = "vulkan-video", not(feature = "nvidia")), default)]
	AmdRadv,
}

impl Hardware {
	pub(crate) fn backend(self) -> Result<&'static str> {
		match self {
			Self::NvidiaNvenc if cfg!(feature = "nvidia") => Ok("nvenc"),
			Self::AmdRadv if cfg!(feature = "vulkan-video") => Ok("vulkan"),
			_ => bail!("{self:?} support was not compiled into the bridge"),
		}
	}

	/// The exact encoding settings for a track. At startup, Config::probe
	/// can resolve its in-band H.264 catalog entry before there is demand.
	pub fn config(self, rendition: &Rendition, device: Device) -> Result<Config> {
		let framerate = FrameRate::new(rendition.framerate, 1).context("framerate")?;
		let mut config = Config::new(rendition.width, rendition.height, framerate);
		config.bitrate = Some(moq_net::bandwidth::Rate::from_bps(rendition.bitrate));
		config.backend = Backend::Named(self.backend()?.into());
		// SD is scaled from the same conversion as HD. Color::infer would
		// incorrectly label the 240p rendition BT.601.
		config.color = Some(Color::BT709);
		config.input = Some(device);
		Ok(config)
	}

	/// Open one real hardware session. A startup probe can retain successful
	/// sessions while measuring capacity, then drop them before listening.
	pub fn probe(self, rendition: &Rendition, device: Device) -> Result<Encoder> {
		Ok(Encoder::new(&self.config(rendition, device)?)?)
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn only_compiled_hardware_is_available() {
		assert_eq!(
			Hardware::NvidiaNvenc.backend().ok(),
			cfg!(feature = "nvidia").then_some("nvenc")
		);
		assert_eq!(
			Hardware::AmdRadv.backend().ok(),
			cfg!(feature = "vulkan-video").then_some("vulkan")
		);
	}
}
