//! The Rust side of `stage/web/differential.ts`: one JSON case per input line, one result per
//! output line, `null` when the codec rejects the case. Floats cross as binary32 bit patterns.
use std::io::{BufRead, Write};

use anyhow::Result;
use moq_stage_godot::wire::{CameraPose, EntityPose, Pose, StateEncoder, StateFrame, decode_state, encode_state};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// Position, quaternion, then uniform scale.
type Entity = (u32, u32, [u32; 8]);
/// Position, quaternion, then vertical FOV, near and far.
type Camera = (u16, u16, [u32; 10]);

#[derive(Deserialize, Serialize)]
struct Frame {
	revision: u32,
	timestamp: String,
	keyframe: bool,
	entities: Vec<Entity>,
	cameras: Vec<Camera>,
}

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "lowercase")]
enum Case {
	Encode {
		frame: Frame,
	},
	Decode {
		hex: String,
		entities: Vec<u32>,
		cameras: usize,
	},
	Delta {
		frames: Vec<Frame>,
	},
}

impl Frame {
	fn parse(self) -> Result<StateFrame> {
		let entities = self.entities.into_iter().map(|(id, flags, bits)| {
			let [x, y, z, qx, qy, qz, qw, uniform_scale] = bits.map(f32::from_bits);
			let pose = Pose {
				pos: [x, y, z],
				quat: [qx, qy, qz, qw],
				uniform_scale,
				flags,
			};
			EntityPose { id, pose }
		});
		let cameras = self.cameras.into_iter().map(|(index, flags, bits)| {
			let [x, y, z, qx, qy, qz, qw, fov_deg, near, far] = bits.map(f32::from_bits);
			CameraPose {
				index,
				flags,
				pos: [x, y, z],
				quat: [qx, qy, qz, qw],
				fov_deg,
				near,
				far,
			}
		});
		Ok(StateFrame {
			revision: self.revision,
			timestamp_us: self.timestamp.parse()?,
			keyframe: self.keyframe,
			entities: entities.collect(),
			cameras: cameras.collect(),
		})
	}

	fn new(frame: StateFrame) -> Self {
		let entities = frame.entities.iter().map(|EntityPose { id, pose }| {
			let ([x, y, z], [qx, qy, qz, qw]) = (pose.pos, pose.quat);
			let bits = [x, y, z, qx, qy, qz, qw, pose.uniform_scale].map(f32::to_bits);
			(*id, pose.flags, bits)
		});
		let cameras = frame.cameras.iter().map(|camera| {
			let ([x, y, z], [qx, qy, qz, qw]) = (camera.pos, camera.quat);
			let bits = [x, y, z, qx, qy, qz, qw, camera.fov_deg, camera.near, camera.far].map(f32::to_bits);
			(camera.index, camera.flags, bits)
		});
		Self {
			revision: frame.revision,
			timestamp: frame.timestamp_us.to_string(),
			keyframe: frame.keyframe,
			entities: entities.collect(),
			cameras: cameras.collect(),
		}
	}
}

fn run(case: Case) -> Result<Value> {
	Ok(match case {
		Case::Encode { frame } => {
			let frame = frame.parse()?;
			encode_state(&frame).map_or(Value::Null, |bytes| hex::encode(bytes).into())
		}
		Case::Decode { hex, entities, cameras } => {
			let bytes = hex::decode(hex)?;
			match decode_state(&bytes, &entities.into_iter().collect(), cameras) {
				Ok(frame) => json!(Frame::new(frame)),
				Err(_) => Value::Null,
			}
		}
		Case::Delta { frames } => {
			let mut encoder = StateEncoder::default();
			let results: Vec<Value> = frames
				.into_iter()
				.map(|frame| match frame.parse().and_then(|parsed| encoder.encode(&parsed)) {
					Ok(bytes) => hex::encode(bytes).into(),
					Err(_) => Value::Null,
				})
				.collect();
			json!(results)
		}
	})
}

fn main() -> Result<()> {
	let mut out = std::io::BufWriter::new(std::io::stdout().lock());
	for line in std::io::stdin().lock().lines() {
		writeln!(out, "{}", run(serde_json::from_str(&line?)?)?)?;
	}
	Ok(out.flush()?)
}
