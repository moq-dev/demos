use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

pub const VERSION: u8 = 1;
pub const MAX_ENTITIES: usize = 4096;
pub const MAX_CAMERAS: usize = 64;
pub const HEADER_BYTES: usize = 20;
pub const ENTITY_BYTES: usize = 32;
pub const CAMERA_BYTES: usize = 36;
/// At 30 Hz (33,333 us/frame), firing one tick before 1 s keeps keyframes at least once per second.
const KEYFRAME_INTERVAL_US: u64 = 1_000_000 - 33_333;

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

fn quaternion<T: Into<f64>>(quat: [T; 4]) -> Result<[f64; 4]> {
	let q = quat.map(Into::into);
	let norm = q.iter().map(|v| v * v).sum::<f64>().sqrt();
	ensure!(norm > 0.0 && norm.is_finite(), "invalid quaternion");
	Ok(q.map(|v| v / norm))
}

fn quantize(value: f64) -> i16 {
	let scaled = value * 32767.0;
	scaled.round().clamp(-32767.0, 32767.0) as i16
}

fn put_pos_quat(out: &mut Vec<u8>, pos: [f32; 3], quat: [f32; 4]) -> Result<()> {
	ensure!(finite(&pos), "invalid position");
	out.extend(pos.into_iter().flat_map(f32::to_le_bytes));
	for component in quaternion(quat)? {
		out.extend(quantize(component).to_le_bytes());
	}
	Ok(())
}

fn put_pose(out: &mut Vec<u8>, pose: &Pose) -> Result<()> {
	ensure!(
		pose.uniform_scale.is_finite() && pose.uniform_scale > 0.0 && pose.flags & !1 == 0,
		"invalid entity pose"
	);
	put_pos_quat(out, pose.pos, pose.quat)?;
	out.extend(pose.uniform_scale.to_le_bytes());
	out.extend(pose.flags.to_le_bytes());
	Ok(())
}

/// Encode one Stage v1 state message. Records are intentionally written in caller order so the
/// manifest order and the keyframe streamed set remain observable and deterministic.
pub fn encode_state(frame: &StateFrame) -> Result<Vec<u8>> {
	validate(frame)?;
	pack(frame)
}

fn validate(frame: &StateFrame) -> Result<()> {
	ensure!(frame.entities.len() <= MAX_ENTITIES, "too many entities");
	ensure!(frame.cameras.len() <= MAX_CAMERAS, "too many cameras");
	ensure!(frame.revision > 0, "invalid manifest revision");
	ensure!(
		frame.cameras.iter().filter(|c| c.flags != 0).count() <= 1,
		"multiple directors"
	);
	ensure!(
		frame.entities.iter().map(|e| e.id).collect::<HashSet<_>>().len() == frame.entities.len(),
		"duplicate entity id"
	);
	ensure!(
		frame.cameras.iter().map(|c| c.index).collect::<HashSet<_>>().len() == frame.cameras.len(),
		"duplicate camera index"
	);
	// Check before delta suppression. NaN comparisons and degenerate
	// rotations otherwise look indistinguishable from no movement.
	for (pos, quat) in frame
		.entities
		.iter()
		.map(|e| (&e.pose.pos, &e.pose.quat))
		.chain(frame.cameras.iter().map(|c| (&c.pos, &c.quat)))
	{
		ensure!(finite(pos) && finite(quat) && *quat != [0.; 4], "invalid pose");
	}
	Ok(())
}

fn pack(frame: &StateFrame) -> Result<Vec<u8>> {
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
		ensure!(usize::from(camera.index) < MAX_CAMERAS, "invalid camera index");
		out.extend(camera.index.to_le_bytes());
		out.extend(camera.flags.to_le_bytes());
		put_pos_quat(&mut out, camera.pos, camera.quat)?;
		out.extend(camera.fov_deg.to_le_bytes());
		out.extend(camera.near.to_le_bytes());
		out.extend(camera.far.to_le_bytes());
	}
	Ok(out)
}

