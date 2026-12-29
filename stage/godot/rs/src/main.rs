use std::collections::{HashMap, HashSet};
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result, ensure};
use kio::clock::{self, Instant};
use moq_demos_common::{DemandGate, ViewerFollower};
use moq_net::{Timescale, Timestamp, frame, track};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use tokio::io::BufReader;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::mpsc;

use moq_stage_godot::protocol::{AssetKind, EngineMessage, Lod, Telemetry, decode_asset, read_message, write_message};
use moq_stage_godot::teleop::{self, Agent, Event, Followers};
use moq_stage_godot::wire::{MAX_CAMERAS, MAX_ENTITIES, StateEncoder, StateFrame};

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

	fn check_deprecated(&self) -> Result<()> {
		let mut deprecated = self.client.deprecated();
		deprecated.extend(self.quic.deprecated());
		ensure!(deprecated.is_empty(), "{deprecated}");
		Ok(())
	}
}

// The catalog is private until the engine commits the complete scene. Keep
// producers alive so late joiners can retrieve the same immutable groups.
#[derive(Default)]
struct Catalog {
	assets: serde_json::Map<String, Value>,
	tracks: HashMap<String, track::Producer>,
}

impl Catalog {
	fn register(
		&mut self,
		broadcast: &moq_net::broadcast::Producer,
		id: String,
		kind: AssetKind,
		lod: Lod,
		data: &str,
	) -> Result<()> {
		ensure!(!id.is_empty() && id.len() <= 1024, "invalid asset id");
		ensure!(
			self.assets.len() < 256 || self.assets.contains_key(&id),
			"too many assets"
		);
		let asset = self.assets.entry(id).or_insert_with(|| json!({"kind":kind,"lods":{}}));
		let level = match lod {
			Lod::Fine => "fine",
			Lod::Coarse => "coarse",
		};
		ensure!(
			asset["kind"] == json!(kind) && asset["lods"].get(level).is_none(),
			"conflicting asset registration"
		);
		let bytes = decode_asset(data, lod)?;
		let digest = hex::encode(Sha256::digest(&bytes));
		let name = format!("assets/{digest}");
		if !self.tracks.contains_key(&name) {
			let info = track::Info::default()
				.with_timescale(Timescale::MICRO)
				.with_max_age(None);
			let track = broadcast.create_track(name.as_str(), info).context("asset track")?;
			let mut frames = bytes
				.chunks(65_536)
				.map(|chunk| frame::Frame::new(Timestamp::from_micros(0).unwrap(), chunk.to_vec()));
			let mut group = track.append_group(frames.next().context("empty asset")?)?;
			for frame in frames {
				group.write_frame(frame)?;
			}
			group.finish()?;
			self.tracks.insert(name.clone(), track);
		}
		asset["lods"][level] = json!({"track":name,"sha256":digest,"bytes":bytes.len()});
		Ok(())
	}
}

struct Scene {
	revision: u32,
	dynamic: HashSet<u32>,
	cameras: usize,
	controls: Arc<teleop::Controls>,
}

impl Scene {
	fn parse(manifest: &Value, catalog: &Catalog) -> Result<Self> {
		ensure!(
			manifest["version"] == 1 && manifest["environment"].is_object() && manifest["targetHz"] == 30,
			"expected a Stage v1 scene at 30 Hz"
		);
		ensure!(
			catalog.assets.values().all(|a| a["lods"]["fine"].is_object()),
			"missing fine LOD"
		);
		if let Some(id) = manifest["environment"].get("splatAssetId") {
			ensure!(
				catalog
					.assets
					.get(id.as_str().context("invalid SPZ id")?)
					.is_some_and(|a| a["kind"] == "spz"),
				"unregistered SPZ"
			);
		}
		let entities = manifest["entities"].as_array().context("missing entities")?;
		let cameras = manifest["cameras"].as_array().context("missing cameras")?;
		ensure!(
			entities.len() <= MAX_ENTITIES && (1..=MAX_CAMERAS).contains(&cameras.len()),
			"invalid scene counts"
		);
		let mut ids = HashSet::new();
		let mut dynamic = HashSet::new();
		for entity in entities {
			let id = u32::try_from(entity["id"].as_u64().context("missing entity id")?)?;
			ensure!(ids.insert(id), "duplicate entity ID");
			if matches!(entity["kind"].as_str(), Some("dynamic" | "robot")) {
				dynamic.insert(id);
			}
			if let Some(name) = entity.get("assetId") {
				ensure!(
					catalog
						.assets
						.get(name.as_str().context("invalid asset id")?)
						.is_some_and(|a| a["kind"] == "glb"),
					"unregistered GLB"
				);
			}
		}
		let mut views = HashSet::new();
		for camera in cameras {
			ensure!(
				views.insert(camera["id"].as_str().context("missing camera id")?),
				"duplicate camera ID"
			);
		}
		ensure!(
			views.contains(
				manifest["cameraPolicy"]["defaultCamera"]
					.as_str()
					.context("missing default camera")?
			),
			"unknown camera"
		);
		Ok(Self {
			revision: 1,
			dynamic,
			cameras: cameras.len(),
			controls: Arc::new(teleop::controls(entities)?),
		})
	}
}

