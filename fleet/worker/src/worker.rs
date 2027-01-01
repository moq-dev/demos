//! The loop joining the simulator, the GPU bridge and the relay.
//!
//! Losing either socket ends [`run`]. Both close with it, so the simulator hands every
//! agent back and the bridge stops encoding, and a supervisor starts over.

use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Arc;
use std::task::Poll;
use std::time::Duration;

use anyhow::{Context, Result, bail, ensure};
use gpu_bridge::fleet_profiles;
use gpu_bridge::protocol::{Event, Request};
use kio::clock::{self, Instant};
use moq_demos_common::{DemandGate, ViewerFollower};
use moq_net::{Path, Prefixes, Timescale, Timestamp, origin, track};
use tokio::sync::mpsc;

use crate::admission::{Admission, HD, SD};
use crate::bridge::Bridge;
use crate::sim::{AgentPose, Command, Pose, Sim};
use crate::status::{self, Capacity, Snapshot, VideoState};
use crate::teleop::{self, Followers, HEARTBEAT, Teleop};
use crate::video::Video;

/// Give a failed stream this long before opening it again.
const REOPEN: Duration = Duration::from_secs(1);

/// Four simultaneous control readers per agent in a full fleet, shared across agents.
const MAX_VIEWERS: usize = 64;

pub struct Options {
	pub sim_socket: PathBuf,
	pub bridge_socket: PathBuf,
	/// Every agent's cameras. The simulator registers each as bridge stream `{agent}/{camera}`.
	pub cameras: Vec<String>,
	/// Hand back an agent whose pilot stops sending.
	pub watchdog: Duration,
	/// Hand back an agent whose pilot keeps sending the same command.
	pub idle: Duration,
}

/// Publish the fleet to `publish` and obey the viewers announced on `viewers`.
pub async fn run(options: Options, publish: &origin::Producer, viewers: &origin::Consumer) -> Result<()> {
	let viewers = viewers.scope("viewer/fleet", &Prefixes::all())?;
	let mut sim = Sim::connect(&options.sim_socket).await?;
	let bridge = Bridge::connect(&options.bridge_socket).await?;
	// Godot sends the full roster on connect, including while parked.
	let first = sim.next().await?;

	// One FIFO preserves command/Left order. Budget a command and a departure per
	// reader, then backpressure senders in FIFO order even under a command flood.
	let (events, mut inputs) = mpsc::channel(MAX_VIEWERS * 2);
	let followers = Followers {
		idle: options.idle,
		kinds: Arc::new(
			first
				.agents
				.iter()
				.map(|agent| (agent.id.clone(), agent.kind))
				.collect(),
		),
		events,
	};
	let mut worker = Worker::new(options, publish, sim, bridge, first)?;
	worker.demand()?;

	let follower = ViewerFollower {
		max_viewers: Some(MAX_VIEWERS),
	};
	let follower = follower.run(&viewers, followers);
	tokio::pin!(follower);
	let mut deadline = clock::now().saturating_add(HEARTBEAT);
	loop {
		tokio::select! {
			pose = worker.sim.next() => worker.pose(pose?)?,
			event = worker.bridge.next() => worker.video(event?)?,
			changed = changed(&mut worker.gate, worker.awake, &mut worker.status_demand, &mut worker.cameras) => {
				changed?;
				worker.demand()?;
			}
			Some(input) = inputs.recv() => worker.input(input)?,
			result = &mut follower => return result,
			_ = async { clock::sleep_until(deadline).await }, if worker.awake => {
				deadline = clock::now().saturating_add(HEARTBEAT);
				worker.tick()?;
			}
		}
	}
}

/// Park on the shared gate. While awake, poll the handles already used to sample demand.
async fn changed(
	gate: &mut DemandGate,
	awake: bool,
	status: &mut track::Demand,
	cameras: &mut [Camera],
) -> Result<(), moq_net::Error> {
	if !awake {
		return gate.wait().await;
	}
	kio::wait(|waiter| {
		for demand in std::iter::once(&mut *status).chain(cameras.iter_mut().flat_map(|camera| &mut camera.demands)) {
			if let Poll::Ready(changed) = demand.poll_wanted_changed(waiter) {
				return Poll::Ready(changed.map(|_| ()));
			}
		}
		Poll::Pending
	})
	.await
}

