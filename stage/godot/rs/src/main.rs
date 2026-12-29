use std::collections::HashMap;
use std::net::SocketAddr;
use std::num::NonZeroU16;
use std::time::Duration;

use anyhow::{Context, Result, ensure};
use moq_demos_common::DemandGate;
use moq_net::{Timescale, Timestamp, frame, track};
use serde_json::Value;
use sha2::{Digest, Sha256};
use tokio::io::BufReader;
use tokio::net::{TcpListener, TcpStream};

use moq_stage_godot::protocol::{AssetKind, EngineMessage, Lod, MAX_FRAME, decode_asset, read_message, write_message};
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
	/// State frames per second when the engine has not supplied its own timestamps.
	#[usage(long, default = "30")]
	hz: NonZeroU16,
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

struct Tracks {
	broadcast: moq_net::broadcast::Producer,
	manifest: moq_json::snapshot::Producer<Value>,
	manifest_value: Value,
	status: moq_json::snapshot::Producer<Value>,
	state: track::Producer,
	assets: HashMap<String, track::Producer>,
	encoder: StateEncoder,
	state_demand: moq_net::track::Demand,
	status_demand: moq_net::track::Demand,
	_demand_gate: DemandGate,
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
		let timestamp = Timestamp::from_micros(0)?;
		let manifest_value = default_manifest();
		manifest.update(&manifest_value, timestamp)?;
		status.update(&default_status(), timestamp)?;
		let state_demand = state.demand();
		let _demand_gate = DemandGate::new([state_demand.clone(), status_demand.clone()]);
		Ok(Self {
			broadcast: broadcast.clone(),
			state_demand,
			status_demand,
			_demand_gate,
			manifest,
			manifest_value,
			status,
			state,
			assets: HashMap::new(),
			encoder: StateEncoder::default(),
		})
	}

	fn write_state(&mut self, frame: &StateFrame) -> Result<()> {
		let bytes = self.encoder.encode(frame)?;
		ensure!(bytes.len() <= MAX_FRAME, "state frame exceeds 4 MiB");
		self.state
			.write_frame(frame::Frame::new(Timestamp::from_micros(frame.timestamp_us)?, bytes))?;
		Ok(())
	}

	fn wanted(&self) -> bool {
		self.state_demand.wanted() || self.status_demand.wanted()
	}

	fn register_asset(&mut self, id: &str, kind: AssetKind, lod: Lod, bytes: Vec<u8>) -> Result<String> {
		let byte_count = bytes.len();
		let mut hash = Sha256::new();
		hash.update(&bytes);
		let digest = format!("{:x}", hash.finalize());
		let track_name = format!("assets/{digest}");
		if !self.assets.contains_key(&track_name) {
			let info = track::Info::default()
				.with_timescale(Timescale::MICRO)
				.with_max_age(None);
			let track = self.state_track_create(&track_name, info)?;
			self.assets.insert(track_name.clone(), track);
		}
		let track = self.assets.get_mut(&track_name).expect("asset inserted");
		track.write_frame(frame::Frame::new(Timestamp::from_micros(0)?, bytes))?;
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
		self.manifest.update(&self.manifest_value, Timestamp::from_micros(0)?)?;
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
	let broadcast = moq_net::Path::new(&config.broadcast).context("invalid --broadcast")?;
	let client = config.client.init(config.quic)?;
	let origin = moq_tokio::origin::spawn();
	let route = origin
		.route(&broadcast, moq_net::origin::RouteOptions::hidden())
		.context("create broadcast")?;
	// Tracks are created before announcing, so a relay never exposes a partial Stage catalog.
	let tracks = Tracks::new(route.broadcast())?;
	route.announce().context("announce broadcast")?;
	let connection = client
		.with_publisher(&origin)
		.connect(url)
		.await
		.context("connect relay")?;
	tracing::info!(broadcast = %broadcast, socket = %config.socket, "waiting for stock Godot engine");
	let (socket, peer) = listener.accept().await.context("accept engine")?;
	tracing::info!(%peer, "Godot engine connected");
	serve_engine(socket, tracks, route.broadcast().clone(), config.stage, config.hz).await?;
	connection.closed().await.context("relay closed")?;
	Ok(())
}

async fn serve_engine(
	socket: TcpStream,
	mut tracks: Tracks,
	_broadcast: moq_net::broadcast::Producer,
	_stage: String,
	_hz: NonZeroU16,
) -> Result<()> {
	let (reader, mut writer) = socket.into_split();
	let mut reader = BufReader::new(reader);
	let mut demand_tick = tokio::time::interval(Duration::from_millis(250));
	let mut last_demand = false;
	loop {
		tokio::select! {
			message = read_message(&mut reader) => {
				let Some(message) = message? else { break };
				match message {
					EngineMessage::SetManifest { manifest } => { tracks.manifest.update(&manifest, Timestamp::from_micros(0)?)?; },
					EngineMessage::PoseFrame { timestamp_us, keyframe, entities, cameras } => tracks.write_state(&StateFrame { revision: 1, timestamp_us, keyframe, entities, cameras })?,
					EngineMessage::Telemetry(telemetry) => { tracks.status.update(&serde_json::to_value(telemetry)?, Timestamp::from_micros(0)?)?; },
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
				if active != last_demand {
					write_message(&mut writer, &serde_json::json!({"type":"Demand","active":active})).await?;
					last_demand = active;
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