struct Tracks {
	_manifest: moq_json::snapshot::Producer<Value>,
	_catalog: Catalog,
	status: moq_json::snapshot::Producer<Value>,
	state: track::Producer,
	group: Option<moq_net::group::Producer>,
	encoder: StateEncoder,
	state_demand: track::Demand,
	status_demand: track::Demand,
	gate: DemandGate,
	start: Instant,
	last_status: u64,
	scene: Scene,
}

impl Tracks {
	fn new(broadcast: &moq_net::broadcast::Producer, mut catalog: Catalog, mut value: Value) -> Result<Self> {
		let scene = Scene::parse(&value, &catalog)?;
		value["revision"] = scene.revision.into();
		value["assets"] = Value::Object(std::mem::take(&mut catalog.assets));
		let info = track::Info::default().with_timescale(Timescale::MICRO);
		let json_track =
			|name: &str| broadcast.create_track(name, info.clone().with_compression(track::Compression::Deflate));
		let config = moq_json::snapshot::Config::default().with_deltas(false);
		let mut manifest =
			moq_json::snapshot::Producer::new(json_track("manifest").context("manifest track")?, config.clone());
		manifest.update(&value, Timestamp::from_micros(0)?)?;
		let status = json_track("status").context("status track")?;
		let status_demand = status.demand();
		let status = moq_json::snapshot::Producer::new(status, config);
		let state = broadcast
			.create_track("state", info.with_max_age(Duration::from_secs(1)))
			.context("state track")?;
		let state_demand = state.demand();
		let gate = DemandGate::new([state_demand.clone(), status_demand.clone()]);
		Ok(Self {
			_manifest: manifest,
			_catalog: catalog,
			status,
			state,
			group: None,
			encoder: StateEncoder::default(),
			state_demand,
			status_demand,
			gate,
			start: clock::now(),
			last_status: 0,
			scene,
		})
	}

	fn wanted(&self) -> bool {
		self.state_demand.wanted() || self.status_demand.wanted()
	}

	async fn changed(&mut self, active: bool) -> Result<()> {
		if !active {
			self.gate.wait().await?;
		} else {
			tokio::select! {
				result = self.state_demand.wanted_changed() => { result?; },
				result = self.status_demand.wanted_changed() => { result?; }
			}
		}
		Ok(())
	}

	fn status(&mut self, active: bool, telemetry: &Telemetry, agents: &HashMap<String, Agent>) -> Result<()> {
		let agents: serde_json::Map<_, _> = agents.iter().map(|(name, a)| (name.clone(), a.status())).collect();
		let status = json!({
			"agents": agents,
			"demand": active,
			"parked": !active,
			"tickHz": if active { telemetry.tick_hz } else { 0. },
			"equivalentVideoKbps": telemetry.equivalent_video_kbps,
		});
		let elapsed = u64::try_from(clock::now().saturating_duration_since(self.start).as_micros())?;
		self.last_status = elapsed.max(self.last_status + 1);
		self.status.update(&status, Timestamp::from_micros(self.last_status)?)?;
		Ok(())
	}

	fn pose(&mut self, frame: StateFrame) -> Result<()> {
		ensure!(
			frame.entities.len() == self.scene.dynamic.len()
				&& frame.entities.iter().all(|e| self.scene.dynamic.contains(&e.id)),
			"pose must cover the dynamic actors"
		);
		ensure!(
			frame.cameras.len() == self.scene.cameras
				&& frame.cameras.iter().all(|c| usize::from(c.index) < self.scene.cameras),
			"pose must cover all cameras"
		);
		let bytes = self.encoder.encode(&frame)?;
		let keyframe = bytes[1] & 1 != 0;
		let frame = frame::Frame::new(Timestamp::from_micros(frame.timestamp_us)?, bytes);
		if keyframe {
			if let Some(group) = self.group.take() {
				group.finish()?;
			}
			self.group = Some(self.state.append_group(frame)?);
		} else {
			self.group
				.as_mut()
				.context("delta before keyframe")?
				.write_frame(frame)?;
		}
		Ok(())
	}
}

