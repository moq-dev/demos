use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub const VERSION: u8 = 1;
pub const MAX_ENTITIES: usize = 4096;
pub const MAX_CAMERAS: usize = 64;
pub const HEADER_BYTES: usize = 20;
pub const ENTITY_BYTES: usize = 32;
pub const CAMERA_BYTES: usize = 36;

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq)]
pub struct Pose {
	pub pos: [f32; 3],
	pub quat: [f32; 4],
	#[serde(default = "one")]
	#[serde(rename = "uniformScale")]
	pub uniform_scale: f32,
	#[serde(default = "visible")]
	pub flags: u32,
}

const fn one() -> f32 {
	1.0
}
const fn visible() -> u32 {
	1
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq)]
pub struct EntityPose {
	#[serde(rename = "entityId")]
	pub id: u32,
	#[serde(flatten)]
	pub pose: Pose,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq)]
pub struct CameraPose {
	#[serde(rename = "cameraIndex")]
	pub index: u16,
	#[serde(default)]
	pub flags: u16,
	pub pos: [f32; 3],
	pub quat: [f32; 4],
	#[serde(rename = "fovDeg")]
	pub fov_deg: f32,
	pub near: f32,
	pub far: f32,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct StateFrame {
	pub revision: u32,
	pub timestamp_us: u64,
	pub keyframe: bool,
	pub entities: Vec<EntityPose>,
	pub cameras: Vec<CameraPose>,
}

fn finite(values: &[f32]) -> bool {
	values.iter().all(|v| v.is_finite())
}

fn quaternion(quat: [f32; 4]) -> Result<[f64; 4]> {
	ensure!(finite(&quat), "quaternion contains a non-finite value");
	let length = quat.iter().map(|v| f64::from(*v).powi(2)).sum::<f64>().sqrt();
	ensure!(length.is_finite() && length > 0.0, "quaternion is zero");
	Ok(quat.map(|v| f64::from(v) / length))
}

fn quantize(value: f64) -> i16 {
	let scaled = value * 32767.0;
	scaled.round().clamp(-32767.0, 32767.0) as i16
}

fn put_pose(out: &mut Vec<u8>, pose: &Pose) -> Result<()> {
	ensure!(
		finite(&pose.pos) && pose.uniform_scale.is_finite() && pose.uniform_scale > 0.0,
		"invalid entity pose"
	);
	out.extend(pose.pos.into_iter().flat_map(f32::to_le_bytes));
	let quat = quaternion(pose.quat)?;
	for component in quat {
		out.extend(quantize(component).to_le_bytes());
	}
	out.extend(pose.uniform_scale.to_le_bytes());
	out.extend(pose.flags.to_le_bytes());
	Ok(())
}

/// Encode one Stage v1 state message. Records are intentionally written in caller order so the
/// manifest order and the keyframe streamed set remain observable and deterministic.
pub fn encode_state(frame: &StateFrame) -> Result<Vec<u8>> {
	ensure!(frame.entities.len() <= MAX_ENTITIES, "too many entities");
	ensure!(frame.cameras.len() <= MAX_CAMERAS, "too many cameras");
	ensure!(
		frame
			.entities
			.iter()
			.map(|e| e.id)
			.collect::<std::collections::HashSet<_>>()
			.len() == frame.entities.len(),
		"duplicate entity id"
	);
	ensure!(
		frame
			.cameras
			.iter()
			.map(|c| c.index)
			.collect::<std::collections::HashSet<_>>()
			.len() == frame.cameras.len(),
		"duplicate camera index"
	);
	let mut out =
		Vec::with_capacity(HEADER_BYTES + ENTITY_BYTES * frame.entities.len() + CAMERA_BYTES * frame.cameras.len());
	out.extend([VERSION, u8::from(frame.keyframe), 0, 0]);
	out.extend(frame.revision.to_le_bytes());
	out.extend(frame.timestamp_us.to_le_bytes());
	out.extend((frame.entities.len() as u16).to_le_bytes());
	out.extend((frame.cameras.len() as u16).to_le_bytes());
	for entity in &frame.entities {
		out.extend(entity.id.to_le_bytes());
		put_pose(&mut out, &entity.pose)?;
	}
	for camera in &frame.cameras {
		ensure!(
			finite(&camera.pos)
				&& finite(&camera.quat)
				&& camera.fov_deg.is_finite()
				&& camera.near.is_finite()
				&& camera.far.is_finite(),
			"invalid camera pose"
		);
		ensure!(
			camera.fov_deg > 0.0 && camera.fov_deg < 180.0 && camera.near > 0.0 && camera.near < camera.far,
			"invalid camera projection"
		);
		ensure!(camera.flags & !1 == 0, "invalid camera flags");
		out.extend(camera.index.to_le_bytes());
		out.extend(camera.flags.to_le_bytes());
		put_pose(
			&mut out,
			&Pose {
				pos: camera.pos,
				quat: camera.quat,
				uniform_scale: 1.0,
				flags: 0,
			},
		)?;
		// Camera records omit scale and visibility. Remove the four bytes put_pose added for scale.
		let scale_start = out.len() - 8;
		let scale_and_flags = out.split_off(scale_start);
		out.extend(camera.fov_deg.to_le_bytes());
		out.extend(camera.near.to_le_bytes());
		out.extend(camera.far.to_le_bytes());
		debug_assert_eq!(scale_and_flags.len(), 8);
	}
	Ok(out)
}

/// Decode and validate a state frame. This is also used by the fixture test to ensure the encoder
/// does not accidentally accept a trailing byte or an out-of-range count.
pub fn validate_state(bytes: &[u8]) -> Result<()> {
	ensure!(bytes.len() >= HEADER_BYTES, "state frame is truncated");
	ensure!(bytes[0] == VERSION, "unsupported state version");
	ensure!(bytes[1] & !1 == 0 && bytes[2..4] == [0, 0], "invalid state flags");
	let entities = u16::from_le_bytes(bytes[16..18].try_into().unwrap()) as usize;
	let cameras = u16::from_le_bytes(bytes[18..20].try_into().unwrap()) as usize;
	ensure!(
		entities <= MAX_ENTITIES && cameras <= MAX_CAMERAS,
		"state count exceeds limit"
	);
	ensure!(
		bytes.len() == HEADER_BYTES + entities * ENTITY_BYTES + cameras * CAMERA_BYTES,
		"invalid state length"
	);
	Ok(())
}

/// Stateful delta filter for a 30 Hz producer. The comparison is against the last value sent,
/// rather than the last value observed, so sub-threshold motion accumulates until it is emitted.
#[derive(Default)]
pub struct StateEncoder {
	revision: Option<u32>,
	last_keyframe_us: Option<u64>,
	entities: HashMap<u32, EntityPose>,
	cameras: HashMap<u16, CameraPose>,
}

impl StateEncoder {
	pub fn encode(&mut self, input: &StateFrame) -> Result<Vec<u8>> {
		let keyframe = input.keyframe
			|| self.revision != Some(input.revision)
			|| self.entities.is_empty()
			|| self
				.last_keyframe_us
				.is_none_or(|last| input.timestamp_us.saturating_sub(last) >= 1_000_000);
		let entities = if keyframe {
			input.entities.clone()
		} else {
			input
				.entities
				.iter()
				.copied()
				.filter(|next| changed_entity(self.entities.get(&next.id), next))
				.collect()
		};
		let cameras = if keyframe {
			input.cameras.clone()
		} else {
			input
				.cameras
				.iter()
				.copied()
				.filter(|next| changed_camera(self.cameras.get(&next.index), next))
				.collect()
		};
		for entity in &entities {
			self.entities.insert(entity.id, *entity);
		}
		for camera in &cameras {
			self.cameras.insert(camera.index, *camera);
		}
		self.revision = Some(input.revision);
		if keyframe {
			self.last_keyframe_us = Some(input.timestamp_us);
		}
		encode_state(&StateFrame {
			revision: input.revision,
			timestamp_us: input.timestamp_us,
			keyframe,
			entities,
			cameras,
		})
	}
}

fn changed_entity(previous: Option<&EntityPose>, next: &EntityPose) -> bool {
	let Some(previous) = previous else { return true };
	let distance = previous
		.pose
		.pos
		.into_iter()
		.zip(next.pose.pos)
		.map(|(a, b)| f64::from(a - b).powi(2))
		.sum::<f64>()
		.sqrt();
	distance > 0.0005
		|| rotation_degrees(previous.pose.quat, next.pose.quat) > 0.05
		|| previous.pose.uniform_scale != next.pose.uniform_scale
		|| previous.pose.flags != next.pose.flags
}

fn changed_camera(previous: Option<&CameraPose>, next: &CameraPose) -> bool {
	let Some(previous) = previous else { return true };
	let distance = previous
		.pos
		.into_iter()
		.zip(next.pos)
		.map(|(a, b)| f64::from(a - b).powi(2))
		.sum::<f64>()
		.sqrt();
	distance > 0.0005
		|| rotation_degrees(previous.quat, next.quat) > 0.05
		|| previous.flags != next.flags
		|| previous.fov_deg != next.fov_deg
		|| previous.near != next.near
		|| previous.far != next.far
}

fn rotation_degrees(first: [f32; 4], second: [f32; 4]) -> f64 {
	let normalize = |q: [f32; 4]| {
		let n = q.into_iter().map(f64::from).map(|v| v * v).sum::<f64>().sqrt();
		q.map(|v| f64::from(v) / n)
	};
	let a = normalize(first);
	let b = normalize(second);
	let dot = a.into_iter().zip(b).map(|(x, y)| x * y).sum::<f64>().abs().min(1.0);
	2.0 * dot.acos().to_degrees()
}

#[cfg(test)]
mod test {
	use super::*;

