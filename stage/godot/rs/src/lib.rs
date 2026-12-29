//! The engine-neutral half of the Godot Stage producer.
//!
//! Godot speaks the small newline-delimited ingest protocol in [`protocol`].  Keeping the
//! protocol, wire encoder, and lease policy independent of MoQ makes them useful in an offline
//! exporter test and prevents a malformed engine message from reaching a publisher track.

pub mod protocol;
pub mod teleop;
pub mod wire;

pub use protocol::{EngineMessage, Telemetry};
pub use wire::{CameraPose, EntityPose, Pose, StateFrame, encode_state};
