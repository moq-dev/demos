//! The simulator's newline-delimited JSON socket.

use std::path::Path;

use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use tokio::io::{AsyncBufRead, AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::UnixStream;
use tokio::sync::mpsc;
use tokio::task::JoinSet;

/// Far above 16 agents' poses, and small enough to buffer.
const MAX_LINE: u64 = 1 << 20;
/// Room for every agent to be handed back at once.
const COMMANDS: usize = 256;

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

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct AgentPose {
	pub id: String,
	pub kind: AgentKind,
	#[serde(flatten)]
	pub position: Position,
	/// The last [`Command::Control`] the simulator applied, while piloted.
	pub cmd_seq: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Pose {
	pub timestamp_us: u64,
	pub parked: bool,
	pub agents: Vec<AgentPose>,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum Event {
	Pose(Pose),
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
	Control {
		agent: String,
		cmd_seq: u64,
		#[serde(flatten)]
		motion: Motion,
	},
	Release {
		agent: String,
	},
	Estop {
		agent: String,
		active: bool,
	},
	Respawn {
		agent: String,
	},
	Park {
		active: bool,
	},
}

/// One connection. Dropping it closes the socket, which makes the simulator hand every
/// agent back to autonomy.
pub struct Sim {
	poses: mpsc::Receiver<Result<Pose>>,
	commands: mpsc::Sender<Command>,
	_tasks: JoinSet<()>,
}

impl Sim {
	pub async fn connect(path: &Path) -> Result<Self> {
		let socket = UnixStream::connect(path)
			.await
			.with_context(|| format!("connect to the simulator at {}", path.display()))?;
		let (reader, mut writer) = socket.into_split();
		let (poses_tx, poses) = mpsc::channel(4);
		let (commands, mut commands_rx) = mpsc::channel::<Command>(COMMANDS);
		let mut tasks = JoinSet::new();
		tasks.spawn(async move {
			let mut reader = BufReader::new(reader);
			loop {
				let pose = read(&mut reader).await;
				let failed = pose.is_err();
				if poses_tx.send(pose).await.is_err() || failed {
					break;
				}
			}
		});
		tasks.spawn(async move {
			while let Some(command) = commands_rx.recv().await {
				let mut line = serde_json::to_vec(&command).expect("commands are plain JSON");
				line.push(b'\n');
				// The reader reports why the socket ended.
				if writer.write_all(&line).await.is_err() {
					break;
				}
			}
		});
		Ok(Self {
			poses,
			commands,
			_tasks: tasks,
		})
	}

	pub async fn next(&mut self) -> Result<Pose> {
		self.poses.recv().await.context("the simulator reader stopped")?
	}

	/// Never waits: a simulator that stopped reading must not stall video.
	pub fn send(&self, command: Command) -> Result<()> {
		self.commands
			.try_send(command)
			.context("the simulator stopped reading commands")
	}
}

async fn read(reader: &mut (impl AsyncBufRead + Unpin)) -> Result<Pose> {
	let mut line = Vec::new();
	reader
		.take(MAX_LINE)
		.read_until(b'\n', &mut line)
		.await
		.context("read from the simulator")?;
	ensure!(!line.is_empty(), "the simulator disconnected");
	ensure!(line.last() == Some(&b'\n'), "oversized or incomplete simulator message");
	let Event::Pose(pose) = serde_json::from_slice(&line).context("invalid simulator message")?;
	Ok(pose)
}

#[cfg(test)]
mod tests {
	use super::*;
	use serde_json::json;

	#[tokio::test]
	async fn only_complete_poses_are_read() {
		let pose = json!({"type":"pose","seq":1,"timestamp_us":2,"parked":false,"agents":[{
			"id":"car1","kind":"car","x":1,"y":0.5,"z":-2,"yaw":0,"pitch":0,"roll":0,"speed":3,"estopped":false,"cmd_seq":null}]});
		let pose = read(&mut format!("{pose}\n").as_bytes()).await.unwrap();
		assert_eq!((pose.agents[0].position.x, pose.agents[0].cmd_seq), (1., None));
		for bad in ["", "{\"type\":\"pose\"}\n", "{\"type\":\"other\"}\n", "{}"] {
			assert!(read(&mut bad.as_bytes()).await.is_err(), "{bad:?}");
		}
	}

	#[test]
	fn commands_match_the_contract() {
		let agent = || "a".to_owned();
		for (command, expected) in [
			(
				Command::Control {
					agent: agent(),
					cmd_seq: 7,
					motion: Motion::Drone {
						vx: 9.,
						vy: -9.,
						vz: 0.5,
						yaw_rate: 0.,
					}
					.clamped(),
				},
				json!({"type":"control","agent":"a","cmd_seq":7,"kind":"drone","vx":1.0,"vy":-1.0,"vz":0.5,"yaw_rate":0.0}),
			),
			(
				Command::Release { agent: agent() },
				json!({"type":"release","agent":"a"}),
			),
			(
				Command::Estop {
					agent: agent(),
					active: true,
				},
				json!({"type":"estop","agent":"a","active":true}),
			),
			(
				Command::Respawn { agent: agent() },
				json!({"type":"respawn","agent":"a"}),
			),
			(Command::Park { active: true }, json!({"type":"park","active":true})),
		] {
			assert_eq!(serde_json::to_value(command).unwrap(), expected);
		}
	}
}
