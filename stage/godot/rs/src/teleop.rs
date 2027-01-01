//! ViewerFollower orders inputs per publication. Only the engine loop mutates
//! leases, so input, departures, expiry and status echoes stay ordered.
use anyhow::{Result, ensure};
use kio::clock::Instant;
use moq_demos_common::{AcceptResult, Departure, ExclusiveLease, LeaseCommand, Viewer, ViewerHandler};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{collections::HashMap, sync::Arc, time::Duration};
use tokio::sync::mpsc;

const SAFE: u64 = (1 << 53) - 1;

// A JSON number such as 1.0 has the same value as 1 in the web schema.
fn safe_integer<'de, D: serde::Deserializer<'de>>(d: D) -> Result<u64, D::Error> {
	let n = f64::deserialize(d)?;
	if n.fract() != 0. || !(0.0..=SAFE as f64).contains(&n) {
		return Err(serde::de::Error::custom("expected a nonnegative safe integer"));
	}
	Ok(n as u64)
}

pub const HEARTBEAT: Duration = Duration::from_millis(250);

#[derive(Debug, Deserialize, PartialEq, Clone)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Control {
	Drive,
	IkTarget { bounds: Option<Bounds> },
}

#[derive(Debug, Deserialize, PartialEq, Clone)]
#[serde(deny_unknown_fields)]
pub struct Bounds {
	min: [f64; 3],
	max: [f64; 3],
}

#[derive(Debug, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
struct Stamp {
	label: String,
	#[serde(deserialize_with = "safe_integer")]
	ts: u64,
}

#[derive(Debug, Deserialize)]
struct Input {
	#[serde(deserialize_with = "safe_integer")]
	sequence: u64,
	timestamps: [Stamp; 1],
	#[serde(flatten)]
	command: Command,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
enum Command {
	Drive { linear: f64, angular: f64 },
	IkTarget { x: f64, y: f64, z: f64, gripper: f64 },
	Estop {},
	ResetEstop {},
	Respawn {},
}

#[derive(Debug)]
pub struct Action {
	sequence: u64,
	timestamps: [Stamp; 1],
	kind: &'static str,
	values: Value,
	clamped: bool,
}

impl Control {
	pub fn parse(&self, value: Value, previous: &mut u64) -> Option<Action> {
		// Serde also accepts positional arrays for structs. The wire requires
		// a named stamp, even when the array happens to have the right length.
		if !value["timestamps"][0].is_object() {
			return None;
		}
		let Input {
			sequence,
			timestamps,
			command,
		} = serde_json::from_value(value).ok()?;
		if sequence <= *previous || timestamps[0].label != "sent" {
			return None;
		}
		let mut clamped = false;
		let (kind, values) = match (self, command) {
			(Self::Drive, Command::Drive { linear, angular }) => (
				"drive",
				json!({"linear":linear.clamp(-1.,1.),"angular":angular.clamp(-1.,1.)}),
			),
			(Self::IkTarget { bounds }, Command::IkTarget { x, y, z, gripper }) => {
				let mut xyz = [x, y, z];
				if let Some(bounds) = bounds {
					for (i, v) in xyz.iter_mut().enumerate() {
						*v = v.clamp(bounds.min[i], bounds.max[i]);
					}
				}
				clamped = xyz != [x, y, z];
				(
					"ik_target",
					json!({"x":xyz[0],"y":xyz[1],"z":xyz[2],"gripper":gripper.clamp(0.,1.)}),
				)
			}
			(_, Command::Estop {}) => ("estop", json!({})),
			(_, Command::ResetEstop {}) => ("reset_estop", json!({})),
			(_, Command::Respawn {}) => ("respawn", json!({})),
			_ => return None,
		};
		*previous = sequence;
		Some(Action {
			sequence,
			timestamps,
			kind,
			values,
			clamped,
		})
	}
}

impl Bounds {
	pub fn parse(value: &Value) -> Result<Self> {
		ensure!(value.is_object(), "expected bounds object");
		let bounds: Self = Self::deserialize(value)?;
		ensure!((0..3).all(|i| bounds.min[i] <= bounds.max[i]), "invalid bounds");
		Ok(bounds)
	}
}

pub type Controls = HashMap<String, Control>;

pub fn controls(entities: &[Value]) -> Result<Controls> {
	let mut controls = Controls::new();
	let mut workspaces = HashMap::new();
	for spec in entities.iter().filter_map(|e| e.get("controllable")) {
		let id = spec["agentId"].as_str().unwrap_or_default();
		ensure!(
			!id.contains('/') && moq_net::Path::new(id)?.parts().count() == 1,
			"invalid agent ID"
		);
		ensure!(
			spec.as_object()
				.is_some_and(|obj| obj.keys().all(|k| matches!(k.as_str(), "agentId" | "kind" | "bounds"))),
			"invalid control fields"
		);
		let bounds = spec.get("bounds").map(Bounds::parse).transpose()?;
		if let Some(previous) = workspaces.insert(id, bounds.clone()) {
			ensure!(previous == bounds, "inconsistent bounds for {id}");
		}
		let control = match spec["kind"].as_str() {
			Some("drive") => Control::Drive,
			Some("ik_target") => Control::IkTarget { bounds },
			_ => anyhow::bail!("invalid control kind"),
		};
		if let Some(existing) = controls.insert(id.into(), control.clone()) {
			ensure!(control == existing, "inconsistent control for {id}");
		}
	}
	Ok(controls)
}

pub enum Event {
	Command(Viewer, Action),
	Left(Viewer, Departure),
}

#[derive(Clone)]
pub struct Followers {
	pub controls: Arc<Controls>,
	pub events: mpsc::Sender<Event>,
}

impl ViewerHandler for Followers {
	fn accepts(&self, path: &moq_net::Path) -> bool {
		path.as_str().split_once('/').is_some_and(|(agent, pilot)| {
			self.controls.contains_key(agent) && !pilot.is_empty() && !pilot.contains('/')
		})
	}

