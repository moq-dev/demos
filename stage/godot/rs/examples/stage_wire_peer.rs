//! The Rust side of `stage/web/differential.ts`: one JSON case per input line, one result per
//! output line, `null` when the codec rejects the case. Floats cross as binary32 bit patterns.
use std::io::{BufRead, Write};

use anyhow::Result;
use kio::clock::Instant;
use moq_demos_common::{Departure, Viewer};
use moq_stage_godot::teleop::{Agent, Event, controls};
use moq_stage_godot::wire::{CameraPose, EntityPose, Pose, StateEncoder, StateFrame, decode_state, encode_state};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::time::Duration;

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
	Lease {
		spec: Value,
		steps: Vec<Step>,
	},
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

#[derive(Deserialize)]
struct Step {
	ms: u64,
	who: usize,
	payload: Option<String>,
	#[serde(default)]
	close: bool,
}

fn lease(spec: Value, steps: Vec<Step>) -> Result<Value> {
	let id = spec["agentId"].as_str().unwrap();
	let controls = controls(&[json!({"controllable":spec})])?;
	let mut agent = Agent::default();
	let mut previous = [0; 3];
	let mut config = moq_json::snapshot::consumer::Config::default();
	config.max_size = Some(1024);
	let mut decoder = moq_json::snapshot::Decoder::<Value>::new(config);
	let mut results = Vec::new();
	for step in steps {
		let now = Instant::ZERO.saturating_add(Duration::from_millis(step.ms));
		let viewer = Viewer {
			id: format!("{id}/{}", ["alice", "alice", "bob"][step.who]),
			identity: ["one", "two", "three"][step.who].parse()?,
		};
		let action = step
			.payload
			.filter(|raw| decoder.snapshot(raw.as_bytes()).is_ok())
			.and_then(|_| decoder.decode().unwrap())
			.and_then(|v| controls[id].parse(v, &mut previous[step.who]));
		let mut released = false;
		let mut applied = Value::Null;
		if let Some(action) = action {
			for message in agent.apply(id, Event::Command(viewer, action), now) {
				if message["type"] == "release" {
					released = true;
				} else {
					applied = json!([message["kind"], message["values"]]);
				}
			}
		} else {
			released = agent.expire(now);
			if step.close {
				released |= !agent
					.apply(id, Event::Left(viewer, Departure::Disconnected), now)
					.is_empty();
			}
		}
		results.push(json!([released, applied, agent.status()]));
	}
	Ok(Value::Array(results))
}

fn run(case: Case) -> Result<Value> {
	Ok(match case {
		Case::Lease { spec, steps } => lease(spec, steps)?,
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
			let frames = frames.into_iter().map(|frame| {
				let bytes = encoder.encode(&frame.parse()?)?;
				Ok(hex::encode(bytes))
			});
			json!(frames.collect::<Result<Vec<_>>>()?)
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