struct Agent {
	pose: AgentPose,
	teleop: Teleop,
}

struct Camera {
	agent: usize,
	name: String,
	/// The bridge's stream id. Never reused, so events for a closed stream are recognizable.
	id: u32,
	video: Video,
	demands: [track::Demand; 2],
	admission: Admission,
	fault: Option<Fault>,
}

/// Why a camera has no stream.
enum Fault {
	/// Open it again after this, if anyone still wants it.
	Retry(Instant),
	/// The encoder does not produce what the catalog promised. A new catalog is required.
	Mismatch,
}

impl Camera {
	/// The renditions someone subscribes to.
	fn wanted(&self) -> u8 {
		(u8::from(self.demands[SD].wanted()) << SD) | (u8::from(self.demands[HD].wanted()) << HD)
	}

	fn state(&self) -> VideoState {
		match self.fault {
			Some(_) => VideoState::Unavailable,
			None => self.admission.state(),
		}
	}

	fn retry(&mut self, bridge: &Bridge) -> Result<()> {
		if self.admission.take_retry() {
			bridge.send(Request::Demand {
				id: self.id,
				renditions: self.admission.requested(),
			})?;
		}
		Ok(())
	}

	fn degraded(&self) -> bool {
		self.admission.missing() != 0 || (self.fault.is_some() && self.wanted() != 0)
	}
}

struct Worker {
	sim: Sim,
	bridge: Bridge,
	gate: DemandGate,
	agents: Vec<Agent>,
	cameras: Vec<Camera>,
	/// Cameras per agent.
	per_agent: usize,
	last_id: u32,
	status: moq_json::snapshot::Producer<serde_json::Value>,
	status_demand: track::Demand,
	status_route: origin::Route,
	awake: bool,
	seq: u64,
	/// Simulation time of the newest pose.
	timestamp_us: u64,
	started: Instant,
	/// The status track's own timeline, which must keep rising while the simulation is parked.
	published_us: u64,
}

impl Worker {
	fn new(options: Options, publish: &origin::Producer, sim: Sim, bridge: Bridge, first: Pose) -> Result<Self> {
		for names in [
			first.agents.iter().map(|agent| &agent.id).collect::<Vec<_>>(),
			options.cameras.iter().collect(),
		] {
			ensure!(!names.is_empty(), "no agents or no cameras");
			ensure!(
				names.iter().collect::<HashSet<_>>().len() == names.len(),
				"duplicate names in {names:?}"
			);
			for name in names {
				ensure!(Path::new(name)?.parts().count() == 1, "invalid name {name:?}");
			}
		}

		let status_route = publish.route("fleet/status", origin::RouteOptions::default())?;
		let info = track::Info::default()
			.with_timescale(Timescale::MICRO)
			.with_compression(track::Compression::Deflate);
		let status = status_route
			.broadcast()
			.create_track("status", info)
			.context("duplicate status track")?;
		let status_demand = status.demand();
		let config = moq_json::snapshot::Config::default().with_deltas(false);
		let status = moq_json::snapshot::Producer::new(status, config);

		let mut demands = vec![status_demand.clone()];
		let mut cameras = Vec::new();
		for (index, agent) in first.agents.iter().enumerate() {
			for name in &options.cameras {
				let path = Path::new(&format!("fleet/{}/{name}.hang", agent.id))?;
				let video = Video::new(publish, &path, &bridge.catalog)?;
				let tracks = video.demands();
				demands.extend(tracks.clone());
				cameras.push(Camera {
					agent: index,
					name: name.clone(),
					id: 0,
					video,
					demands: tracks,
					admission: Admission::default(),
					fault: None,
				});
			}
		}
		let mut worker = Self {
			sim,
			bridge,
			gate: DemandGate::new(demands),
			timestamp_us: first.timestamp_us,
			agents: first
				.agents
				.into_iter()
				.map(|pose| Agent {
					teleop: Teleop::new(pose.id.clone(), options.watchdog, options.idle),
					pose,
				})
				.collect(),
			per_agent: options.cameras.len(),
			last_id: 0,
			status,
			status_demand,
			status_route,
			awake: !first.parked,
			seq: 0,
			started: clock::now(),
			published_us: 0,
			cameras,
		};
		for index in 0..worker.cameras.len() {
			worker.open(index)?;
		}
		if !worker.awake {
			worker.publish()?;
		}
		worker.status_route.announce()?;
		Ok(worker)
	}