	async fn left(&self, viewer: Viewer, reason: Departure) {
		let _ = self.events.send(Event::Left(viewer, reason)).await;
	}

	async fn read(&self, viewer: &Viewer, broadcast: moq_net::broadcast::Consumer) -> Result<()> {
		let (agent, _) = viewer.id.split_once('/').expect("filtered viewer path");
		let control = &self.controls[agent];
		let mut config = moq_json::snapshot::consumer::Config::default();
		// Even a full target with four binary64 numbers and two safe integers
		// fits in a single KiB. Keep one-shot inputs ahead of later heartbeats.
		config.max_size = Some(1024);
		config.delay = HEARTBEAT;
		let mut snapshots = moq_json::snapshot::Consumer::<Value>::new(broadcast.track("control")?, config);
		let mut previous = 0;
		while let Some(snapshot) = snapshots.next().await? {
			if let Some(action) = control.parse(snapshot.value, &mut previous) {
				self.events.send(Event::Command(viewer.clone(), action)).await?;
			}
		}
		Ok(())
	}
}

#[derive(Default)]
pub struct Agent {
	lease: ExclusiveLease<Value>,
	echo: Option<Action>,
}

impl Agent {
	pub fn held(&self) -> bool {
		self.lease.pilot().is_some()
	}

	pub fn status(&self) -> Value {
		let (Some(owner), Some(action)) = (self.lease.pilot(), &self.echo) else {
			return json!({"mode":"autonomous"});
		};
		let (_, pilot) = owner.id.split_once('/').expect("filtered viewer path");
		let mut value =
			json!({"mode":"piloted","pilotId":pilot,"sequence":action.sequence,"timestamps":action.timestamps});
		if action.clamped {
			value["workspaceClamped"] = true.into();
		}
		if self.lease.estopped() {
			value["estopped"] = true.into();
		}
		value
	}

	pub fn expire(&mut self, now: Instant) -> bool {
		if !self.lease.expire(now) {
			return false;
		}
		self.echo = None;
		true
	}

