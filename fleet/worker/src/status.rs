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
	#[serde(skip_serializing_if = "Vec::is_empty")]
	pub sensors: Vec<Sensor>,
	pub pose: Position,
	pub lease: Lease<'a>,
}

#[derive(Debug, Serialize)]
pub struct Sensor {
	pub id: &'static str,
	pub active: bool,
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
	pub cmd_seq: Option<u64>,
	pub cmd_sent_ms: Option<u64>,
}

#[cfg(test)]
mod tests {
	use super::*;
	use proptest::prelude::*;
	use serde_json::{Value, json};

	const POSE: Position = Position {
		x: 1.5,
		y: 0.,
		z: -2.25,
		yaw: 0.5,
		pitch: 0.,
		roll: -0.125,
		speed: 3.,
	};
	const FREE: Lease = Lease {
		mode: Mode::Autonomous,
		driver_id: None,
		cmd_seq: None,
		cmd_sent_ms: None,
	};

	/// Compare numbers by value, since JavaScript does not tell 3 from 3.0.
	fn normalize(value: Value) -> Value {
		match value {
			Value::Number(number) if number.is_f64() => {
				let float = number.as_f64().unwrap();
				if float.fract() == 0. && float.abs() < 1e15 {
					json!(float as i64)
				} else {
					number.into()
				}
			}
			Value::Array(items) => items.into_iter().map(normalize).collect(),
			Value::Object(fields) => fields.into_iter().map(|(key, value)| (key, normalize(value))).collect(),
			value => value,
		}
	}

	#[test]
	fn golden_snapshots_encode_exactly() {
		let camera = |id, video_state| Camera { id, video_state };
		let agent = |id, kind, cameras, lease| Agent {
			id,
			kind,
			cameras,
			pose: POSE,
			sensors: if kind == AgentKind::Car {
				vec![Sensor {
					id: "lidar",
					active: true,
				}]
			} else {
				vec![]
			},
			lease,
		};
		let fleet = Snapshot {
			version: 1,
			seq: 4,
			timestamp_us: 133_332,
			parked: false,
			capacity: Capacity {
				hd_active: 1,
				hd_max: None,
				sd_active: 2,
				sd_max: Some(16),
				degraded: true,
			},
			agents: vec![
				agent(
					"car-1",
					AgentKind::Car,
					vec![camera("front", VideoState::Ok), camera("rear", VideoState::SdFallback)],
					Lease {
						mode: Mode::Piloted,
						driver_id: Some("ann"),
						cmd_seq: Some((1 << 53) - 1),
						cmd_sent_ms: Some(1000),
					},
				),
				agent(
					"robot-1",
					AgentKind::Robot,
					vec![camera("front", VideoState::Unavailable)],
					Lease {
						mode: Mode::Piloted,
						driver_id: Some("bob"),
						..FREE
					},
				),
				agent("drone-1", AgentKind::Drone, vec![], FREE),
			],
		};
		let parked = Snapshot {
			version: 1,
			seq: 5,
			timestamp_us: 133_332,
			parked: true,
			capacity: Capacity::default(),
			agents: vec![],
		};
		let fixtures: Value = serde_json::from_str(include_str!("../../fixtures/status.json")).unwrap();
		let encoded = [fleet, parked].map(|snapshot| normalize(serde_json::to_value(snapshot).unwrap()));
		assert_eq!(json!(encoded), fixtures["valid"]);
	}

	proptest! {
		#![proptest_config(crate::proptest_config())]

		/// serde_json writes a non-finite number as null, which the viewer refuses along with the whole fleet.
		#[test]
		fn any_pose_the_simulator_can_send_stays_a_number(
			values in prop::array::uniform7(any::<f64>().prop_filter("finite", |v| v.is_finite()))
		) {
			let [x, y, z, yaw, pitch, roll, speed] = values;
			let pose = serde_json::to_value(Position { x, y, z, yaw, pitch, roll, speed }).unwrap();
			let written: Vec<_> = ["x", "y", "z", "yaw", "pitch", "roll", "speed"].map(|key| pose[key].as_f64()).into();
			prop_assert_eq!(written, values.map(Some).to_vec());
		}
	}
}
