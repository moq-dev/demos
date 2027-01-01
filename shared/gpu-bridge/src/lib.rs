//! GPU video bridge for CARLA and Fleet.
//!
//! Producers share exportable Vulkan images with a hardware H.264 encoder.
//! Compressed video reaches a worker over a Unix socket. Raw pixels stay on
//! the GPU. Unsupported devices and failed GPU operations are errors.
//!
//! - [`Bridge`] listens for the worker and owns the streams. The CARLA plugin
//!   holds one per process through `carla/include/carla_bridge.h`. Other
//!   producers own explicit handles via `include/gpu_bridge.h`.
//! - A stream is one worker broadcast (`truck1/front`) with its renditions,
//!   demand and encoders. Cameras register as sources of a stream by name.
//! - A [`Source`] is one camera's bounded set of exportable image slots.
//!
//! The worker protocol is [`protocol`].
//!
//! Linux only; the crate is empty elsewhere.
#![cfg_attr(
	not(all(target_os = "linux", feature = "runtime")),
	allow(
		rustdoc::broken_intra_doc_links,
		reason = "the renderer is only built on Linux with the runtime feature"
	)
)]
#![cfg(target_os = "linux")]

pub mod protocol;
pub use protocol::fleet_profiles;

#[cfg(feature = "runtime")]
mod backend;
#[cfg(feature = "runtime")]
mod bridge;
#[cfg(feature = "runtime")]
mod capacity;
#[cfg(feature = "runtime")]
mod ffi;
#[cfg(test)]
mod prop;
#[cfg(feature = "runtime")]
mod server;
#[cfg(feature = "runtime")]
mod source;
#[cfg(feature = "runtime")]
mod stream;

#[cfg(feature = "runtime")]
pub use bridge::*;
