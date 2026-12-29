use anyhow::{Context, Result, ensure};
use base64::Engine;
use serde::{Deserialize, Serialize};
use tokio::io::{AsyncBufRead, AsyncBufReadExt, AsyncReadExt, AsyncWrite, AsyncWriteExt};

use crate::wire::{CameraPose, EntityPose};

// A 24 MiB asset expands to 32 MiB when base64 encoded, plus the JSON envelope.
pub const MAX_MESSAGE: usize = MAX_ASSET / 3 * 4 + 4 * 1024;
pub const MAX_ASSET: usize = 24 * 1024 * 1024;
pub const MAX_FRAME: usize = 4 * 1024 * 1024;

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(tag = "type", rename_all = "camelCase", deny_unknown_fields)]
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

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Telemetry {
	pub tick_hz: f64,
	pub equivalent_video_kbps: f64,
}

pub fn decode_asset(encoded: &str, lod: Lod) -> Result<Vec<u8>> {
	let max = match lod {
		Lod::Coarse => MAX_FRAME,
		Lod::Fine => MAX_ASSET,
	};
	ensure!(encoded.len() <= max.div_ceil(3) * 4, "oversized base64 asset");
	let bytes = base64::engine::general_purpose::STANDARD
		.decode(encoded)
		.context("asset bytes are not base64")?;
	ensure!(!bytes.is_empty() && bytes.len() <= max, "asset exceeds its LOD limit");
	Ok(bytes)
}

/// Read one bounded JSON message. Newlines are framing and are never accepted inside a message.
pub async fn read_message<R: AsyncBufRead + Unpin>(reader: &mut R) -> Result<EngineMessage> {
	let mut line = Vec::new();
	let read = reader
		.take((MAX_MESSAGE + 1) as u64)
		.read_until(b'\n', &mut line)
		.await?;
	ensure!(read > 0, "Godot disconnected");
	ensure!(line.last() == Some(&b'\n'), "oversized or incomplete engine message");
	let size = read - 1;
	ensure!(size <= MAX_MESSAGE, "oversized engine message");
	let message = serde_json::from_slice(&line).context("invalid engine message")?;
	ensure!(
		size <= MAX_FRAME || matches!(message, EngineMessage::RegisterAsset { .. }),
		"engine frame exceeds 4 MiB"
	);
	Ok(message)
}

pub async fn write_message<W: AsyncWrite + Unpin, T: Serialize>(writer: &mut W, message: &T) -> Result<()> {
	let bytes = serde_json::to_vec(message)?;
	ensure!(bytes.len() <= MAX_MESSAGE, "oversized engine response");
	writer.write_all(&bytes).await?;
	writer.write_all(b"\n").await?;
	writer.flush().await?;
	Ok(())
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

	#[tokio::test]
	async fn only_complete_engine_input_is_allowed() {
		for line in [
			r#"{"type":"setManifest","manifest":{}}"#,
			"{\"type\":\"teleopCommand\"}\n",
			"bad\n",
		] {
			assert!(read_message(&mut line.as_bytes()).await.is_err());
		}
	}

	#[test]
	fn telemetry_is_flat_and_rejects_unknown_fields() {
		let parsed: EngineMessage = serde_json::from_value(serde_json::json!({
			"type": "telemetry",
			"tickHz": 30.0,
			"equivalentVideoKbps": 6000.0,
		}))
		.unwrap();
		assert!(matches!(parsed, EngineMessage::Telemetry(_)));
		assert!(
			serde_json::from_value::<EngineMessage>(serde_json::json!({
				"type": "telemetry",
				"tickHz": 30.0,
				"equivalentVideoKbps": 6000.0,
				"extra": true,
			}))
			.is_err()
		);
	}
}