async fn stream(
	mut tracks: Tracks,
	mut writer: tokio::net::tcp::OwnedWriteHalf,
	mut input: mpsc::Receiver<Event>,
	mut messages: mpsc::Receiver<Result<EngineMessage>>,
) -> Result<()> {
	let mut agents: HashMap<_, _> = tracks
		.scene
		.controls
		.keys()
		.map(|id| (id.clone(), Agent::default()))
		.collect();
	let mut active = false;
	let mut telemetry = Telemetry::default();
	let mut deadline = clock::now().saturating_add(teleop::HEARTBEAT);
	tracks.status(active, &telemetry, &agents)?;
	write_message(&mut writer, &json!({"type":"Demand","active":false})).await?;
	loop {
		let message = loop {
			let mut event = None;
			tokio::select! {
				incoming = messages.recv() => break incoming.context("engine reader stopped")??,
				changed = tracks.changed(active) => changed?,
				Some(next) = input.recv() => event = Some(next),
				_ = clock::sleep_until(deadline) => deadline = clock::now().saturating_add(teleop::HEARTBEAT),
			}
			let mut dirty = false;
			let now = clock::now();
			for (name, agent) in &mut agents {
				if agent.expire(now) {
					write_message(&mut writer, &teleop::release(name)).await?;
					dirty = true;
				}
			}
			if let Some(event) = event {
				let viewer = match &event {
					Event::Left(v, _) | Event::Command(v, _) => v,
				};
				let id = viewer.id.split_once('/').context("missing agent")?.0.to_owned();
				let agent = agents.get_mut(&id).context("unknown agent")?;
				if let Some(command) = agent.apply(&id, event, now) {
					write_message(&mut writer, &command).await?;
					dirty = true;
				}
			}
			if tracks.wanted() != active {
				active = !active;
				telemetry.tick_hz = 0.;
				if !active && let Some(group) = tracks.group.take() {
					group.finish()?;
				}
				write_message(&mut writer, &json!({"type":"Demand","active":active})).await?;
				dirty = true;
			}
			if dirty {
				tracks.status(active, &telemetry, &agents)?;
			}
		};
		match message {
			EngineMessage::PoseFrame {
				timestamp_us,
				keyframe,
				entities,
				cameras,
			} => {
				if active {
					tracks.pose(StateFrame {
						revision: tracks.scene.revision,
						timestamp_us,
						keyframe: keyframe || tracks.group.is_none(),
						entities,
						cameras,
					})?;
				}
			}
			EngineMessage::Telemetry(value) => {
				ensure!(
					value.tick_hz >= 0. && value.equivalent_video_kbps >= 0.,
					"invalid telemetry"
				);
				telemetry = value;
				tracks.status(active, &telemetry, &agents)?;
			}
			_ => anyhow::bail!("catalog already committed"),
		}
	}
}

async fn publish(socket: TcpStream, route: &moq_net::origin::Route, viewers: &moq_net::origin::Consumer) -> Result<()> {
	socket.set_nodelay(true)?;
	let (reader, writer) = socket.into_split();
	let mut reader = BufReader::new(reader);
	let mut catalog = Catalog::default();
	let tracks = loop {
		match read_message(&mut reader).await? {
			EngineMessage::RegisterAsset {
				asset_id,
				kind,
				lod,
				bytes,
			} => catalog.register(route.broadcast(), asset_id, kind, lod, &bytes)?,
			EngineMessage::SetManifest { manifest } => break Tracks::new(route.broadcast(), catalog, manifest)?,
			_ => anyhow::bail!("expected asset or manifest"),
		}
	};
	let (events, input) = mpsc::channel(1);
	let followers = Followers {
		controls: tracks.scene.controls.clone(),
		events,
	};
	let follower = ViewerFollower::default();
	let (messages_tx, messages_rx) = mpsc::channel(1);
	tokio::spawn(async move {
		let mut reader = reader;
		loop {
			let result = read_message(&mut reader).await;
			if messages_tx.send(result).await.is_err() {
				break;
			}
		}
	});
	route.announce()?;
	tokio::select! {
		result = stream(tracks, writer, input, messages_rx) => result,
		result = follower.run(viewers, followers) => result,
	}
}

