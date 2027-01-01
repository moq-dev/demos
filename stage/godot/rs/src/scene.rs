//! Validate the engine's manifest before announcing any tracks. The publisher
//! supplies revision and asset metadata itself from the committed catalog.
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use anyhow::{Context, Result, ensure};
use moq_stage_godot::teleop::{self, Bounds};
use moq_stage_godot::wire::{MAX_CAMERAS, MAX_ENTITIES};
use serde::Deserialize;
use serde_json::Value;

use super::Catalog;

pub(super) struct Scene {
	pub revision: u32,
	pub dynamic: HashSet<u32>,
	pub cameras: usize,
	pub controls: Arc<teleop::Controls>,
}

fn fields(value: &Value, allowed: &[&str]) -> Result<()> {
	for key in value.as_object().context("expected object")?.keys() {
		ensure!(allowed.contains(&key.as_str()), "unexpected field {key}");
	}
	Ok(())
}

fn name(v: &Value) -> Result<&str> {
	v.as_str().filter(|s| !s.is_empty()).context("missing name")
}

fn id(v: &Value) -> Result<u32> {
	Ok(u32::try_from(v.as_u64().context("invalid entity id")?)?)
}

fn number(v: &Value) -> Result<f64> {
	v.as_f64().context("expected number")
}

fn transform(v: &Value) -> Result<()> {
	fields(v, &["pos", "quat", "uniformScale"])?;
	<[f64; 3]>::deserialize(&v["pos"])?;
	let q = <[f64; 4]>::deserialize(&v["quat"])?;
	let length = q.iter().map(|x| x * x).sum::<f64>().sqrt();
	ensure!((length - 1.).abs() <= 4. * f64::from(f32::EPSILON), "non-unit rotation");
	ensure!(number(&v["uniformScale"])? > 0., "invalid scale");
	Ok(())
}

fn color(v: &Value) -> Result<()> {
	ensure!(
		<[f64; 3]>::deserialize(v)?.iter().all(|c| (0.0..=1.0).contains(c)),
		"invalid color"
	);
	Ok(())
}

fn environment(v: &Value, catalog: &Catalog) -> Result<()> {
	fields(
		v,
		&[
			"splatAssetId",
			"transform",
			"skyColor",
			"ambientIntensity",
			"directionalLight",
		],
	)?;
	if let Some(asset) = v.get("splatAssetId") {
		ensure!(
			catalog.assets.get(name(asset)?).is_some_and(|a| a["kind"] == "spz"),
			"unregistered SPZ"
		);
	}
	if let Some(pose) = v.get("transform") {
		transform(pose)?;
	}
	if let Some(sky) = v.get("skyColor") {
		color(sky)?;
	}
	if let Some(intensity) = v.get("ambientIntensity") {
		ensure!(number(intensity)? >= 0., "negative ambient intensity");
	}
	if let Some(light) = v.get("directionalLight") {
		fields(light, &["direction", "color", "intensity"])?;
		color(&light["color"])?;
		ensure!(
			<[f64; 3]>::deserialize(&light["direction"])? != [0.; 3],
			"zero light direction"
		);
		ensure!(number(&light["intensity"])? >= 0., "negative light intensity");
	}
	Ok(())
}