	#[test]
	fn fixture_keyframe_has_the_documented_shape() {
		let bytes = include_bytes!("../../../../stage/fixtures/state-keyframe.bin");
		validate_state(bytes).unwrap();
		assert_eq!(bytes.len(), HEADER_BYTES + 4 * ENTITY_BYTES + 2 * CAMERA_BYTES);
	}

	#[test]
	fn fixture_keyframe_round_trips_byte_for_byte() {
		let frame = StateFrame {
			revision: 1,
			timestamp_us: 4_295_067_296,
			keyframe: true,
			entities: vec![
				EntityPose {
					id: 2,
					pose: Pose {
						pos: [1.0, 0.5, 0.0],
						quat: [0.0, 0.0, 0.0, 1.0],
						uniform_scale: 0.5,
						flags: 1,
					},
				},
				EntityPose {
					id: 3,
					pose: Pose {
						pos: [1.25, 0.5, 0.0],
						quat: [
							0.0,
							0.0,
							std::f32::consts::FRAC_1_SQRT_2,
							std::f32::consts::FRAC_1_SQRT_2,
						],
						uniform_scale: 1.0,
						flags: 1,
					},
				},
				EntityPose {
					id: 4,
					pose: Pose {
						pos: [-2.0, 0.0, 1.0],
						quat: [0.0, 0.0, 0.0, 1.0],
						uniform_scale: 1.0,
						flags: 1,
					},
				},
				EntityPose {
					id: 65537,
					pose: Pose {
						pos: [3.0, 0.0, -1.0],
						quat: [0.0, 0.0, 0.0, 1.0],
						uniform_scale: 1.0,
						flags: 1,
					},
				},
			],
			cameras: vec![
				CameraPose {
					index: 0,
					flags: 1,
					pos: [0.0, 2.0, 4.0],
					quat: [0.0, 0.0, 0.0, 1.0],
					fov_deg: 60.0,
					near: 0.125,
					far: 100.0,
				},
				CameraPose {
					index: 2,
					flags: 0,
					pos: [-2.0, 0.5, 0.75],
					quat: [0.0, 0.0, 0.0, 1.0],
					fov_deg: 60.0,
					near: 0.125,
					far: 100.0,
				},
			],
		};
		let expected = include_bytes!("../../../../stage/fixtures/state-keyframe.bin");
		assert_eq!(encode_state(&frame).unwrap(), expected);
	}

