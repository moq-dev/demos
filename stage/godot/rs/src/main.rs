use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::{Context, Result, ensure};
use kio::clock::{self, Instant};
use moq_demos_common::{DemandGate, Departure, ExclusiveLease, Viewer, ViewerFollower, ViewerHandler};
use moq_net::{Timescale, Timestamp, frame, track};
use serde_json::Value;
use sha2::{Digest, Sha256};
use tokio::io::BufReader;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::mpsc;

use moq_stage_godot::protocol::{
	AssetKind, CommandKind, EngineMessage, Lod, MAX_FRAME, Timestamp as CommandTimestamp, decode_asset, read_message,
	write_message,
};
use moq_stage_godot::teleop::sanitize;
use moq_stage_godot::wire::{StateEncoder, StateFrame};

#[derive(usage_rs::Cli, Clone)]
#[usage(unknown_flags = "error", args_override_self = false)]
#[usage(name = "moq-stage-godot")]
#[usage(completion, settings, unknown_env(prefix = "MOQ_"))]
struct Config {
	/// Stage name below the `stage/` broadcast prefix.
	#[usage(long, default = "bay")]
	stage: String,
	/// Local engine-ingest TCP address. Godot connects to this address.
	#[usage(long, default = "127.0.0.1:4777")]
	socket: SocketAddr,
	/// MoQ broadcast path.
	#[usage(long, default = "stage/bay")]
	broadcast: String,
	#[usage(flatten)]
	client: moq_tokio::connect::Peer,
	#[usage(flatten)]
	quic: moq_tokio::quic::Config,
	#[usage(flatten)]
	log: moq_tokio::Log,
}

impl Config {
	fn parse_args() -> Self {
		let args: Vec<std::ffi::OsString> = std::env::args_os().collect();
		let argv: Vec<&std::ffi::OsStr> = args.iter().skip(1).map(std::ffi::OsString::as_os_str).collect();
		if let Some(reply) = Self::completion_request(args.get(1..).unwrap_or_default()) {
			print!("{reply}");
			std::process::exit(0);
		}
		Self::parse_from(&argv)
			.unwrap_or_else(|err| moq_tokio::cli::answer(Self::spec(), Self::command(), &argv, err).exit())
	}
}

#[derive(Clone)]
struct TeleopHub {
	leases: Arc<Mutex<HashMap<String, ExclusiveLease<String>>>>,
	commands: mpsc::Sender<EngineMessage>,
}

impl ViewerHandler for TeleopHub {
	fn accepts(&self, path: &moq_net::Path) -> bool {
		let parts: Vec<_> = path.as_str().split('/').collect();
		parts.len() == 5 && parts[0] == "viewer" && parts[1] == "stage"
	}

	async fn left(&self, viewer: Viewer, reason: Departure) {
		if let Some(agent) = viewer.id.split('/').nth(3)
			&& let Ok(mut leases) = self.leases.lock()
			&& let Some(lease) = leases.get_mut(agent)
		{
			lease.left(&viewer, reason);
		}
	}

	async fn read(&self, viewer: &Viewer, broadcast: moq_net::broadcast::Consumer) -> Result<()> {
		let agent = viewer
			.id
			.split('/')
			.nth(3)
			.context("control path lacks agent")?
			.to_string();
		let mut config = moq_json::snapshot::consumer::Config::default();
		config.max_size = Some(1024);
		let mut controls = moq_json::snapshot::Consumer::<Value>::new(broadcast.track("control")?, config);
		while let Some(snapshot) = controls.latest().await? {
			let value = snapshot.value;
			let kind: CommandKind =
				serde_json::from_value(value.get("kind").cloned().context("missing command kind")?)?;
			let values = value.get("values").cloned().unwrap_or_else(|| serde_json::json!({}));
			let sequence = value
				.get("sequence")
				.and_then(Value::as_u64)
				.context("missing command sequence")?;
			let timestamps: Vec<CommandTimestamp> =
				serde_json::from_value(value.get("timestamps").cloned().context("missing timestamps")?)?;
			let command = sanitize(kind, &values, sequence, &timestamps)?;
			let accepted = self
				.leases
				.lock()
				.expect("lease mutex poisoned")
				.entry(agent.clone())
				.or_default()
				.accept(viewer, command.lease_key(), clock::now());
			if accepted {
				self.commands
					.send(EngineMessage::TeleopCommand {
						agent_id: agent.clone(),
						kind,
						values,
						sequence,
						timestamps,
					})
					.await
					.map_err(|_| anyhow::anyhow!("engine command channel closed"))?;
			}
		}
		Ok(())
	}
}