impl Scene {
	pub(super) fn parse(manifest: &Value, catalog: &Catalog) -> Result<Self> {
		fields(
			manifest,
			&[
				"version",
				"revision",
				"assets",
				"targetHz",
				"bounds",
				"environment",
				"cameraPolicy",
				"entities",
				"cameras",
				"videoTextures",
			],
		)?;
		ensure!(
			manifest["version"] == 1 && number(&manifest["targetHz"])? > 0.,
			"expected a Stage v1 scene"
		);
		Bounds::parse(&manifest["bounds"])?;
		let mut digests = HashMap::new();
		for asset in catalog.assets.values() {
			let lods = &asset["lods"];
			ensure!(lods["fine"].is_object(), "missing fine LOD");
			for lod in lods.as_object().unwrap().values() {
				let metadata = (&asset["kind"], &lod["bytes"]);
				if let Some(previous) = digests.insert(name(&lod["sha256"])?, metadata) {
					ensure!(previous == metadata, "conflicting asset metadata");
				}
			}
		}
		environment(&manifest["environment"], catalog)?;
		let entities = manifest["entities"].as_array().context("missing entities")?;
		let cameras = manifest["cameras"].as_array().context("missing cameras")?;
		ensure!(
			entities.len() <= MAX_ENTITIES && (1..=MAX_CAMERAS).contains(&cameras.len()),
			"invalid scene counts"
		);
		let mut parents = HashMap::new();
		let mut dynamic = HashSet::new();
		for entity in entities {
			fields(
				entity,
				&[
					"id",
					"name",
					"parentId",
					"assetId",
					"kind",
					"proxyBox",
					"initialTransform",
					"controllable",
				],
			)?;
			let key = id(&entity["id"])?;
			let parent = entity.get("parentId").map(id).transpose()?;
			ensure!(parents.insert(key, parent).is_none(), "duplicate entity ID");
			ensure!(entity["name"].is_string(), "missing entity name");
			match name(&entity["kind"])? {
				"dynamic" | "robot" => {
					dynamic.insert(key);
				}
				"screen" | "static" => {}
				_ => anyhow::bail!("invalid entity kind"),
			}
			transform(&entity["initialTransform"])?;
			if let Some(bounds) = entity.get("proxyBox") {
				Bounds::parse(bounds)?;
			}
			if let Some(asset) = entity.get("assetId") {
				ensure!(
					catalog.assets.get(name(asset)?).is_some_and(|a| a["kind"] == "glb"),
					"unregistered GLB"
				);
			}
		}
		// Walk each edge once, without recursing through an untrusted hierarchy.
		let mut visited = HashSet::new();
		for &key in parents.keys() {
			let mut chain = HashSet::new();
			let mut next = Some(key);
			while let Some(node) = next {
				if visited.contains(&node) {
					break;
				}
				ensure!(chain.insert(node), "entity parent cycle");
				next = *parents.get(&node).context("unknown parent")?;
			}
			visited.extend(chain);
		}
		let mut views = HashSet::new();
		for camera in cameras {
			fields(
				camera,
				&["id", "label", "entityId", "localOffset", "fovDeg", "near", "far"],
			)?;
			ensure!(views.insert(name(&camera["id"])?), "duplicate camera ID");
			ensure!(camera["label"].is_string(), "missing camera label");
			let fov = number(&camera["fovDeg"])?;
			let near = number(&camera["near"])?;
			ensure!(
				fov > 0. && fov < 180. && near > 0. && near < number(&camera["far"])?,
				"invalid projection"
			);
			if let Some(entity) = camera.get("entityId") {
				ensure!(parents.contains_key(&id(entity)?), "unknown camera entity");
			}
			if let Some(offset) = camera.get("localOffset") {
				transform(offset)?;
			}
		}
		let policy = &manifest["cameraPolicy"];
		fields(policy, &["defaultCamera", "allowFreeCam", "freeCamBounds"])?;
		ensure!(views.contains(name(&policy["defaultCamera"])?), "unknown camera");
		ensure!(policy["allowFreeCam"].is_boolean(), "missing free camera policy");
		if let Some(bounds) = policy.get("freeCamBounds") {
			Bounds::parse(bounds)?;
		}
		let mut videos = HashSet::new();
		for video in manifest["videoTextures"].as_array().context("missing video textures")? {
			fields(
				video,
				&[
					"id",
					"targetEntityId",
					"meshName",
					"broadcast",
					"rendition",
					"aspect",
					"frustumCameraId",
				],
			)?;
			ensure!(videos.insert(name(&video["id"])?), "duplicate video");
			ensure!(
				parents.contains_key(&id(&video["targetEntityId"])?),
				"unknown video entity"
			);
			let path = name(&video["broadcast"])?;
			moq_net::Path::new(path)?;
			ensure!(path.ends_with(".hang"), "expected .hang broadcast");
			for key in ["meshName", "rendition"] {
				if let Some(value) = video.get(key) {
					name(value)?;
				}
			}
			if let Some(aspect) = video.get("aspect") {
				ensure!(number(aspect)? > 0., "invalid aspect");
			}
			if let Some(view) = video.get("frustumCameraId") {
				ensure!(views.contains(name(view)?), "unknown frustum camera");
			}
		}
		Ok(Self {
			revision: 1,
			dynamic,
			cameras: cameras.len(),
			controls: Arc::new(teleop::controls(entities)?),
		})
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use serde_json::json;

	#[test]
	fn validate_before_publication() -> Result<()> {
		let mut scene: Value = serde_json::from_str(include_str!("../../../fixtures/manifest.json"))?;
		let catalog = Catalog {
			assets: scene["assets"].take().as_object().unwrap().clone(),
			..Default::default()
		};
		scene["targetHz"] = json!(0.5);
		scene["entities"][2]["controllable"]
			.as_object_mut()
			.unwrap()
			.remove("bounds");
		Scene::parse(&scene, &catalog)?;
		for (path, value) in [
			("/targetHz", json!(0)),
			("/bounds", json!([[0, 0, 0], [1, 1, 1]])),
			("/bounds/min/0", json!(10)),
			("/cameraPolicy/allowFreeCam", json!(0)),
			("/cameraPolicy/freeCamBounds/max", json!([])),
			("/entities/0/initialTransform/quat", json!([0, 0, 0, 2])),
			("/entities/1/parentId", json!(2)),
			("/entities/1/parentId", json!(999)),
			("/cameras/0/fovDeg", json!(180)),
			("/cameras/0/near", json!(100)),
			("/cameras/1/entityId", json!(777)),
			("/cameras/1/localOffset/uniformScale", json!(0)),
			("/videoTextures/0/broadcast", json!("//x.hang")),
			("/videoTextures/0/aspect", json!(0)),
			("/videoTextures/1/frustumCameraId", json!("absent")),
			("/videoTextures/1/id", json!("monitor")),
			("/environment/skyColor/1", json!(2)),
			("/environment/ambientIntensity", json!(-1)),
			("/environment/directionalLight/direction", json!([0, 0, 0])),
		] {
			let mut bad = scene.clone();
			*bad.pointer_mut(path).context(path)? = value;
			assert!(Scene::parse(&bad, &catalog).is_err(), "{path}");
		}
		Ok(())
	}
}
