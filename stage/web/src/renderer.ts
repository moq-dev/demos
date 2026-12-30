import { Duration, timeoutSignal } from "@moq/clock";
import type { SparkRenderer, SplatMesh } from "@sparkjsdev/spark";
import * as THREE from "three";
import { OrbitControls } from "three/addons/controls/OrbitControls.js";
import { clone as cloneSkeleton } from "three/addons/utils/SkeletonUtils.js";
import type { AssetLevel, LoadedAsset } from "./assets.ts";
import type { CameraController, Pose } from "./camera.ts";
import { nowMs } from "./time.ts";
import type { VideoTextures } from "./video.ts";

function transform(object: THREE.Object3D, pose: Pose) {
	object.position.set(...pose.pos);
	object.quaternion.set(...pose.quat);
	object.scale.setScalar(pose.uniformScale);
}

function dispose(object: THREE.Object3D) {
	object.removeFromParent();
	object.traverse((child) => {
		if (!(child instanceof THREE.Mesh || child instanceof THREE.Line || child instanceof THREE.Points)) return;
		child.geometry.dispose();
		for (const material of Array.isArray(child.material) ? child.material : [child.material]) {
			for (const value of Object.values(material)) if (value instanceof THREE.Texture) value.dispose();
			material.dispose();
		}
	});
}

/** Bound a worker-backed decode. Its worker may never start, such as under a CSP without `blob:`,
 * and neither Spark nor DRACOLoader reports that. */
export function decoded<T>(work: Promise<T>, closed: AbortSignal, limit = Duration.secs(30)): Promise<T> {
	const signal = timeoutSignal(limit, { signal: closed, ref: false });
	return new Promise((resolve, reject) => {
		if (signal.aborted) reject(signal.reason);
		signal.addEventListener("abort", () => reject(signal.reason), { once: true });
		work.then(resolve, reject);
	});
}

/** One scene per manifest. Entity groups stay stable as their children upgrade. */
export class StageRenderer {
	readonly scene = new THREE.Scene();
	readonly camera = new THREE.PerspectiveCamera();
	readonly levels = new Map<string, AssetLevel>();
	readonly #entities = new Map<number, THREE.Group>();
	readonly #models = new Map<string, THREE.Object3D>();
	readonly #geometry = new Map<number, THREE.Object3D>();
	readonly #events = new AbortController();
	readonly #keys = new Set<string>();
	#renderer?: THREE.WebGLRenderer;
	#spark?: SparkRenderer;
	#splats?: SplatMesh;
	#controls?: OrbitControls;
	#orbitEnabled = true;
	#last = nowMs();
	#raf?: number;
	/** Drawn onto this scene each frame. Its owner closes it. */
	videos?: VideoTextures;
	warning = "";
	frames = 0;

