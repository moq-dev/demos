use anyhow::{Context, Result, ensure};
use base64::Engine;
use serde::{Deserialize, Serialize};
use tokio::io::{AsyncBufRead, AsyncBufReadExt, AsyncReadExt, AsyncWrite, AsyncWriteExt};

use crate::wire::{CameraPose, EntityPose, Pose, StateFrame};

// A 24 MiB asset expands to 32 MiB when base64 encoded, plus the bounded JSON envelope.
pub const MAX_MESSAGE: usize = 33 * 1024 * 1024;
pub const MAX_ASSET: usize = 24 * 1024 * 1024;
pub const MAX_FRAME: usize = 4 * 1024 * 1024;

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum EngineMessage {
	RegisterAsset {
		#[serde(rename = "assetId")]
		asset_id: String,
		kind: AssetKind,
		lod: Lod,
		bytes: String,
	},
	SetManifest {
		manifest: serde_json::Value,
	},
	PoseFrame {
		#[serde(rename = "timestampUs")]
		timestamp_us: u64,
		#[serde(default)]
		keyframe: bool,
		entities: Vec<EntityPose>,
		#[serde(default)]
		cameras: Vec<CameraPose>,
	},
	Telemetry(Telemetry),
	Demand {
		active: bool,
	},
	TeleopCommand {
		#[serde(rename = "agentId")]
		agent_id: String,
		kind: CommandKind,
		values: serde_json::Value,
		sequence: u64,
		timestamps: Vec<Timestamp>,
	},
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum AssetKind {
	Glb,
	Spz,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Lod {
	Coarse,
	Fine,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CommandKind {
	IkTarget,
	Drive,
	Estop,
	ResetEstop,
	Respawn,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Timestamp {
	pub label: String,
	pub ts: u64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Telemetry {
	#[serde(default, rename = "tickHz")]
	pub tick_hz: f64,
	#[serde(default, rename = "equivalentVideoKbps")]
	pub equivalent_video_kbps: f64,
	#[serde(default)]
	pub agents: serde_json::Value,
}

impl EngineMessage {
	pub fn pose(self, revision: u32) -> Option<StateFrame> {
		match self {
			Self::PoseFrame {
				timestamp_us,
				keyframe,
				entities,
				cameras,
			} => Some(StateFrame {
				revision,
				timestamp_us,
				keyframe,
				entities,
				cameras,
			}),
			_ => None,
		}
	}
}

pub fn decode_asset(encoded: &str, lod: Lod) -> Result<Vec<u8>> {
	let max = match lod {
		Lod::Coarse => MAX_FRAME,
		Lod::Fine => MAX_ASSET,
	};
	let bytes = base64::engine::general_purpose::STANDARD
		.decode(encoded)
		.context("asset bytes are not base64")?;
	ensure!(!bytes.is_empty() && bytes.len() <= max, "asset exceeds its LOD limit");
	Ok(bytes)
}

/// Read one bounded JSON message. Newlines are framing and are never accepted inside a message.
pub async fn read_message<R: AsyncBufRead + Unpin>(reader: &mut R) -> Result<Option<EngineMessage>> {
	let mut line = Vec::new();
	let read = reader
		.take((MAX_MESSAGE + 1) as u64)
		.read_until(b'\n', &mut line)
		.await?;
	if read == 0 {
		return Ok(None);
	}
	ensure!(read <= MAX_MESSAGE, "engine message exceeds 33 MiB");
	if line.last() == Some(&b'\n') {
		line.pop();
	}
	if line.last() == Some(&b'\r') {
		line.pop();
	}
	ensure!(!line.is_empty(), "empty engine message");
	serde_json::from_slice(&line)
		.context("invalid engine message")
		.map(Some)
}

pub async fn write_message<W: AsyncWrite + Unpin, T: Serialize>(writer: &mut W, message: &T) -> Result<()> {
	let bytes = serde_json::to_vec(message)?;
	ensure!(bytes.len() <= MAX_MESSAGE, "engine response exceeds 24 MiB");
	writer.write_all(&bytes).await?;
	writer.write_all(b"\n").await?;
	writer.flush().await?;
	Ok(())
}

// A compact helper used by the GDScript side and tests when constructing a pose frame.
pub fn pose(pos: [f32; 3], quat: [f32; 4]) -> Pose {
	Pose {
		pos,
		quat,
		uniform_scale: 1.0,
		flags: 1,
	}
}

#[cfg(test)]
mod test {
	use super::*;

	#[test]
	fn asset_limit_depends_on_lod() {
		let bytes = vec![0u8; MAX_FRAME + 1];
		let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
		assert!(decode_asset(&encoded, Lod::Coarse).is_err());
	}

	#[test]
	fn command_shape_is_explicit() {
		let message = serde_json::json!({"type":"teleopCommand","agentId":"rover","kind":"drive","values":{"linear":1,"angular":0},"sequence":1,"timestamps":[{"label":"sent","ts":2}]});
		let command: EngineMessage = serde_json::from_value(message).unwrap();
		assert!(matches!(
			command,
			EngineMessage::TeleopCommand {
				kind: CommandKind::Drive,
				..
			}
		));
	}
}