/// Reads little-endian fields from a message whose length is already checked.
struct Fields<'a>(&'a [u8]);

impl Fields<'_> {
	fn take<const N: usize>(&mut self) -> [u8; N] {
		let (head, tail) = self.0.split_first_chunk().expect("state length is checked");
		self.0 = tail;
		*head
	}

	fn u16(&mut self) -> u16 {
		u16::from_le_bytes(self.take())
	}

	fn u32(&mut self) -> u32 {
		u32::from_le_bytes(self.take())
	}

	fn f32(&mut self) -> Result<f32> {
		let value = f32::from_le_bytes(self.take());
		ensure!(value.is_finite(), "non-finite state value");
		Ok(value)
	}

	fn pos(&mut self) -> Result<[f32; 3]> {
		Ok([self.f32()?, self.f32()?, self.f32()?])
	}

	fn quat(&mut self) -> Result<[f32; 4]> {
		let packed = [(); 4].map(|()| i16::from_le_bytes(self.take()));
		ensure!(!packed.contains(&i16::MIN), "invalid packed quaternion");
		Ok(quaternion(packed.map(f32::from))?.map(|v| v as f32))
	}
}

/// Decode one complete Stage v1 state message against its manifest's entity IDs and camera count.
pub fn decode_state(bytes: &[u8], known: &HashSet<u32>, camera_count: usize) -> Result<StateFrame> {
	ensure!(bytes.len() >= HEADER_BYTES, "state frame is truncated");
	let mut fields = Fields(bytes);
	let [version, flags] = fields.take();
	ensure!(version == VERSION, "unsupported state version");
	ensure!(flags & !1 == 0 && fields.u16() == 0, "invalid state flags");
	let revision = fields.u32();
	ensure!(revision > 0, "invalid manifest revision");
	let timestamp_us = u64::from_le_bytes(fields.take());
	let entities = usize::from(fields.u16());
	let cameras = usize::from(fields.u16());
	ensure!(
		entities <= MAX_ENTITIES && cameras <= MAX_CAMERAS,
		"state count exceeds limit"
	);
	ensure!(
		bytes.len() == HEADER_BYTES + entities * ENTITY_BYTES + cameras * CAMERA_BYTES,
		"invalid state length"
	);
	let mut frame = StateFrame {
		revision,
		timestamp_us,
		keyframe: flags & 1 != 0,
		entities: Vec::with_capacity(entities),
		cameras: Vec::with_capacity(cameras),
	};
	let mut ids = HashSet::new();
	for _ in 0..entities {
		let id = fields.u32();
		ensure!(known.contains(&id), "unknown entity id");
		ensure!(ids.insert(id), "duplicate entity id");
		let pose = Pose {
			pos: fields.pos()?,
			quat: fields.quat()?,
			uniform_scale: fields.f32()?,
			flags: fields.u32(),
		};
		ensure!(
			pose.uniform_scale > 0.0 && pose.flags & !1 == 0,
			"invalid entity record"
		);
		frame.entities.push(EntityPose { id, pose });
	}
	let mut indices = HashSet::new();
	for _ in 0..cameras {
		let index = fields.u16();
		ensure!(usize::from(index) < camera_count, "unknown camera index");
		ensure!(indices.insert(index), "duplicate camera index");
		let camera = CameraPose {
			index,
			flags: fields.u16(),
			pos: fields.pos()?,
			quat: fields.quat()?,
			fov_deg: fields.f32()?,
			near: fields.f32()?,
			far: fields.f32()?,
		};
		ensure!(camera.flags & !1 == 0, "invalid camera flags");
		ensure!(
			camera.fov_deg > 0.0 && camera.fov_deg < 180.0 && camera.near > 0.0 && camera.near < camera.far,
			"invalid camera projection"
		);
		frame.cameras.push(camera);
	}
	ensure!(
		frame.cameras.iter().filter(|c| c.flags != 0).count() <= 1,
		"multiple directors"
	);
	Ok(frame)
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
			|| self
				.last_keyframe_us
				.is_none_or(|last| input.timestamp_us.saturating_sub(last) >= KEYFRAME_INTERVAL_US);
		validate(input)?;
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
		let frame = StateFrame {
			revision: input.revision,
			timestamp_us: input.timestamp_us,
			keyframe,
			entities,
			cameras,
		};
		let bytes = pack(&frame)?;
		// Commit only after every record has been encoded successfully.
		if keyframe {
			self.entities.clear();
			self.cameras.clear();
			self.last_keyframe_us = Some(input.timestamp_us);
			self.revision = Some(input.revision);
		}
		self.entities.extend(frame.entities.into_iter().map(|e| (e.id, e)));
		self.cameras.extend(frame.cameras.into_iter().map(|c| (c.index, c)));
		Ok(bytes)
	}
}

