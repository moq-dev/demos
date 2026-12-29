//! A viewer and a pilot in a second session on a local relay.
use std::time::Duration;

use anyhow::{Context, Result, ensure};
use moq_json::snapshot;
use moq_net::{Timescale, Timestamp, broadcast, track};
use moq_stage_godot::wire::decode_state;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

async fn assets(scene: &broadcast::Consumer, manifest: &Value) -> Result<()> {
	for entity in manifest["entities"].as_array().context("missing entities")? {
		let id = entity["assetId"].as_str().context("missing GLB")?;
		ensure!(manifest["assets"][id]["kind"] == "glb");
	}
	for (id, asset) in manifest["assets"].as_object().context("missing catalog")? {
		let lod = &asset["lods"]["fine"];
		let name = lod["track"].as_str().context("missing track")?;
		let mut sub = scene.track(name)?.subscribe(None).await?;
		let mut group = sub.newest_group().await?.context("missing asset group")?;
		let mut bytes = Vec::new();
		while let Some(frame) = group.read_frame().await? {
			ensure!((1..=65536).contains(&frame.payload.len()));
			bytes.extend_from_slice(&frame.payload);
			ensure!(bytes.len() <= moq_stage_godot::protocol::MAX_ASSET);
		}
		let digest = hex::encode(Sha256::digest(&bytes));
		ensure!(lod["bytes"] == bytes.len() && lod["sha256"] == digest && name == format!("assets/{digest}"));
		if asset["kind"] == "glb" {
			ensure!(bytes.starts_with(b"glTF\x02\0\0\0") && bytes.len() >= 20);
			let length = u32::from_le_bytes(bytes[12..16].try_into()?) as usize;
			let gltf: Value = serde_json::from_slice(bytes.get(20..20 + length).context("bad GLB JSON length")?)?;
			ensure!(gltf["meshes"].as_array().is_some_and(|m| !m.is_empty()), "empty GLB");
			ensure!(gltf["buffers"][0].get("uri").is_none(), "external buffer");
		}
		println!("Verified {id} ({} bytes)", bytes.len());
	}
	Ok(())
}

async fn states(scene: &broadcast::Consumer, manifest: &Value) -> Result<()> {
	let entities = manifest["entities"].as_array().context("missing entities")?;
	let ids = entities
		.iter()
		.filter_map(|e| e["id"].as_u64()?.try_into().ok())
		.collect();
	let camera_count = manifest["cameras"].as_array().context("missing cameras")?.len();
	let mut sub = scene.track("state")?.subscribe(None).await?;
	let mut group = sub.newest_group().await?.context("missing state")?;
	let mut times = Vec::new();
	while let Some(frame) = group.read_frame().await? {
		let bytes = frame.payload;
		let state = decode_state(&bytes, &ids, camera_count)?;
		ensure!(state.keyframe == times.is_empty() && state.revision == 1);
		let ts = state.timestamp_us;
		ensure!(frame.timestamp.as_micros()? == u128::from(ts));
		if times.is_empty() {
			ensure!(
				state.entities.len() == 3 && state.cameras.len() == 2,
				"expected three actors and two cameras"
			);
		}
		times.push(ts);
	}
	ensure!(
		times.len() > 1 && times.windows(2).all(|t| t[1] > t[0]),
		"missing deltas"
	);
	let hz = (times.len() - 1) as f64 * 1e6 / (times.last().unwrap() - times[0]) as f64;
	ensure!(hz.round() == 30., "observed {hz} Hz");
	println!("Verified state keyframe and deltas at {hz:.1} Hz");
	Ok(())
}

async fn status_until(status: &mut snapshot::Consumer<Value>, accept: impl Fn(&Value) -> bool) -> Result<Value> {
	while let Some(update) = status.next().await? {
		if accept(&update.value) {
			return Ok(update.value);
		}
	}
	anyhow::bail!("status ended")
}

async fn probe() -> Result<()> {
	let incoming = moq_tokio::origin::spawn();
	let pilots = moq_tokio::origin::spawn();
	let url = moq_tokio::connect::Addr::new(std::env::args().nth(1).context("relay URL")?.parse()?);
	let client = moq_tokio::connect::Peer::default().init(Default::default())?;
	let _connection = client
		.with_publisher(&pilots)
		.with_subscriber(incoming.clone())
		.connect(url)
		.await?;
	let mut follow = incoming.consume().follow("stage/bay", None)?;
	let scene = loop {
		if let Some(scene) = follow.available().await? {
			break scene;
		}
	};
	let mut manifests = snapshot::Consumer::<Value>::new(scene.track("manifest")?, Default::default());
	let manifest = manifests.next().await?.context("missing manifest")?.value;
	ensure!(manifest["version"] == 1 && manifest["revision"] == 1 && manifest["targetHz"] == 30);
	ensure!(manifest["entities"].as_array().is_some_and(|v| v.len() == 5));
	assets(&scene, &manifest).await?;
	let mut status = snapshot::Consumer::<Value>::new(scene.track("status")?, Default::default());
	states(&scene, &manifest).await?;
	status_until(&mut status, |s| {
		s["demand"] == true && s["parked"] == false && s["tickHz"].as_f64().is_some_and(|hz| hz > 0.)
	})
	.await?;
	let route = pilots.route("viewer/stage/bay/rover/probe", moq_net::origin::RouteOptions::hidden())?;
	let info = track::Info::default()
		.with_timescale(Timescale::MICRO)
		.with_max_age(Duration::from_millis(250));
	let mut control = route
		.broadcast()
		.create_track("control", info)
		.context("control track")?;
	let fixture: Vec<Value> = serde_json::from_str(include_str!("../../../fixtures/control.json"))?;
	for (i, command) in fixture.iter().skip(1).enumerate() {
		let timestamp = Timestamp::from_micros(command["timestamps"][0]["ts"].as_u64().unwrap())?;
		control.write_frame(moq_net::frame::Frame::new(timestamp, serde_json::to_vec(command)?))?;
		if i == 0 {
			route.announce()?;
		}
		let ack = status_until(&mut status, |s| s["agents"]["rover"]["sequence"] == command["sequence"]).await?;
		let rover = &ack["agents"]["rover"];
		ensure!(rover["pilotId"] == "probe" && rover["timestamps"] == command["timestamps"]);
		ensure!((rover["estopped"] == true) == (command["type"] == "estop"));
		println!("Verified rover {}", command["type"]);
	}
	route.withdraw();
	status_until(&mut status, |s| s["agents"]["rover"] == json!({"mode":"autonomous"})).await?;
	println!("Verified handback");
	Ok(())
}

#[tokio::main]
async fn main() -> Result<()> {
	tokio::select! {
		result = probe() => result,
		_ = kio::clock::sleep(Duration::from_secs(30)) => anyhow::bail!("Stage relay smoke did not finish in 30 s"),
	}
}