	/// The messages to send the scene, in order.
	pub fn apply(&mut self, agent: &str, event: Event, now: Instant) -> Vec<Value> {
		match event {
			Event::Left(viewer, reason) => {
				if !self.lease.left(&viewer, reason) {
					return Vec::new();
				}
				self.echo = None;
				vec![release(agent)]
			}
			Event::Command(viewer, action) => {
				let key = match action.kind {
					"estop" => LeaseCommand::Estop,
					"reset_estop" => LeaseCommand::ResetEstop,
					"respawn" => LeaseCommand::Respawn,
					_ => LeaseCommand::Motion(action.values.clone()),
				};
				let AcceptResult { expired, applied } = self.lease.accept(&viewer, key, now);
				let mut messages = Vec::new();
				if expired {
					self.echo = None;
					messages.push(release(agent));
				}
				if applied {
					messages.push(
						json!({"type":"teleopCommand","agentId":agent,"kind":action.kind,"values":action.values}),
					);
					self.echo = Some(action);
				}
				messages
			}
		}
	}
}

pub fn release(agent: &str) -> Value {
	json!({"type":"release","agentId":agent})
}

#[cfg(test)]
mod model;

#[cfg(test)]
mod tests {
	use super::*;
	fn viewer(identity: &str) -> Viewer {
		Viewer {
			id: "rover/bob".into(),
			identity: identity.parse().unwrap(),
		}
	}
	fn commands() -> Vec<Value> {
		serde_json::from_str(include_str!("../../../fixtures/control.json")).unwrap()
	}

	#[test]
	fn fixture_commands_and_status() {
		let manifest: Value = serde_json::from_str(include_str!("../../../fixtures/manifest.json")).unwrap();
		let expect: Value = serde_json::from_str(include_str!("../../../fixtures/status.json")).unwrap();
		let controls = controls(manifest["entities"].as_array().unwrap()).unwrap();
		let mut arm = Agent::default();
		let mut rover = Agent::default();
		let now = Instant::ZERO;
		let mut sequence = 0;
		let [ik, drive, stop, reset, respawn]: [Value; 5] = commands().try_into().unwrap();
		assert!(controls["rover"].parse(ik.clone(), &mut sequence).is_none());
		let alice = Viewer {
			id: "arm/alice".into(),
			..viewer("one")
		};
		let target = controls["arm"].parse(ik, &mut 0).unwrap();
		let messages = arm.apply("arm", Event::Command(alice, target), now);
		assert_eq!(messages.len(), 1);
		assert_eq!(messages[0]["values"]["x"], 2.);
		assert_eq!(arm.status(), expect["agents"]["arm"]);

		let mut parse = |value| controls["rover"].parse(value, &mut sequence).unwrap();
		let mut send =
			|rover: &mut Agent, value| rover.apply("rover", Event::Command(viewer("one"), parse(value)), now);
		assert_eq!(send(&mut rover, drive.clone()).len(), 1);
		assert_eq!(send(&mut rover, stop).len(), 1);
		assert_eq!(rover.status(), expect["agents"]["rover"]);
		let impostor = Event::Command(viewer("two"), Control::Drive.parse(reset.clone(), &mut 0).unwrap());
		assert!(rover.apply("rover", impostor, now).is_empty());
		assert!(
			rover
				.apply("rover", Event::Left(viewer("two"), Departure::Disconnected), now)
				.is_empty()
		);
		assert_eq!(rover.status()["estopped"], true);
		assert_eq!(send(&mut rover, reset).len(), 1);
		assert_eq!(send(&mut rover, respawn).len(), 1);
		assert!(rover.status()["estopped"].is_null());
		assert!(rover.expire(now.saturating_add(Duration::from_secs(1))));
		assert_eq!(rover.status(), json!({"mode":"autonomous"}));
		assert!(Control::Drive.parse(drive, &mut sequence).is_none());
	}

	#[test]
	fn malformed_and_idle_commands_do_not_control_the_rover() {
		let mut drive = commands()[1].clone();
		let mut bad = drive.clone();
		bad["extra"] = true.into();
		assert!(Control::Drive.parse(bad, &mut 0).is_none());
		let mut bad = drive.clone();
		bad["timestamps"][0]["ts"] = (SAFE + 1).into();
		assert!(Control::Drive.parse(bad, &mut 0).is_none());
		drive["linear"] = 4.into();
		let mut rover = Agent::default();
		for tick in 0..=121 {
			drive["sequence"] = (tick + 1).into();
			let action = Control::Drive.parse(drive.clone(), &mut 0).unwrap();
			assert_eq!(action.values["linear"], 1.);
			let now = Instant::ZERO.saturating_add(HEARTBEAT * tick);
			let messages = rover.apply("rover", Event::Command(viewer("one"), action), now);
			match tick {
				..120 => assert_eq!(messages[0]["type"], "teleopCommand"),
				120 => {
					assert_eq!(messages, [release("rover")]);
					assert_eq!(rover.status(), json!({"mode":"autonomous"}));
				}
				_ => assert!(messages.is_empty()),
			}
		}
	}
}