	#[test]
	fn fixture_delta_round_trips_byte_for_byte() {
		let mut encoder = StateEncoder::default();
		let keyframe = StateFrame {
			revision: 1,
			timestamp_us: 4_295_067_296,
			keyframe: true,
			entities: vec![EntityPose {
				id: 4,
				pose: Pose {
					pos: [-2.0, 0.0, 1.0],
					quat: [0.0, 0.0, 0.0, 1.0],
					uniform_scale: 1.0,
					flags: 1,
				},
			}],
			cameras: vec![CameraPose {
				index: 2,
				flags: 0,
				pos: [-2.0, 0.5, 0.75],
				quat: [0.0, 0.0, 0.0, 1.0],
				fov_deg: 60.0,
				near: 0.125,
				far: 100.0,
			}],
		};
		encoder.encode(&keyframe).unwrap();
		let delta = StateFrame {
			revision: 1,
			timestamp_us: 4_295_100_629,
			keyframe: false,
			entities: vec![EntityPose {
				id: 4,
				pose: Pose {
					pos: [-2.0, 0.0, 0.875],
					quat: [0.0, -0.5, 0.0, 0.8660254],
					uniform_scale: 1.0,
					flags: 1,
				},
			}],
			cameras: vec![CameraPose {
				index: 2,
				flags: 0,
				pos: [-1.75, 0.5, 0.625],
				quat: [
					0.0,
					-std::f32::consts::FRAC_1_SQRT_2,
					0.0,
					std::f32::consts::FRAC_1_SQRT_2,
				],
				fov_deg: 60.0,
				near: 0.125,
				far: 100.0,
			}],
		};
		assert_eq!(
			encoder.encode(&delta).unwrap(),
			include_bytes!("../../../../stage/fixtures/state-delta.bin")
		);
	}

	#[test]
	fn rejects_trailing_bytes() {
		let mut bytes = include_bytes!("../../../../stage/fixtures/state-keyframe.bin").to_vec();
		bytes.push(0);
		assert!(validate_state(&bytes).is_err());
	}

	#[test]
	fn quantization_uses_signed_ties_away_from_zero() {
		assert_eq!(quantize(0.5 / 32767.0), 1);
		assert_eq!(quantize(-0.5 / 32767.0), -1);
	}
}