struct Tracks {
	broadcast: moq_net::broadcast::Producer,
	manifest: moq_json::snapshot::Producer<Value>,
	manifest_value: Value,
	status: moq_json::snapshot::Producer<Value>,
	state: track::Producer,
	state_group: Option<moq_net::group::Producer>,
	assets: HashMap<String, track::Producer>,
	encoder: StateEncoder,
	state_demand: moq_net::track::Demand,
	status_demand: moq_net::track::Demand,
	demand_gate: DemandGate,
	started: Instant,
	revision: u32,
}

impl Tracks {
	fn new(broadcast: &moq_net::broadcast::Producer) -> Result<Self> {
		let info = track::Info::default().with_timescale(Timescale::MICRO);
		let manifest_track = broadcast
			.create_track("manifest", info.clone().with_compression(track::Compression::Deflate))
			.context("manifest track")?;
		let status_track = broadcast
			.create_track("status", info.clone().with_compression(track::Compression::Deflate))
			.context("status track")?;
		let state = broadcast
			.create_track("state", info.clone().with_max_age(Duration::from_secs(1)))
			.context("state track")?;
		let status_demand = status_track.demand();
		let config = moq_json::snapshot::Config::default().with_deltas(false);
		let mut manifest = moq_json::snapshot::Producer::new(manifest_track, config.clone());
		let mut status = moq_json::snapshot::Producer::new(status_track, config);
		let started = clock::now();
		let timestamp = Timestamp::from_micros(0)?;
		let manifest_value = default_manifest();
		manifest.update(&manifest_value, timestamp)?;
		status.update(&default_status(), timestamp)?;
		let state_demand = state.demand();
		let demand_gate = DemandGate::new([state_demand.clone(), status_demand.clone()]);
		Ok(Self {
			broadcast: broadcast.clone(),
			state_demand,
			status_demand,
			demand_gate,
			started,
			revision: 1,
			manifest,
			manifest_value,
			status,
			state,
			state_group: None,
			assets: HashMap::new(),
			encoder: StateEncoder::default(),
		})
	}

	fn write_state(&mut self, frame: &StateFrame) -> Result<()> {
		let bytes = self.encoder.encode(frame)?;
		ensure!(bytes.len() <= MAX_FRAME, "state frame exceeds 4 MiB");
		let timestamp = Timestamp::from_micros(frame.timestamp_us)?;
		let keyframe = bytes.get(1).is_some_and(|flags| flags & 1 != 0);
		if keyframe {
			if let Some(group) = self.state_group.take() {
				group.finish()?;
			}
			self.state_group = Some(self.state.append_group(frame::Frame::new(timestamp, bytes))?);
		} else {
			let group = self.state_group.as_mut().context("delta arrived before a keyframe")?;
			group.write_frame(frame::Frame::new(timestamp, bytes))?;
		}
		Ok(())
	}

	fn set_manifest(&mut self, mut value: Value) -> Result<()> {
		if let (Some(target), Some(registered)) = (
			value["assets"].as_object_mut(),
			self.manifest_value["assets"].as_object(),
		) {
			for (id, asset) in registered {
				target.entry(id.clone()).or_insert_with(|| asset.clone());
			}
		}
		self.revision = self.revision.saturating_add(1);
		value["revision"] = self.revision.into();
		self.manifest_value = value;
		self.manifest.update(&self.manifest_value, self.timestamp()?)?;
		Ok(())
	}

	fn update_status(&mut self, mut status: Value) -> Result<()> {
		if !status["agents"].is_object() {
			status["agents"] = serde_json::json!({});
		}
		if !status["tickHz"].is_number() {
			status["tickHz"] = 0.into();
		}
		if !status["equivalentVideoKbps"].is_number() {
			status["equivalentVideoKbps"] = 0.into();
		}
		status["demand"] = self.wanted().into();
		status["parked"] = (!self.wanted()).into();
		self.status.update(&status, self.timestamp()?)?;
		Ok(())
	}

	fn wanted(&self) -> bool {
		self.state_demand.wanted() || self.status_demand.wanted()
	}

	fn timestamp(&self) -> Result<Timestamp> {
		let micros = clock::now().saturating_duration_since(self.started).as_micros();
		Timestamp::from_micros(u64::try_from(micros).unwrap_or(u64::MAX)).map_err(Into::into)
	}