fn changed_entity(previous: Option<&EntityPose>, next: &EntityPose) -> bool {
	let Some(previous) = previous else { return true };
	let distance = previous
		.pose
		.pos
		.into_iter()
		.zip(next.pose.pos)
		.map(|(a, b)| (f64::from(a) - f64::from(b)).powi(2))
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
		.map(|(a, b)| (f64::from(a) - f64::from(b)).powi(2))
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
pub(crate) mod test {
	use super::*;

	fn fixture(file: &str) -> Vec<u8> {
		let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/");
		std::fs::read(format!("{root}{file}")).unwrap()
	}

	fn json(file: &str) -> serde_json::Value {
		serde_json::from_slice(&fixture(file)).unwrap()
	}

	fn decode(bytes: &[u8]) -> Result<StateFrame> {
		let manifest = json("manifest.json");
		let ids = manifest["entities"].as_array().unwrap().iter();
		let ids = ids.map(|e| e["id"].as_u64().unwrap() as u32).collect();
		decode_state(bytes, &ids, manifest["cameras"].as_array().unwrap().len())
	}

	#[test]
	fn decodes_every_valid_fixture() {
		let vectors = json("state-vectors.json");
		for name in ["keyframe", "delta"] {
			let vector = &vectors[name];
			let bytes = fixture(vector["file"].as_str().unwrap());
			let frame = decode(&bytes).unwrap();
			assert_eq!(frame.revision, vector["header"]["manifestRevision"]);
			assert_eq!(frame.timestamp_us, vector["header"]["timestampUs"]);
			assert_eq!(u64::from(frame.keyframe), vector["header"]["flags"]);
			// The vectors name their fields as serde does, plus the packed quatI16.
			let entities: Vec<EntityPose> = serde_json::from_value(vector["entities"].clone()).unwrap();
			let cameras: Vec<CameraPose> = serde_json::from_value(vector["cameras"].clone()).unwrap();
			assert_eq!(frame.entities, entities);
			assert_eq!(frame.cameras, cameras);
			assert_eq!(encode_state(&frame).unwrap(), bytes);
		}
	}

	#[test]
	fn rejects_multiple_directors() {
		let mut frame = decode(&fixture("state-keyframe.bin")).unwrap();
		let mut bytes = encode_state(&frame).unwrap();
		let second = HEADER_BYTES + frame.entities.len() * ENTITY_BYTES + CAMERA_BYTES;
		bytes[second + 2] = 1;
		assert!(decode(&bytes).is_err());
		frame.cameras[1].flags = 1;
		assert!(encode_state(&frame).is_err());
	}

	#[test]
	fn rejects_every_hostile_fixture() {
		let vectors = json("state-vectors.json");
		let rows = vectors["invalid"].as_array().unwrap();
		assert!(!rows.is_empty());
		for (index, row) in rows.iter().enumerate() {
			let bytes = match row["file"].as_str() {
				Some(file) => fixture(file),
				None => hex::decode(row["hex"].as_str().unwrap()).unwrap(),
			};
			assert!(decode(&bytes).is_err(), "accepted row {index}: {}", row["reason"]);
		}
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
	fn quantization_uses_signed_ties_away_from_zero() {
		assert_eq!(quantize(0.5 / 32767.0), 1);
		assert_eq!(quantize(-0.5 / 32767.0), -1);
	}

	use proptest::prelude::*;
	use proptest::test_runner::RngSeed;

	/// A fixed seed keeps `just ci` repeatable. PROPTEST_CASES and PROPTEST_RNG_SEED widen it.
	pub(crate) fn config() -> ProptestConfig {
		ProptestConfig {
			failure_persistence: None,
			rng_seed: match ProptestConfig::default().rng_seed {
				RngSeed::Random => RngSeed::Fixed(1),
				chosen => chosen,
			},
			..ProptestConfig::default()
		}
	}

	fn finite32() -> impl Strategy<Value = f32> {
		any::<f32>().prop_filter("finite", |v| v.is_finite())
	}

	fn positive() -> impl Strategy<Value = f32> {
		finite32().prop_map(f32::abs).prop_filter("positive", |v| *v > 0.0)
	}

	fn rotation() -> impl Strategy<Value = [f32; 4]> {
		prop_oneof![
			[-1f32..=1.0, -1f32..=1.0, -1f32..=1.0, -1f32..=1.0],
			[finite32(), finite32(), finite32(), finite32()]
		]
		.prop_filter("nonzero", |quat| quat.iter().any(|v| *v != 0.0))
	}

	prop_compose! {
		fn entity()(
			id in any::<u32>(),
			pos in [finite32(), finite32(), finite32()],
			quat in rotation(),
			uniform_scale in positive(),
			flags in 0..=1u32,
		) -> EntityPose {
			EntityPose { id, pose: Pose { pos, quat, uniform_scale, flags } }
		}
	}

	prop_compose! {
		fn camera()(
			index in 0..MAX_CAMERAS as u16,
			pos in [finite32(), finite32(), finite32()],
			quat in rotation(),
			fov_deg in 1f32..179.0,
			(near, far) in (positive(), positive())
				.prop_map(|(a, b)| (a.min(b), a.max(b)))
				.prop_filter("a clip range", |(near, far)| near < far),
		) -> CameraPose {
			CameraPose { index, flags: 0, pos, quat, fov_deg, near, far }
		}
	}

	prop_compose! {
		fn state()(
			revision in 1..=u32::MAX,
			timestamp_us in any::<u64>(),
			keyframe in any::<bool>(),
			mut entities in prop::collection::vec(entity(), 0..8),
			mut cameras in prop::collection::vec(camera(), 0..8),
			director in 0..16usize,
		) -> StateFrame {
			let (mut ids, mut indices) = (HashSet::new(), HashSet::new());
			entities.retain(|e| ids.insert(e.id));
			cameras.retain(|c| indices.insert(c.index));
			if let Some(camera) = cameras.get_mut(director) {
				camera.flags = 1;
			}
			StateFrame { revision, timestamp_us, keyframe, entities, cameras }
		}
	}

	fn ids(frame: &StateFrame) -> HashSet<u32> {
		frame.entities.iter().map(|e| e.id).collect()
	}

	/// The largest component error in the packed rotation of `quat`.
	fn rotation_error(quat: [f32; 4], decoded: [f32; 4]) -> f64 {
		let unit = quaternion(quat).unwrap();
		let errors = unit.into_iter().zip(decoded).map(|(a, b)| (a - f64::from(b)).abs());
		errors.fold(0.0, f64::max)
	}

	proptest! {
		#![proptest_config(config())]

		#[test]
		fn rejection_preserves_baseline(e in entity(), c in camera(), key in any::<bool>(), fault in 0..9u8) {
			let mut encoder = StateEncoder::default();
			let frame = StateFrame { revision: 1, timestamp_us: 0, keyframe: false, entities: vec![e], cameras: vec![c] };
			encoder.encode(&frame).unwrap();
			let mut bad = frame.clone();
			bad.keyframe = key;
			bad.timestamp_us = 100;
			if key { bad.revision = 2; }
			match fault {
				0 => bad.entities[0].pose.pos[0] = f32::NAN,
				1 => bad.entities[0].pose.quat = [0.;4],
				2 => bad.cameras[0].pos[1] = f32::NAN,
				3 => bad.cameras[0].quat = [0.;4],
				4 => bad.cameras[0].quat[3] = f32::INFINITY,
				5 => bad.entities[0].pose.quat[1] = f32::NAN,
				6 => bad.entities.push(e),
				7 => bad.cameras.push(c),
				_ => {
					bad.entities[0].pose.flags ^= 1;
					bad.cameras[0].far = c.near;
				}
			}
			prop_assert!(encoder.encode(&bad).is_err());
			prop_assert_eq!(encoder.revision, Some(1));
			prop_assert_eq!(encoder.last_keyframe_us, Some(0));
			prop_assert_eq!(encoder.entities.get(&e.id), Some(&e));
			prop_assert_eq!(encoder.cameras.get(&c.index), Some(&c));
			let bytes = encoder.encode(&frame).unwrap();
			prop_assert_eq!(bytes.len(), HEADER_BYTES);
		}

		#[test]
		fn any_valid_frame_round_trips(frame in state()) {
			let bytes = encode_state(&frame).unwrap();
			let mut decoded = decode_state(&bytes, &ids(&frame), MAX_CAMERAS).unwrap();
			// Everything but the packed rotation is exact.
			for (sent, read) in frame.entities.iter().zip(&mut decoded.entities) {
				prop_assert!(rotation_error(sent.pose.quat, read.pose.quat) < 1.5 / 32767.0);
				read.pose.quat = sent.pose.quat;
			}
			for (sent, read) in frame.cameras.iter().zip(&mut decoded.cameras) {
				prop_assert!(rotation_error(sent.quat, read.quat) < 1.5 / 32767.0);
				read.quat = sent.quat;
			}
			prop_assert_eq!(decoded, frame);
		}

		#[test]
		fn negating_a_rotation_negates_its_components(quat in rotation()) {
			let pack = |quat| quaternion(quat).unwrap().map(quantize);
			prop_assert_eq!(pack(quat.map(|v| -v)), pack(quat).map(|v| -v));
		}

		#[test]
		fn hostile_bytes_never_panic_and_accepted_ones_are_valid(
			frame in state(),
			edits in prop::collection::vec((any::<prop::sample::Index>(), any::<u8>()), 0..4),
			cut in prop::option::of(any::<prop::sample::Index>()),
			tail in prop::collection::vec(any::<u8>(), 0..3),
		) {
			let mut bytes = encode_state(&frame).unwrap();
			let length = bytes.len();
			for (at, value) in edits {
				bytes[at.index(length)] = value;
			}
			if let Some(cut) = cut {
				bytes.truncate(cut.index(length));
			}
			bytes.extend(tail);
			if let Ok(decoded) = decode_state(&bytes, &ids(&frame), MAX_CAMERAS) {
				let again = encode_state(&decoded).unwrap();
				prop_assert_eq!(again.len(), bytes.len());
				prop_assert_eq!(&again[..HEADER_BYTES], &bytes[..HEADER_BYTES]);
			}
		}

		#[test]
		fn no_prefix_or_extension_of_a_frame_is_a_frame(
			frame in state(), cut in any::<prop::sample::Index>(), extra in any::<u8>()
		) {
			let mut bytes = encode_state(&frame).unwrap();
			prop_assert!(decode_state(&bytes[..cut.index(bytes.len())], &ids(&frame), MAX_CAMERAS).is_err());
			bytes.push(extra);
			prop_assert!(decode_state(&bytes, &ids(&frame), MAX_CAMERAS).is_err());
		}

		/// However small the steps, what a viewer holds never drifts past the send thresholds.
		#[test]
		fn deltas_never_drift(
			steps in prop::collection::vec(([-0.0004f32..0.0004, -0.0004f32..0.0004], -0.03f64..0.03, any::<bool>()), 1..40)
		) {
			let mut encoder = StateEncoder::default();
			let mut pose = Pose { pos: [0.0; 3], quat: [0.0, 0.0, 0.0, 1.0], uniform_scale: 1.0, flags: 1 };
			let (mut held, mut degrees) = (pose, 0.0);
			for (tick, ([dx, dz], turn, flip)) in steps.into_iter().enumerate() {
				degrees += turn;
				pose.pos = [pose.pos[0] + dx, 0.0, pose.pos[2] + dz];
				let half = f64::to_radians(degrees / 2.0);
				pose.quat = [0.0, half.sin() as f32, 0.0, half.cos() as f32].map(|v| if flip { -v } else { v });
				let entities = vec![EntityPose { id: 7, pose }];
				let input = StateFrame { revision: 1, timestamp_us: tick as u64, keyframe: false, entities, cameras: vec![] };
				let bytes = encoder.encode(&input).unwrap();
				let sent = decode_state(&bytes, &HashSet::from([7]), 0).unwrap();
				prop_assert_eq!(sent.keyframe, tick == 0);
				if let Some(entity) = sent.entities.first() {
					held = entity.pose;
				}
				let distance = pose.pos.into_iter().zip(held.pos).map(|(a, b)| (f64::from(a) - f64::from(b)).powi(2));
				prop_assert!(distance.sum::<f64>().sqrt() <= 0.0005);
				// Allow the angle that packing itself loses.
				prop_assert!(rotation_degrees(pose.quat, held.quat) <= 0.05 + 0.006);
			}
		}
	}

	#[test]
	fn refuses_a_rotation_beyond_binary32() {
		for scale in [1e200, 1e-200] {
			let pose: Pose =
				serde_json::from_value(serde_json::json!({"pos":[0,0,0],"quat":[scale,-scale,scale,-scale]})).unwrap();
			let entities = vec![EntityPose { id: 1, pose }];
			let frame = StateFrame {
				revision: 1,
				timestamp_us: 0,
				keyframe: true,
				entities,
				cameras: vec![],
			};
			assert!(encode_state(&frame).is_err());
		}
	}

	#[test]
	fn rejects_a_camera_no_manifest_can_hold() {
		let mut frame = decode(&fixture("state-keyframe.bin")).unwrap();
		frame.cameras[1].index = MAX_CAMERAS as u16;
		assert!(encode_state(&frame).is_err());
	}

	#[test]
	fn a_keyframe_forgets_what_it_leaves_out() {
		let mut frame = decode(&fixture("state-keyframe.bin")).unwrap();
		let mut encoder = StateEncoder::default();
		encoder.encode(&frame).unwrap();
		let all = std::mem::take(&mut frame.entities);
		encoder.encode(&frame).unwrap();
		(frame.entities, frame.keyframe) = (all.clone(), false);
		let sent = decode(&encoder.encode(&frame).unwrap()).unwrap();
		assert!(!sent.keyframe);
		assert_eq!(sent.entities.len(), all.len());
	}

	#[test]
	fn periodic_keyframe_fires_within_one_second_at_30hz() {
		let mut frame = decode(&fixture("state-keyframe.bin")).unwrap();
		frame.timestamp_us = 0;
		frame.keyframe = false;
		let mut encoder = StateEncoder::default();
		assert!(decode(&encoder.encode(&frame).unwrap()).unwrap().keyframe);
		frame.timestamp_us = KEYFRAME_INTERVAL_US - 1;
		assert!(!decode(&encoder.encode(&frame).unwrap()).unwrap().keyframe);
		frame.timestamp_us = KEYFRAME_INTERVAL_US;
		assert!(decode(&encoder.encode(&frame).unwrap()).unwrap().keyframe);
		frame.timestamp_us = KEYFRAME_INTERVAL_US + 30 * 33_333;
		assert!(decode(&encoder.encode(&frame).unwrap()).unwrap().keyframe);
	}
}