	/// Open a camera's stream. It encodes nothing before the first Demand.
	fn open(&mut self, index: usize) -> Result<()> {
		self.last_id += 1;
		let camera = &mut self.cameras[index];
		camera.id = self.last_id;
		camera.fault = None;
		camera.admission = Admission::default();
		camera.video.reopen();
		self.bridge.send(Request::Open {
			id: camera.id,
			name: format!("{}/{}", self.agents[camera.agent].pose.id, camera.name),
			renditions: fleet_profiles().into(),
		})
	}

	/// Match the bridge and the simulator to what is watched right now.
	fn demand(&mut self) -> Result<()> {
		let wanted: Vec<u8> = self.cameras.iter().map(Camera::wanted).collect();
		let awake = self.status_demand.wanted() || wanted.iter().any(|mask| *mask != 0);
		if awake && !self.awake {
			self.sim.send(Command::Park { active: false });
		}
		for (camera, mask) in self.cameras.iter_mut().zip(wanted) {
			if camera.fault.is_some() || !camera.admission.request(mask) {
				continue;
			}
			camera.video.stop(mask)?;
			self.bridge.send(Request::Demand {
				id: camera.id,
				renditions: mask,
			})?;
		}
		if !awake && self.awake {
			for camera in &mut self.cameras {
				camera.video.park()?;
			}
			for agent in &mut self.agents {
				for command in agent.teleop.park() {
					self.sim.send(command);
				}
			}
			self.sim.send(Command::Park { active: true });
			self.awake = false;
			// The last word until somebody watches again.
			self.publish()?;
		}
		self.awake = awake;
		Ok(())
	}

	fn pose(&mut self, pose: Pose) -> Result<()> {
		ensure!(
			pose.agents.len() == self.agents.len()
				&& pose
					.agents
					.iter()
					.zip(&self.agents)
					.all(|(new, old)| new.id == old.pose.id && new.kind == old.pose.kind),
			"the simulator changed its agents"
		);
		self.timestamp_us = pose.timestamp_us;
		for (agent, pose) in self.agents.iter_mut().zip(pose.agents) {
			agent.teleop.applied(pose.cmd_seq);
			agent.pose = pose;
		}
		// Poses already in flight when we parked say nothing new.
		if !self.awake || pose.parked {
			return Ok(());
		}
		self.expire()?;
		self.publish()
	}

