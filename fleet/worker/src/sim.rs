//! The simulator's newline-delimited JSON socket.

use std::collections::VecDeque;
use std::path::Path;
use std::sync::{Arc, Mutex};

use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use tokio::io::{AsyncBufRead, AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::UnixStream;
use tokio::sync::{Notify, mpsc};
use tokio::task::JoinSet;

/// Far above 16 agents' poses, and small enough to buffer.
const MAX_LINE: u64 = 1 << 20;

/// Maximum UTF-8 byte length of one serialized overlay frame, matching `fleet/WIRE.md`.
pub const MAX_OVERLAY: usize = 4096;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AgentKind {
	Car,
	Robot,
	Drone,
}

/// Y-up world metres, radians and m/s.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Position {
	pub x: f64,
	pub y: f64,
	pub z: f64,
	pub yaw: f64,
	pub pitch: f64,
	pub roll: f64,
	pub speed: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AgentPose {
	pub id: String,
	pub kind: AgentKind,
	#[serde(default)]
	pub cameras: Vec<String>,
	#[serde(default)]
	pub sensors: Vec<String>,
	#[serde(flatten)]
	pub position: Position,
	/// The last [`Command::Control`] the simulator applied, while piloted.
	pub cmd_seq: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Pose {
	pub timestamp_us: u64,
	pub parked: bool,
	pub agents: Vec<AgentPose>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Event {
	Pose(Pose),
	Overlay(Box<Overlay>),
}

impl Event {
	pub fn into_pose(self) -> Result<Pose> {
		let Self::Pose(pose) = self else {
			anyhow::bail!("expected a pose")
		};
		Ok(pose)
	}
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum State {
	Patrol,
	Passing,
	Yielding,
	Piloted,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Overlay {
	version: u8,
	pub agent: String,
	pub timestamp_us: u64,
	origin: [f64; 3],
	yaw: f64,
	state: State,
	path: Vec<[f64; 3]>,
	proximity: [f64; 12],
}

impl Overlay {
	fn validate(&self) -> Result<()> {
		ensure!(self.version == 1, "unsupported overlay version");
		ensure!(self.timestamp_us < 1 << 53, "unsafe overlay timestamp");
		ensure!(
			!matches!(self.agent.as_str(), "" | "." | "..") && self.agent.len() <= 255 && !self.agent.contains('/'),
			"invalid overlay agent"
		);
		let count = if matches!(self.state, State::Piloted) { 0 } else { 10 };
		ensure!(self.path.len() == count, "invalid path length");
		ensure!(
			self.origin
				.iter()
				.chain(self.path.iter().flatten())
				.all(|v| v.abs() <= 1000.)
				&& self.yaw.abs() <= std::f64::consts::PI + 1e-5,
			"invalid overlay coordinates"
		);
		ensure!(
			self.proximity.iter().all(|v| (0.0..=12.0).contains(v)),
			"invalid proximity"
		);
		Ok(())
	}
}

/// Normalized axes. Viewers send the same shape.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Motion {
	Car { throttle: f32, steer: f32, brake: f32 },
	Robot { linear: f32, angular: f32 },
	Drone { vx: f32, vy: f32, vz: f32, yaw_rate: f32 },
}

impl Motion {
	pub fn kind(&self) -> AgentKind {
		match self {
			Self::Car { .. } => AgentKind::Car,
			Self::Robot { .. } => AgentKind::Robot,
			Self::Drone { .. } => AgentKind::Drone,
		}
	}

	pub fn clamped(mut self) -> Self {
		let clamp = |axes: &mut [&mut f32]| axes.iter_mut().for_each(|axis| **axis = axis.clamp(-1., 1.));
		match &mut self {
			Self::Car { throttle, steer, brake } => {
				clamp(&mut [throttle, steer]);
				*brake = brake.clamp(0., 1.);
			}
			Self::Robot { linear, angular } => clamp(&mut [linear, angular]),
			Self::Drone { vx, vy, vz, yaw_rate } => clamp(&mut [vx, vy, vz, yaw_rate]),
		}
		self
	}
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Command {
	#[serde(rename = "sensor_demand")]
	SensorDemand {
		agent: String,
		lidar: bool,
		overlay: bool,
	},
	Control {
		agent: String,
		cmd_seq: u64,
		#[serde(flatten)]
		motion: Motion,
	},
	Release {
		agent: String,
	},
	Respawn {
		agent: String,
	},
	Park {
		active: bool,
	},
}

impl Command {
	/// Whether this makes an unsent `older` command pointless: only the last of a kind
	/// matters to each agent.
	fn supersedes(&self, older: &Self) -> bool {
		std::mem::discriminant(self) == std::mem::discriminant(older) && self.agent() == older.agent()
	}

	fn agent(&self) -> Option<&str> {
		match self {
			Self::SensorDemand { agent, .. }
			| Self::Control { agent, .. }
			| Self::Release { agent }
			| Self::Respawn { agent } => Some(agent),
			Self::Park { .. } => None,
		}
	}
}

/// Commands the simulator has not read yet. Anyone can send motion as fast as they like, so
/// this holds at most one of each kind per agent.
#[derive(Default)]
struct Outbox {
	queue: Mutex<VecDeque<Command>>,
	ready: Notify,
}

impl Outbox {
	fn push(&self, command: Command) {
		let mut queue = self.queue.lock().expect("outbox poisoned");
		queue.retain(|older| !command.supersedes(older));
		queue.push_back(command);
		self.ready.notify_one();
	}

	async fn next(&self) -> Command {
		loop {
			if let Some(command) = self.queue.lock().expect("outbox poisoned").pop_front() {
				return command;
			}
			self.ready.notified().await;
		}
	}
}

/// One connection. Dropping it closes the socket, which makes the simulator hand every
/// agent back to autonomy.
pub struct Sim {
	events: mpsc::Receiver<Result<Event>>,
	commands: Arc<Outbox>,
	_tasks: JoinSet<()>,
}

impl Sim {
	pub async fn connect(path: &Path) -> Result<Self> {
		let socket = UnixStream::connect(path)
			.await
			.with_context(|| format!("connect to the simulator at {}", path.display()))?;
		let (reader, mut writer) = socket.into_split();
		let (events_tx, events) = mpsc::channel(4);
		let commands = Arc::new(Outbox::default());
		let outbox = commands.clone();
		let mut tasks = JoinSet::new();
		tasks.spawn(async move {
			let mut reader = BufReader::new(reader);
			loop {
				let event = read(&mut reader).await;
				let failed = event.is_err();
				if events_tx.send(event).await.is_err() || failed {
					break;
				}
			}
		});
		tasks.spawn(async move {
			loop {
				let mut line = serde_json::to_vec(&outbox.next().await).expect("commands are plain JSON");
				line.push(b'\n');
				// The reader reports why the socket ended.
				if writer.write_all(&line).await.is_err() {
					break;
				}
			}
		});
		Ok(Self {
			events,
			commands,
			_tasks: tasks,
		})
	}

	pub async fn next(&mut self) -> Result<Event> {
		self.events.recv().await.context("the simulator reader stopped")?
	}

	/// Never waits or fails: a simulator that stopped reading must not stall video.
	pub fn send(&self, command: Command) {
		self.commands.push(command);
	}
}

async fn read(reader: &mut (impl AsyncBufRead + Unpin)) -> Result<Event> {
	let mut line = Vec::new();
	reader
		.take(MAX_LINE)
		.read_until(b'\n', &mut line)
		.await
		.context("read from the simulator")?;
	ensure!(!line.is_empty(), "the simulator disconnected");
	ensure!(line.last() == Some(&b'\n'), "oversized or incomplete simulator message");
	let event = serde_json::from_slice(&line).context("invalid simulator message")?;
	if let Event::Overlay(frame) = &event {
		ensure!(line.len() <= MAX_OVERLAY + 1, "oversized overlay");
		frame.validate()?;
	}
	Ok(event)
}

#[cfg(test)]
mod tests {
	use super::*;
	use proptest::prelude::*;
	use serde_json::json;

	async fn read_pose(reader: &mut (impl AsyncBufRead + Unpin)) -> Result<Pose> {
		read(reader).await?.into_pose()
	}

	#[tokio::test]
	async fn overlay_vectors() {
		let vectors: serde_json::Value = serde_json::from_str(include_str!("../../fixtures/overlay.json")).unwrap();
		for value in vectors["valid"].as_array().unwrap() {
			let frame = read(&mut format!("{value}\n").as_bytes()).await.unwrap();
			assert_eq!(serde_json::to_value(frame).unwrap(), *value);
			for (name, patch) in vectors["hostile"].as_object().unwrap() {
				let mut bad = value.clone();
				bad.as_object_mut().unwrap().extend(patch.as_object().unwrap().clone());
				assert!(read(&mut format!("{bad}\n").as_bytes()).await.is_err(), "{name}");
			}
		}
	}

	#[tokio::test]
	async fn only_complete_poses_are_read() {
		let pose = json!({"type":"pose","seq":1,"timestamp_us":2,"parked":false,"agents":[{
			"id":"car1","kind":"car","x":1,"y":0.5,"z":-2,"yaw":0,"pitch":0,"roll":0,"speed":3,"cmd_seq":null}]});
		let pose = read_pose(&mut format!("{pose}\n").as_bytes()).await.unwrap();
		assert_eq!((pose.agents[0].position.x, pose.agents[0].cmd_seq), (1., None));
		for bad in ["", "{\"type\":\"pose\"}\n", "{\"type\":\"other\"}\n", "{}"] {
			assert!(read_pose(&mut bad.as_bytes()).await.is_err(), "{bad:?}");
		}
	}

	#[tokio::test]
	async fn a_stalled_simulator_keeps_only_the_last_command_of_each_kind() {
		let dir = tempfile::tempdir().unwrap();
		let path = dir.path().join("sim");
		let listener = tokio::net::UnixListener::bind(&path).unwrap();
		let sim = Sim::connect(&path).await.unwrap();
		let (mut socket, _) = listener.accept().await.unwrap();
		const COUNT: u64 = 20_000;
		for cmd_seq in 1..=COUNT {
			for agent in ["a", "b"] {
				sim.send(Command::Control {
					agent: agent.into(),
					cmd_seq,
					motion: Motion::Robot {
						linear: 1.,
						angular: 0.,
					},
				});
			}
			if cmd_seq % 100 == 0 {
				// Let the writer fill the socket.
				tokio::task::yield_now().await;
			}
		}
		sim.send(Command::Release { agent: "a".into() });
		assert!(sim.commands.queue.lock().unwrap().len() <= 3);
		let mut lines = BufReader::new(&mut socket).lines();
		let mut last = std::collections::HashMap::new();
		loop {
			let line: serde_json::Value = serde_json::from_str(&lines.next_line().await.unwrap().unwrap()).unwrap();
			if line["type"] == "release" {
				break;
			}
			last.insert(
				line["agent"].as_str().unwrap().to_owned(),
				line["cmd_seq"].as_u64().unwrap(),
			);
		}
		assert_eq!((last["a"], last["b"]), (COUNT, COUNT));
	}

	fn fixtures() -> serde_json::Value {
		serde_json::from_str(include_str!("../../fixtures/ipc.json")).unwrap()
	}

	#[tokio::test]
	async fn golden_poses_decode_and_hostile_lines_do_not() {
		let mut fixtures = fixtures();
		for golden in fixtures["poses"]["valid"].as_array_mut().unwrap() {
			let line = golden["line"].take();
			let pose = read_pose(&mut format!("{}\n", line.as_str().unwrap()).as_bytes())
				.await
				.unwrap();
			assert_eq!(pose, serde_json::from_value(golden.take()).unwrap());
		}
		for hostile in fixtures["poses"]["hostile"].as_array().unwrap() {
			let line = format!("{}\n", hostile["line"].as_str().unwrap());
			assert!(
				read_pose(&mut line.as_bytes()).await.is_err(),
				"accepted {}",
				hostile["reason"]
			);
		}
	}

	#[tokio::test]
	async fn a_line_must_end_within_the_limit() {
		let pose = br#"{"type":"pose","timestamp_us":0,"parked":true,"agents":[]}"#;
		let padded = |length: usize| {
			let mut line = pose.to_vec();
			line.resize(length - 1, b' ');
			line.push(b'\n');
			line
		};
		assert!(read_pose(&mut padded(MAX_LINE as usize).as_slice()).await.is_ok());
		let error = read_pose(&mut padded(MAX_LINE as usize + 1).as_slice())
			.await
			.unwrap_err();
		assert!(error.to_string().contains("oversized"), "{error}");
		assert!(read_pose(&mut pose.as_slice()).await.is_err(), "no newline");
	}

	#[test]
	fn golden_commands_encode_byte_for_byte() {
		let agent = |kind: &str| format!("{kind}-1");
		let control = |cmd_seq, motion: Motion| Command::Control {
			agent: serde_json::to_value(motion.kind())
				.map(|kind| agent(kind.as_str().unwrap()))
				.unwrap(),
			cmd_seq,
			motion,
		};
		let commands = [
			control(
				1,
				Motion::Car {
					throttle: 1.,
					steer: -0.5,
					brake: 0.,
				},
			),
			control(
				2,
				Motion::Robot {
					linear: 0.1,
					angular: -1.,
				},
			),
			control(
				u64::MAX,
				Motion::Drone {
					vx: 1.,
					vy: -1.,
					vz: 0.5,
					yaw_rate: 0.,
				},
			),
			Command::Release { agent: agent("car") },
			Command::Respawn { agent: agent("car") },
			Command::Park { active: true },
			Command::Park { active: false },
			Command::SensorDemand {
				agent: agent("robot"),
				lidar: true,
				overlay: true,
			},
		];
		let lines: Vec<_> = commands
			.iter()
			.map(|command| serde_json::to_string(command).unwrap())
			.collect();
		assert_eq!(json!(lines), fixtures()["commands"]);
	}

	fn number() -> impl Strategy<Value = f64> {
		any::<f64>().prop_filter("finite", |v| v.is_finite())
	}

	fn motion() -> impl Strategy<Value = Motion> {
		// A JSON number beyond binary32 narrows to infinity. None is NaN.
		let axis = || prop_oneof![-2f32..2.0, any::<f32>().prop_filter("a number", |v| !v.is_nan())];
		prop_oneof![
			(axis(), axis(), axis()).prop_map(|(throttle, steer, brake)| Motion::Car { throttle, steer, brake }),
			(axis(), axis()).prop_map(|(linear, angular)| Motion::Robot { linear, angular }),
			(axis(), axis(), axis(), axis()).prop_map(|(vx, vy, vz, yaw_rate)| Motion::Drone { vx, vy, vz, yaw_rate }),
		]
	}

	/// `read` on a whole buffer, which never waits.
	fn read_now(mut bytes: &[u8]) -> Result<Pose> {
		let mut context = std::task::Context::from_waker(std::task::Waker::noop());
		match std::pin::pin!(read_pose(&mut bytes)).poll(&mut context) {
			std::task::Poll::Ready(pose) => pose,
			std::task::Poll::Pending => unreachable!("a slice is always ready"),
		}
	}

	proptest! {
		#![proptest_config(crate::proptest_config())]

		#[test]
		fn overlay_sector_bounds(distance in -1.0f64..14.0, index in 0..12usize) {
			let mut vectors: serde_json::Value = serde_json::from_str(include_str!("../../fixtures/overlay.json")).unwrap();
			let mut value = vectors["valid"][0].take();
			value["proximity"][index] = json!(distance);
			let Event::Overlay(frame) = serde_json::from_value(value).unwrap() else { unreachable!() };
			prop_assert_eq!(frame.validate().is_ok(), (0.0..=12.0).contains(&distance));
		}

		#[test]
		fn any_pose_is_read_back_with_its_echo(
			timestamp_us in any::<u64>(),
			parked in any::<bool>(),
			agents in prop::collection::vec((any::<String>(), 0..3usize, [number(), number(), number()], any::<Option<u64>>()), 0..6),
		) {
			let kinds = [AgentKind::Car, AgentKind::Robot, AgentKind::Drone];
			let rows: Vec<_> = agents.iter().map(|(id, kind, [x, y, yaw], cmd_seq)| {
				json!({"id":id,"kind":kinds[*kind],"x":x,"y":y,"z":0,"yaw":yaw,"pitch":0,"roll":0,"speed":1,"cmd_seq":cmd_seq})
			}).collect();
			let line = json!({"type":"pose","timestamp_us":timestamp_us,"parked":parked,"agents":rows});
			let pose = read_now(format!("{line}\n").as_bytes()).unwrap();
			prop_assert_eq!((pose.timestamp_us, pose.parked, pose.agents.len()), (timestamp_us, parked, agents.len()));
			for (read, (id, kind, position, cmd_seq)) in pose.agents.iter().zip(&agents) {
				prop_assert_eq!((&read.id, read.kind, read.cmd_seq), (id, kinds[*kind], *cmd_seq));
				// serde_json may miss the last bit.
				for (a, b) in [read.position.x, read.position.y, read.position.yaw].iter().zip(position) {
					prop_assert!((a - b).abs() <= b.abs() * 1e-15 + f64::MIN_POSITIVE, "{} is not {}", a, b);
				}
			}
		}

		#[test]
		fn hostile_lines_never_panic_or_yield_a_non_finite_pose(
			row in any::<prop::sample::Index>(),
			edits in prop::collection::vec((any::<prop::sample::Index>(), any::<u8>()), 1..4),
			noise in prop::collection::vec(any::<u8>(), 0..64),
		) {
			let _ = read_now(&noise);
			let fixtures = fixtures();
			let valid = fixtures["poses"]["valid"].as_array().unwrap();
			let mut line = format!("{}\n", valid[row.index(valid.len())]["line"].as_str().unwrap()).into_bytes();
			for (at, value) in edits {
				let at = at.index(line.len());
				line[at] = value;
			}
			if let Ok(pose) = read_now(&line) {
				for AgentPose { position: p, .. } in pose.agents {
					prop_assert!([p.x, p.y, p.z, p.yaw, p.pitch, p.roll, p.speed].iter().all(|v| v.is_finite()));
				}
			}
		}

		#[test]
		fn any_command_is_one_line_with_clamped_axes_and_its_sequence(
			agent in any::<String>(), cmd_seq in any::<u64>(), motion in motion()
		) {
			let motion = motion.clamped();
			let line = serde_json::to_string(&Command::Control { agent: agent.clone(), cmd_seq, motion }).unwrap();
			prop_assert!(!line.contains('\n'));
			let value: serde_json::Value = serde_json::from_str(&line).unwrap();
			prop_assert_eq!(value["agent"].as_str(), Some(agent.as_str()));
			prop_assert_eq!(value["cmd_seq"].as_u64(), Some(cmd_seq));
			for (key, axis) in value.as_object().unwrap() {
				if ["type", "agent", "cmd_seq", "kind"].contains(&key.as_str()) {
					continue;
				}
				let low = if key == "brake" { 0. } else { -1. };
				prop_assert!((low..=1.).contains(&axis.as_f64().unwrap()), "{} = {}", key, axis);
			}
		}
	}
}
