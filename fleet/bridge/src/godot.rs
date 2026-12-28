//! Godot 4 GDExtension boundary.
//!
//! Godot's public GDExtension API can expose raw Vulkan handles through
//! `RenderingDevice.get_driver_resource`, including a queue and a texture
//! image. That is insufficient for this gate. `SubViewport` has no public
//! setting that guarantees its color target was created with
//! `VK_IMAGE_USAGE_TRANSFER_SRC_BIT`, and GDExtension has no supported hook
//! that establishes the renderer's submission completion and inserts a
//! whole-image barrier before an external queue-family release.
//!
//! A native extension could guess the handles and call Vulkan anyway, but that
//! would race Godot's renderer or use an image with incompatible usage. This
//! module therefore fails explicitly. There is deliberately no `get_image()`
//! or staging-buffer fallback in the bridge.

use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum GodotVulkanError {
	#[error(
		"Godot 4 exposes raw Vulkan handles but not a supported SubViewport transfer-source usage and renderer submission barrier contract required by moq-video {moq_video}; an upstream Godot API patch is required"
	)]
	MissingSynchronizationSurface { moq_video: &'static str },
}

#[derive(Debug, Default)]
pub struct GodotVulkanAdapter;
impl GodotVulkanAdapter {
	pub fn open() -> Result<Self, GodotVulkanError> {
		Err(GodotVulkanError::MissingSynchronizationSurface {
			moq_video: crate::backend::MOQ_VIDEO_VERSION,
		})
	}
	pub fn hot_path_readback_forbidden() -> bool {
		true
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	#[test]
	fn blocker_is_explicit_and_readback_is_forbidden() {
		let error = GodotVulkanAdapter::open().unwrap_err();
		assert!(error.to_string().contains("supported SubViewport"));
		assert!(GodotVulkanAdapter::hot_path_readback_forbidden());
	}
}