	fn register_asset(&mut self, id: &str, kind: AssetKind, lod: Lod, bytes: Vec<u8>) -> Result<String> {
		let byte_count = bytes.len();
		let mut hash = Sha256::new();
		hash.update(&bytes);
		let digest = format!("{:x}", hash.finalize());
		let track_name = format!("assets/{digest}");
		let new_track = !self.assets.contains_key(&track_name);
		if new_track {
			let info = track::Info::default()
				.with_timescale(Timescale::MICRO)
				.with_max_age(None);
			let track = self.state_track_create(&track_name, info)?;
			self.assets.insert(track_name.clone(), track);
		}
		let timestamp = self.timestamp()?;
		let track = self.assets.get_mut(&track_name).expect("asset inserted");
		if new_track {
			let mut chunks = bytes.chunks(65_536);
			let first = chunks.next().context("asset is empty")?;
			let mut group = track.append_group(frame::Frame::new(timestamp, first.to_vec()))?;
			for chunk in chunks {
				group.write_frame(frame::Frame::new(timestamp, chunk.to_vec()))?;
			}
			group.finish()?;
		}
		let kind = match kind {
			AssetKind::Glb => "glb",
			AssetKind::Spz => "spz",
		};
		let asset = self.manifest_value["assets"]
			.as_object_mut()
			.context("manifest assets must be an object")?
			.entry(id.to_string())
			.or_insert_with(|| serde_json::json!({"kind": kind, "lods": {}}));
		let lod_name = match lod {
			Lod::Coarse => "coarse",
			Lod::Fine => "fine",
		};
		asset["lods"][lod_name] = serde_json::json!({"track":track_name,"sha256":digest,"bytes":byte_count});
		self.revision = self.revision.saturating_add(1);
		self.manifest_value["revision"] = self.revision.into();
		self.manifest.update(&self.manifest_value, self.timestamp()?)?;
		tracing::debug!(asset_id = id, ?lod, %track_name, "published immutable asset");
		Ok(track_name)
	}

	fn state_track_create(&self, name: &str, info: track::Info) -> Result<track::Producer> {
		self.broadcast
			.create_track(name, info)
			.with_context(|| format!("asset track {name}"))
	}
}

fn default_manifest() -> Value {
	serde_json::json!({"version":1,"revision":1,"bounds":{"min":[-5,0,-5],"max":[5,5,5]},"targetHz":30,"cameraPolicy":{"defaultCamera":"director","allowFreeCam":true},"assets":{},"entities":[],"cameras":[{"id":"director","label":"Director","fovDeg":60,"near":0.125,"far":100}],"videoTextures":[]})
}

fn default_status() -> Value {
	serde_json::json!({"tickHz":0,"demand":false,"parked":true,"equivalentVideoKbps":0,"agents":{}})
}

async fn run(config: Config) -> Result<()> {
	let url = config.client.target.url.clone().context("--connect is required")?;
	let listener = TcpListener::bind(config.socket).await.context("bind engine socket")?;
	let broadcast_name = if config.broadcast == "stage/bay" {
		format!("stage/{}", config.stage)
	} else {
		config.broadcast
	};
	let broadcast = moq_net::Path::new(&broadcast_name).context("invalid --broadcast")?;
	let client = config.client.init(config.quic)?;
	let origin = moq_tokio::origin::spawn();
	let viewers = moq_tokio::origin::spawn();
	let route = origin
		.route(&broadcast, moq_net::origin::RouteOptions::hidden())
		.context("create broadcast")?;
	// Tracks are created before announcing, so a relay never exposes a partial Stage catalog.
	let tracks = Tracks::new(route.broadcast())?;
	route.announce().context("announce broadcast")?;
	let connection = client
		.with_publisher(&origin)
		.with_subscriber(viewers.clone())
		.connect(url)
		.await
		.context("connect relay")?;
	tracing::info!(broadcast = %broadcast, socket = %config.socket, "waiting for stock Godot engine");
	let (socket, peer) = listener.accept().await.context("accept engine")?;
	tracing::info!(%peer, "Godot engine connected");
	let (commands, mut receiver) = mpsc::channel(32);
	let hub = TeleopHub {
		leases: Arc::new(Mutex::new(HashMap::new())),
		commands,
	};
	let follower = ViewerFollower::default();
	let viewer_origin = viewers.consume();
	let result = tokio::select! {
		result = serve_engine(socket, tracks, route.broadcast().clone(), &mut receiver) => result,
		result = follower.run(&viewer_origin, hub) => result,
		result = connection.closed() => result.map_err(Into::into),
	};
	route.broadcast().close();
	result
}