	constructor(
		readonly controller: CameraController,
		readonly canvas?: HTMLCanvasElement,
	) {
		const { entities, environment } = controller.manifest;
		this.scene.background = new THREE.Color(...(environment.skyColor ?? [0.03, 0.06, 0.1]));
		this.scene.add(new THREE.AmbientLight(0xffffff, environment.ambientIntensity ?? 0.5));
		const sun = environment.directionalLight;
		if (sun) {
			const light = new THREE.DirectionalLight(new THREE.Color(...sun.color), sun.intensity);
			light.position.set(...sun.direction).negate();
			this.scene.add(light);
		}
		for (const entity of entities) {
			const group = new THREE.Group();
			group.name = entity.name;
			this.#entities.set(entity.id, group);
			this.scene.add(group);
			if (entity.proxyBox) {
				const { min, max } = entity.proxyBox;
				const size = new THREE.Vector3(...max).sub(new THREE.Vector3(...min));
				const proxy = new THREE.Mesh(
					new THREE.BoxGeometry(...size.toArray()),
					new THREE.MeshBasicMaterial({ color: 0x6de3ff, wireframe: true }),
				);
				proxy.position.set(...min).addScaledVector(size, 0.5);
				group.add(proxy);
				this.#geometry.set(entity.id, proxy);
			}
		}
		if (!canvas) return;
		try {
			this.#renderer = new THREE.WebGLRenderer({ canvas, antialias: true });
		} catch {
			this.warning = "WebGL2 unavailable";
			return;
		}
		const { signal } = this.#events;
		canvas.addEventListener(
			"keydown",
			(e) => {
				if (
					!controller.freeCam ||
					controller.wasdCaptured ||
					e.ctrlKey ||
					e.metaKey ||
					e.altKey ||
					!["KeyW", "KeyA", "KeyS", "KeyD"].includes(e.code)
				)
					return;
				this.#keys.add(e.code);
				e.preventDefault();
			},
			{ signal },
		);
		canvas.addEventListener(
			"keyup",
			(e) => {
				this.#keys.delete(e.code);
			},
			{ signal },
		);
		canvas.addEventListener("blur", () => this.#keys.clear(), { signal });
		this.resize(canvas.clientWidth, canvas.clientHeight);
		this.#render();
	}

	/** Turn off while a gizmo owns the pointer, even midway through an orbit. */
	set orbitEnabled(enabled: boolean) {
		this.#orbitEnabled = enabled;
		if (this.#controls) this.#controls.enabled = enabled;
	}

	/** Stable world anchors for mesh binding, camera feeds and gizmos. */
	entityObject(id: number) {
		return this.#entities.get(id);
	}
	/** The entity's proxy box or its newest loaded model. */
	entityGeometry(id: number) {
		return this.#geometry.get(id);
	}
	findEntityAt(x: number, y: number) {
		const ray = new THREE.Raycaster();
		ray.setFromCamera(new THREE.Vector2(x, y), this.camera);
		const visible = [...this.#entities.values()].filter((group) => group.visible);
		let hit: THREE.Object3D | undefined = ray.intersectObjects(visible, true)[0]?.object;
		while (hit && hit.parent !== this.scene) hit = hit.parent ?? undefined;
		for (const [id, group] of this.#entities) if (group === hit) return id;
		return undefined;
	}

	async setAsset(id: string, loaded: LoadedAsset) {
		const { manifest } = this.controller;
		if (this.#events.signal.aborted) return;
		if (manifest.assets[id].kind === "spz") {
			if (manifest.environment.splatAssetId !== id || !this.#renderer) return;
			const { SparkRenderer, SplatMesh, SplatFileType } = await import("@sparkjsdev/spark");
			if (this.#events.signal.aborted) return;
			if (!this.#spark) {
				this.#spark = new SparkRenderer({ renderer: this.#renderer, depthTest: true, depthWrite: false });
				this.scene.add(this.#spark);
			}
			// Spark transfers its buffer to a worker. Preserve the immutable asset cache.
			const mesh = new SplatMesh({ fileBytes: new Uint8Array(loaded.bytes), fileType: SplatFileType.SPZ });
			try {
				await decoded(mesh.initialized, this.#events.signal);
			} catch (error) {
				mesh.dispose();
				throw error;
			}
			if (this.#events.signal.aborted) {
				mesh.dispose();
				return;
			}
			if (manifest.environment.transform) transform(mesh, manifest.environment.transform);
			this.#splats?.removeFromParent();
			this.#splats?.dispose();
			this.#splats = mesh;
			this.scene.add(mesh);
		} else {
			const [{ GLTFLoader }, { MeshoptDecoder }, { DRACOLoader }] = await Promise.all([
				import("three/addons/loaders/GLTFLoader.js"),
				import("three/addons/libs/meshopt_decoder.module.js"),
				import("three/addons/loaders/DRACOLoader.js"),
			]);
			// Only GLTFLoader's own embedded-image object URLs may be resolved.
			const manager = new THREE.LoadingManager().setURLModifier((url) => {
				if (!url.startsWith("blob:")) throw new Error("External GLB resource");
				return url;
			});
			const draco = new DRACOLoader();
			const loader = new GLTFLoader(manager).setMeshoptDecoder(MeshoptDecoder).setDRACOLoader(draco);
			const { scene, parser } = await decoded(
				loader.parseAsync(new Uint8Array(loaded.bytes).buffer, ""),
				this.#events.signal,
			).finally(() => draco.dispose());
			if (this.#events.signal.aborted) {
				dispose(scene);
				return;
			}
			// A node's name replaces its mesh's, so keep both for video textures. Clones copy userData.
			scene.traverse((object) => {
				const mesh = parser.associations.get(object)?.meshes;
				if (mesh !== undefined) object.userData.meshName = parser.json.meshes[mesh].name;
			});
			for (const entity of manifest.entities) {
				if (entity.assetId !== id) continue;
				const group = this.#entities.get(entity.id);
				if (!group) continue;
				const next = cloneSkeleton(scene);
				const previous = this.#geometry.get(entity.id);
				if (previous) dispose(previous);
				group.add(next);
				this.#geometry.set(entity.id, next);
			}
			const old = this.#models.get(id);
			if (old) dispose(old);
			this.#models.set(id, scene);
		}
		this.levels.set(id, loaded.level);
	}

	resize(width: number, height: number) {
		if (!width || !height) return;
		this.camera.aspect = width / height;
		this.camera.updateProjectionMatrix();
		this.#renderer?.setSize(width, height, false);
	}

	update(now = nowMs()) {
		const view = this.controller.update(now);

		const camera = this.camera;
		camera.position.set(...view.pos);
		camera.quaternion.set(...view.quat);
		if (camera.fov !== view.fovDeg || camera.near !== view.near || camera.far !== view.far) {
			camera.fov = view.fovDeg;
			camera.near = view.near;
			camera.far = view.far;
			camera.updateProjectionMatrix();
		}
		if (this.canvas && this.controller.freeCam) {
			if (!this.#controls) {
				const forward = camera.getWorldDirection(new THREE.Vector3());
				const bounds = this.controller.manifest.bounds;
				const center = new THREE.Vector3(...bounds.min).lerp(new THREE.Vector3(...bounds.max), 0.5);
				const orbit = new OrbitControls(camera);
				orbit.enabled = this.#orbitEnabled;
				camera.position.set(...view.pos);
				orbit.target
					.copy(camera.position)
					.addScaledVector(forward, Math.max(camera.near, camera.position.distanceTo(center)));
				orbit.update();
				orbit.connect(this.canvas);
				orbit.addEventListener("change", () => {
					const current = this.controller.view;

					const delta = camera.position.clone().sub(new THREE.Vector3(...current.pos));
					this.controller.moveFreeCam(delta.toArray(), camera.quaternion.toArray());
					camera.position.set(...this.controller.view.pos);
				});
				this.#controls = orbit;
			}
			if (this.controller.wasdCaptured) this.#keys.clear();
			if (this.#keys.size) {
				const down = (key: string) => Number(this.#keys.has(`Key${key}`));
				const movement = new THREE.Vector3(down("D") - down("A"), 0, down("S") - down("W"))
					.normalize()
					.applyQuaternion(camera.quaternion);
				// Fly at one orbit radius per second.
				movement.multiplyScalar((camera.position.distanceTo(this.#controls.target) * (now - this.#last)) / 1000);
				this.controller.moveFreeCam(movement.toArray());
				this.#controls.target.add(new THREE.Vector3(...view.pos).sub(camera.position));
				camera.position.set(...view.pos);
			}
		} else if (this.#controls) {
			this.#controls.dispose();
			this.#controls = undefined;
			this.#keys.clear();
		}
		this.#last = now;
		for (const [id, group] of this.#entities) {
			transform(group, this.controller.worldTransform(id));
			group.visible = this.controller.visibility.get(id) ?? true;
		}
		this.videos?.update(this, now);
	}
	#render = () => {
		if (this.#events.signal.aborted) return;
		this.update();
		try {
			this.#renderer?.render(this.scene, this.camera);
			this.frames++;
		} catch (error) {
			console.warn("Stage rendering failed", error);
			if (!this.#spark) {
				this.warning = "WebGL2 rendering failed";
				this.videos?.stop();
				return;
			}
			const splats = this.#splats;
			this.#splats = undefined;
			splats?.removeFromParent();
			splats?.dispose();
			const spark = this.#spark;
			this.#spark = undefined;
			spark.removeFromParent();
			spark.dispose();
			this.warning = "Splats unavailable · mesh view";
		}
		this.#raf = requestAnimationFrame(this.#render);
	};
	close(releaseContext = true) {
		if (this.#events.signal.aborted) return;
		this.#events.abort();
		if (this.#raf !== undefined) cancelAnimationFrame(this.#raf);
		this.#controls?.dispose();
		this.videos?.unbind();
		this.#splats?.dispose();
		this.#spark?.dispose();
		for (const object of this.#geometry.values()) dispose(object);
		for (const source of this.#models.values()) dispose(source);
		this.scene.clear();
		this.#renderer?.dispose();
		if (releaseContext) this.#renderer?.forceContextLoss();
	}
}