async fn run(config: Config) -> Result<()> {
	ensure!(config.socket.ip().is_loopback(), "the engine socket must be loopback");
	ensure!(
		moq_net::Path::new(&config.stage)?.parts().count() == 1,
		"invalid stage name"
	);
	let listener = TcpListener::bind(config.socket).await?;

	let url = config.client.target.url.clone().context("--connect is required")?;
	let client = config.client.init(config.quic)?;
	let origin = moq_tokio::origin::spawn();
	let incoming = moq_tokio::origin::spawn();
	let viewers = incoming
		.consume()
		.scope(format!("viewer/stage/{}", config.stage), &moq_net::Prefixes::all())?;
	let route = origin.route(
		format!("stage/{}", config.stage),
		moq_net::origin::RouteOptions::hidden(),
	)?;
	let connection = client
		.with_reconnect(false)
		.with_publisher(&origin)
		.with_subscriber(incoming)
		.connect(url)
		.await?;
	println!("Engine socket {}", listener.local_addr()?);
	let result = tokio::select! {
		result = async {
			let (socket, _) = listener.accept().await?;
			publish(socket, &route, &viewers).await
		} => result,
		result = connection.closed() => { result?; anyhow::bail!("relay disconnected") },
	};
	route.broadcast().close();
	result
}

#[tokio::main]
async fn main() -> Result<()> {
	let config = Config::parse_args();
	config.log.init()?;
	config.check_deprecated()?;
	tokio::select! {
		result = run(config) => result,
		result = tokio::signal::ctrl_c() => result.context("failed to listen for ctrl-c"),
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use base64::Engine;
	use moq_net::broadcast;

	#[tokio::test]
	async fn late_viewer_reads_one_chunked_group_per_digest() -> Result<()> {
		let stage = broadcast::Producer::new(Default::default());
		let mut catalog = Catalog::default();
		let bytes = include_bytes!("../../../fixtures/fine.glb");
		let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
		let manifest: Value = serde_json::from_str(include_str!("../../../fixtures/manifest.json"))?;
		let chunks: Value = serde_json::from_str(include_str!("../../../fixtures/chunks.json"))?;
		let reference = &manifest["assets"]["panel"]["lods"]["fine"];
		for id in ["panel", "copy"] {
			catalog.register(&stage, id.into(), AssetKind::Glb, Lod::Fine, &encoded)?;
			assert_eq!(&catalog.assets[id]["lods"]["fine"], reference);
		}
		assert_eq!(catalog.tracks.len(), 1);
		let track = stage.consume().track(reference["track"].as_str().unwrap())?;
		let mut sub = track.subscribe(None).await?;
		assert_eq!(sub.info().max_age, None);
		let mut group = sub.newest_group().await?.unwrap();
		let mut lengths = Vec::new();
		let mut received = Vec::new();
		while let Some(frame) = group.read_frame().await? {
			lengths.push(frame.payload.len());
			received.extend_from_slice(&frame.payload);
		}
		assert_eq!(chunks["fine.glb"], json!(lengths));
		assert_eq!(received, bytes);
		Ok(())
	}

	#[tokio::test]
	async fn demand_parks_until_either_live_track_is_wanted() -> Result<()> {
		let stage = broadcast::Producer::new(Default::default());
		let mut manifest: Value = serde_json::from_str(include_str!("../../../fixtures/manifest.json"))?;
		let catalog = Catalog {
			assets: manifest["assets"].take().as_object().unwrap().clone(),
			..Default::default()
		};
		let mut tracks = Tracks::new(&stage, catalog, manifest)?;
		let viewer = stage.consume();
		let _manifest = viewer.track("manifest")?.subscribe(None).await?;
		assert!(!tracks.wanted());
		let state = viewer.track("state")?.subscribe(None).await?;
		tracks.changed(false).await?;
		assert!(tracks.wanted());
		let status = viewer.track("status")?.subscribe(None).await?;
		drop(state);
		assert!(tracks.wanted());
		drop(status);
		assert!(!tracks.wanted());
		let _status = viewer.track("status")?.subscribe(None).await?;
		tracks.changed(false).await?;
		assert!(tracks.wanted());
		Ok(())
	}
}