async fn serve_engine(
	socket: TcpStream,
	mut tracks: Tracks,
	_broadcast: moq_net::broadcast::Producer,
	commands: &mut mpsc::Receiver<EngineMessage>,
) -> Result<()> {
	let (reader, mut writer) = socket.into_split();
	let (messages, mut incoming) = tokio::sync::mpsc::channel(8);
	tokio::spawn(async move {
		let mut reader = BufReader::new(reader);
		while let Ok(Some(message)) = read_message(&mut reader).await {
			if messages.send(message).await.is_err() {
				break;
			}
		}
	});
	let mut demand_tick = tokio::time::interval(Duration::from_millis(250));
	let mut last_demand = None;
	loop {
		if !tracks.wanted() {
			tokio::select! {
				result = tracks.demand_gate.wait() => result?,
				_ = demand_tick.tick() => {
					if last_demand != Some(false) {
						write_message(&mut writer, &serde_json::json!({"type":"Demand","active":false})).await?;
						tracks.update_status(default_status())?;
						last_demand = Some(false);
					}
				},
				Some(command) = commands.recv() => { write_message(&mut writer, &command).await?; continue; },
				message = incoming.recv() => {
					let Some(message) = message else { break };
					match message {
						EngineMessage::SetManifest { manifest } => tracks.set_manifest(manifest)?,
						EngineMessage::RegisterAsset { asset_id, kind, lod, bytes } => { tracks.register_asset(&asset_id, kind, lod, decode_asset(&bytes, lod)?)?; },
						EngineMessage::Telemetry(telemetry) => tracks.update_status(serde_json::to_value(telemetry)?)?,
						_ => {},
					}
					continue;
				}
			}
		}
		tokio::select! {
			Some(command) = commands.recv() => write_message(&mut writer, &command).await?,
			message = incoming.recv() => {
				let Some(message) = message else { break };
				match message {
					EngineMessage::SetManifest { manifest } => tracks.set_manifest(manifest)?,
					EngineMessage::PoseFrame { timestamp_us, keyframe, entities, cameras } => tracks.write_state(&StateFrame { revision: tracks.revision, timestamp_us, keyframe, entities, cameras })?,
					EngineMessage::Telemetry(telemetry) => tracks.update_status(serde_json::to_value(telemetry)?)?,
					EngineMessage::RegisterAsset { asset_id, kind, lod, bytes } => {
						let decoded = decode_asset(&bytes, lod)?;
						let track_name = tracks.register_asset(&asset_id, kind, lod, decoded.clone())?;
						let digest = track_name.strip_prefix("assets/").unwrap_or_default();
						let response = serde_json::json!({"type":"AssetRegistered","assetId":asset_id,"sha256":digest,"bytes":decoded.len()});
						write_message(&mut writer, &response).await?;
					},
					EngineMessage::Demand { .. } => {},
					EngineMessage::TeleopCommand { agent_id, kind, values, sequence, timestamps } => {
						let command = sanitize(kind, &values, sequence, &timestamps)?;
						write_message(&mut writer, &serde_json::json!({"type":"teleopCommand","agentId":agent_id,"kind":kind,"values":values,"sequence":sequence,"timestamps":timestamps,"sanitized":format!("{command:?}")})).await?;
					},
				}
			},
			_ = demand_tick.tick() => {
				let active = tracks.wanted();
				if last_demand != Some(active) {
					write_message(&mut writer, &serde_json::json!({"type":"Demand","active":active})).await?;
					tracks.update_status(default_status())?;
					last_demand = Some(active);
				}
			}
		}
	}
	Ok(())
}

#[tokio::main]
async fn main() -> Result<()> {
	let config = Config::parse_args();
	config.log.init()?;
	tokio::select! {
		result = run(config) => result,
		result = tokio::signal::ctrl_c() => result.context("failed to listen for ctrl-c"),
	}
}

#[cfg(test)]
mod test {
	use super::*;

	#[test]
	fn default_manifest_has_a_director_camera() {
		assert_eq!(default_manifest()["cameras"][0]["id"], "director");
	}
}