	fn video(&mut self, event: Event) -> Result<()> {
		let id = match &event {
			Event::Hello { .. } | Event::Limits { .. } => bail!("unexpected bridge startup event"),
			Event::Available => {
				for camera in &mut self.cameras {
					camera.admission.available();
					camera.retry(&self.bridge)?;
				}
				return Ok(());
			}
			Event::Error { id: 0, message } => bail!("GPU bridge: {message}"),
			Event::Config { id, .. } | Event::Error { id, .. } | Event::Status { id, .. } => *id,
			Event::Frame(frame) => frame.id,
		};
		// Anything else is left over from a stream we closed.
		let Some(camera) = self.cameras.iter_mut().find(|camera| camera.id == id) else {
			return Ok(());
		};
		if camera.fault.is_some() {
			return Ok(());
		}
		let fault = match event {
			Event::Status { reply, sd, hd, .. } => {
				let granted = (u8::from(sd) << SD) | (u8::from(hd) << HD);
				camera.admission.status(granted, reply);
				camera.video.stop(granted)?;
				return camera.retry(&self.bridge);
			}
			Event::Frame(frame) => {
				// A previous grant may outlive demand. Drop stragglers before they can
				// anchor a fresh timebase, but let HD's fallback start at its first SD IDR.
				let requested = camera.admission.requested();
				let wanted = match usize::from(frame.rendition) {
					SD => requested != 0,
					HD => requested & (1 << HD) != 0,
					other => bail!("the bridge named rendition {other}"),
				};
				if !wanted {
					return Ok(());
				}
				return camera.video.publish(frame);
			}
			Event::Config { rendition, init, .. } => match camera.video.configure(rendition, &init) {
				Ok(()) => return Ok(()),
				Err(err) => {
					tracing::error!(camera = %camera.name, "{err:#}");
					Fault::Mismatch
				}
			},
			Event::Error { message, .. } => {
				tracing::warn!(camera = %camera.name, "{message}");
				Fault::Retry(clock::now().saturating_add(REOPEN))
			}
			Event::Hello { .. } | Event::Limits { .. } | Event::Available => unreachable!("handled above"),
		};
		camera.fault = Some(fault);
		camera.admission = Admission::default();
		camera.video.stop(0)?;
		self.bridge.send(Request::Close { id })
	}

	fn input(&mut self, event: teleop::Event) -> Result<()> {
		let viewer = match &event {
			teleop::Event::Command(viewer, _) => {
				// Nobody watches a parked fleet, so nobody can drive it.
				if !self.awake {
					return Ok(());
				}
				viewer
			}
			teleop::Event::Left(viewer, _) => viewer,
		};
		let id = teleop::agent(viewer).to_owned();
		let agent = self
			.agents
			.iter_mut()
			.find(|agent| agent.pose.id == id)
			.context("a viewer of an unknown agent")?;
		for command in agent.teleop.apply(event, clock::now()) {
			self.sim.send(command);
		}
		Ok(())
	}

	/// What must happen even if the simulator goes quiet.
	fn tick(&mut self) -> Result<()> {
		self.expire()?;
		let now = clock::now();
		for index in 0..self.cameras.len() {
			let camera = &self.cameras[index];
			if matches!(camera.fault, Some(Fault::Retry(at)) if at <= now) && camera.wanted() != 0 {
				self.open(index)?;
			}
		}
		self.demand()
	}

	fn expire(&mut self) -> Result<()> {
		let now = clock::now();
		for agent in &mut self.agents {
			for command in agent.teleop.expire(now) {
				self.sim.send(command);
			}
		}
		Ok(())
	}

	fn publish(&mut self) -> Result<()> {
		self.seq += 1;
		let active = |rendition: usize| {
			let granted = |camera: &&Camera| camera.admission.granted() & (1 << rendition) != 0;
			self.cameras.iter().filter(granted).count() as u32
		};
		let snapshot = Snapshot {
			version: 1,
			seq: self.seq,
			timestamp_us: self.timestamp_us,
			parked: !self.awake,
			capacity: Capacity {
				hd_active: if self.awake { active(HD) } else { 0 },
				hd_max: Some(self.bridge.hd_max),
				sd_active: if self.awake { active(SD) } else { 0 },
				sd_max: Some(self.bridge.sd_max),
				degraded: self.cameras.iter().any(Camera::degraded),
			},
			agents: self
				.agents
				.iter()
				.zip(self.cameras.chunks(self.per_agent))
				.map(|(agent, cameras)| status::Agent {
					id: &agent.pose.id,
					kind: agent.pose.kind,
					cameras: cameras
						.iter()
						.map(|camera| status::Camera {
							id: &camera.name,
							video_state: camera.state(),
						})
						.collect(),
					pose: agent.pose.position,
					lease: agent.teleop.status(),
				})
				.collect(),
		};
		let snapshot = serde_json::to_value(snapshot)?;
		let elapsed = u64::try_from(clock::now().saturating_duration_since(self.started).as_micros())?;
		self.published_us = elapsed.max(self.published_us + 1);
		self.status
			.update(&snapshot, Timestamp::from_micros(self.published_us)?)?;
		Ok(())
	}
}
