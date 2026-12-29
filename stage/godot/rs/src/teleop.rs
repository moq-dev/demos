use anyhow::{Result, ensure};
use moq_demos_common::LeaseCommand;
use serde_json::Value;

use crate::protocol::{CommandKind, Timestamp};

const MAX_SEQUENCE: u64 = 9_007_199_254_740_991;

#[derive(Clone, Debug, PartialEq)]
pub enum SanitizedCommand {
	IkTarget { x: f64, y: f64, z: f64, gripper: f64 },
	Drive { linear: f64, angular: f64 },
	Estop,
	ResetEstop,
	Respawn,
}

impl SanitizedCommand {
	pub fn lease_key(&self) -> LeaseCommand<String> {
		match self {
			Self::IkTarget { .. } | Self::Drive { .. } => LeaseCommand::Motion(format!("{self:?}")),
			Self::Estop => LeaseCommand::Estop,
			Self::ResetEstop => LeaseCommand::ResetEstop,
			Self::Respawn => LeaseCommand::Respawn,
		}
	}
}

pub fn sanitize(
	kind: CommandKind,
	values: &Value,
	sequence: u64,
	timestamps: &[Timestamp],
) -> Result<SanitizedCommand> {
	ensure!(sequence > 0 && sequence <= MAX_SEQUENCE, "invalid command sequence");
	ensure!(
		timestamps.len() == 1 && timestamps[0].label == "sent",
		"exactly one sent timestamp is required"
	);
	let number = |name: &str| -> Result<f64> {
		let value = values
			.get(name)
			.and_then(Value::as_f64)
			.ok_or_else(|| anyhow::anyhow!("{name} must be numeric"))?;
		ensure!(value.is_finite(), "{name} must be finite");
		Ok(value)
	};
	let object = values
		.as_object()
		.ok_or_else(|| anyhow::anyhow!("command values must be an object"))?;
	let allowed = match kind {
		CommandKind::IkTarget => ["x", "y", "z", "gripper"].as_slice(),
		CommandKind::Drive => ["linear", "angular"].as_slice(),
		CommandKind::Estop | CommandKind::ResetEstop | CommandKind::Respawn => [].as_slice(),
	};
	ensure!(
		object.keys().all(|key| allowed.contains(&key.as_str())),
		"unknown command field"
	);
	Ok(match kind {
		CommandKind::IkTarget => SanitizedCommand::IkTarget {
			x: number("x")?,
			y: number("y")?,
			z: number("z")?,
			gripper: number("gripper")?.clamp(0.0, 1.0),
		},
		CommandKind::Drive => SanitizedCommand::Drive {
			linear: number("linear")?.clamp(-1.0, 1.0),
			angular: number("angular")?.clamp(-1.0, 1.0),
		},
		CommandKind::Estop => {
			ensure!(
				values.as_object().is_some_and(|v| v.is_empty()),
				"estop values must be empty"
			);
			SanitizedCommand::Estop
		}
		CommandKind::ResetEstop => {
			ensure!(
				values.as_object().is_some_and(|v| v.is_empty()),
				"reset_estop values must be empty"
			);
			SanitizedCommand::ResetEstop
		}
		CommandKind::Respawn => {
			ensure!(
				values.as_object().is_some_and(|v| v.is_empty()),
				"respawn values must be empty"
			);
			SanitizedCommand::Respawn
		}
	})
}

#[cfg(test)]
mod test {
	use super::*;

	fn sent() -> Vec<Timestamp> {
		vec![Timestamp {
			label: "sent".into(),
			ts: 1,
		}]
	}

	#[test]
	fn drive_axes_are_clamped() {
		assert_eq!(
			sanitize(
				CommandKind::Drive,
				&serde_json::json!({"linear":4,"angular":-3}),
				1,
				&sent()
			)
			.unwrap(),
			SanitizedCommand::Drive {
				linear: 1.0,
				angular: -1.0
			}
		);
	}

	#[test]
	fn timestamps_and_sequence_are_required() {
		assert!(
			sanitize(
				CommandKind::Drive,
				&serde_json::json!({"linear":0,"angular":0}),
				0,
				&sent()
			)
			.is_err()
		);
		assert!(sanitize(CommandKind::Drive, &serde_json::json!({"linear":0,"angular":0}), 1, &[]).is_err());
	}
}
