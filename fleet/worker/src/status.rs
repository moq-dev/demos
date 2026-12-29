//! The `fleet/status` snapshot, which `@moq/demo-fleet` reads.

use serde::Serialize;

use crate::sim::{AgentKind, Position};

#[derive(Debug, Serialize)]
pub struct Snapshot<'a> {
	pub version: u8,
	pub seq: u64,
	/// Simulation time of the poses.
	pub timestamp_us: u64,
	pub parked: bool,
	pub capacity: Capacity,
	pub agents: Vec<Agent<'a>>,
}

/// The bridge reports grants but not its limits, so the maximums stay unknown.
#[derive(Debug, Default, Serialize)]
pub struct Capacity {
	pub hd_active: u32,
	pub hd_max: Option<u32>,
	pub sd_active: u32,
	pub sd_max: Option<u32>,
	pub degraded: bool,
}

#[derive(Debug, Serialize)]
pub struct Agent<'a> {
	pub id: &'a str,
	pub kind: AgentKind,
	pub cameras: Vec<Camera<'a>>,
	pub pose: Position,
	pub lease: Lease<'a>,
}

#[derive(Debug, Serialize)]
pub struct Camera<'a> {
	pub id: &'a str,
	pub video_state: VideoState,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum VideoState {
	Ok,
	SdFallback,
	Unavailable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
	Autonomous,
	Piloted,
}

/// Names the pilot, never the publisher identity that proves it.
#[derive(Debug, PartialEq, Serialize)]
pub struct Lease<'a> {
	pub mode: Mode,
	pub driver_id: Option<&'a str>,
	pub estopped: bool,
	pub cmd_seq: Option<u64>,
	pub cmd_sent_ms: Option<u64>,
}
