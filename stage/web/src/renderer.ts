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
	releaseGpu(object);
}

function releaseGpu(object: THREE.Object3D) {
	object.traverse((child) => {
		if (!(child instanceof THREE.Mesh || child instanceof THREE.Line || child instanceof THREE.Points)) return;
		child.geometry.dispose();
		for (const material of Array.isArray(child.material) ? child.material : [child.material]) {
			for (const value of Object.values(material)) if (value instanceof THREE.Texture) value.dispose();
			material.dispose();
		}
	});
}

/** A worker may never start under CSP. Cancel the deadline on settlement and
 * release results from non-cancellable decoders that finish after the deadline. */
export function decoded<T>(
	work: Promise<T>,
	closed: AbortSignal,
	limit = Duration.secs(30),
	discard?: (value: T) => void,
): Promise<T> {
	const done = new AbortController();
	const signal = timeoutSignal(limit, { signal: AbortSignal.any([closed, done.signal]), ref: false });
	return new Promise<T>((resolve, reject) => {
		const abort = () => reject(signal.reason);
		if (signal.aborted) abort();
		else signal.addEventListener("abort", abort, { once: true });
		work.then((value) => {
			if (signal.aborted) discard?.(value);
			else resolve(value);
		}, reject);
	}).finally(() => done.abort());
}

/**
 * One WebGL renderer per canvas. Replace the scene contents on each revision.
 *
 * Draws only when something changes. Call `invalidate` after editing `scene` or `camera` directly.
 */
export class StageRenderer {
	readonly scene = new THREE.Scene();
	#controller: CameraController;
	#revision = new AbortController();
	#lost = false;
	#meshOnly = false;
	readonly camera = new THREE.PerspectiveCamera();
	readonly levels = new Map<string, AssetLevel>();
	readonly #entities = new Map<number, THREE.Group>();
	readonly #models = new Map<string, THREE.Object3D>();
	readonly #geometry = new Map<number, THREE.Object3D>();
	readonly #events = new AbortController();
	readonly #keys = new Set<string>();
	#renderer?: THREE.WebGLRenderer;
	#spark?: SparkRenderer;
	#splatAsset?: LoadedAsset;
	#splats?: SplatMesh;
	#sorting = false;
	#sortedMesh?: SplatMesh;
	readonly #sortedView = new THREE.Matrix4();
	#controls?: OrbitControls;
	#flightSpeed = 0;
	#pivotClipped = false;
	#orbitEnabled = true;
	/** When the last draw ran, while drawing continuously. */
	#last?: number;
	#raf?: number;
	#failed = false;
	#videos?: VideoTextures;
	readonly #invalidate = () => this.invalidate();
	/** @internal Called before each draw, once every pose is current. */
	onDraw?: () => void;
	#warning = "";
	set warning(message: string) {
		this.#warning = message;
	}
	get warning() {
		return this.#lost ? "WebGL context lost · waiting for recovery" : this.#warning;
	}
	/** Draws so far. */
	frames = 0;

	/** Drawn onto this scene each frame. Its owner closes it. */
	get videos() {
		return this.#videos;
	}
	set videos(videos: VideoTextures | undefined) {
		if (this.#videos && this.#videos !== videos && this.#videos.onChange === this.#invalidate) {
			this.#videos.onChange = undefined;
			this.#videos.unbind();
		}
		if (this.#events.signal.aborted) {
			this.#videos = undefined;
			return;
		}
		this.#videos = videos;
		if (videos) videos.onChange = this.#invalidate;
		this.invalidate();
	}

	constructor(
		controller: CameraController,
		readonly canvas?: HTMLCanvasElement,
	) {
		this.#controller = controller;
		this.#build(controller);
		controller.onChange = this.#invalidate;
		if (!canvas) return;
		try {
			this.#renderer = new THREE.WebGLRenderer({ canvas, antialias: true });
		} catch {
			this.#warning = "WebGL2 unavailable";
			return;
		}
		const { signal } = this.#events;
		// Three's listeners run first and rebuild its internal GL state on restore.
		canvas.addEventListener(
			"webglcontextlost",
			(event) => {
				event.preventDefault();
				this.#lost = true;
				this.#pause();
				this.#controls?.dispose();
				this.#controls = undefined;
				this.#keys.clear();
				this.videos?.stop();
				this.videos?.unbind();
				// Detach Three's old disposal listeners while their GL handles
				// still belong to this context. Geometry keeps its CPU arrays.
				this.#clearSplats();
				const id = this.controller.manifest.environment.splatAssetId;
				if (id) this.levels.delete(id);
				releaseGpu(this.scene);
			},
			{ signal },
		);
		canvas.addEventListener(
			"webglcontextrestored",
			() => {
				if (!this.#lost) return;
				this.#lost = false;
				this.#failed = false;
				// Spark's sorted textures and render targets cannot be reused.
				const id = this.controller.manifest.environment.splatAssetId;
				if (id && this.#splatAsset) {
					const { signal } = this.#revision;
					this.setAsset(id, this.#splatAsset).catch(() => {
						if (!signal.aborted) this.#fallback();
					});
				}
				this.resize(canvas.clientWidth, canvas.clientHeight);
			},
			{ signal },
		);
		canvas.addEventListener(
			"keydown",
			(e) => {
				if (
					this.#lost ||
					!this.controller.freeCam ||
					this.controller.wasdCaptured ||
					e.ctrlKey ||
					e.metaKey ||
					e.altKey ||
					!["KeyW", "KeyA", "KeyS", "KeyD"].includes(e.code)
				)
					return;
				this.#keys.add(e.code);
				this.invalidate();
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
		this.invalidate();
	}

	/** Draw on the next animation frame. Any number of calls before then share one draw. */
	invalidate() {
		if (!this.#renderer || this.#raf !== undefined || this.#lost || this.#failed || this.#events.signal.aborted) return;
		this.#raf = requestAnimationFrame(this.#render);
	}

	get controller() {
		return this.#controller;
	}

	/** Abort old decodes and replace the manifest without replacing the canvas context. */
	setScene(controller: CameraController) {
		if (this.#events.signal.aborted) return;
		this.#clearScene();
		this.#revision = new AbortController();
		if (this.#controller.onChange === this.#invalidate) this.#controller.onChange = undefined;
		this.#controller = controller;
		controller.onChange = this.#invalidate;
		this.#entities.clear();
		this.#geometry.clear();
		this.#models.clear();
		this.levels.clear();
		this.#meshOnly = false;
		this.#build(controller);
		if (this.#renderer) {
			this.#warning = "";
			this.#failed = false;
			this.invalidate();
		}
	}

	#build(controller: CameraController) {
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
		const { signal } = this.#revision;
		const asset = Object.hasOwn(manifest.assets, id) ? manifest.assets[id] : undefined;
		if (signal.aborted || !asset) return;
		if (asset.kind === "spz") {
			if (manifest.environment.splatAssetId !== id || !this.#renderer || this.#meshOnly) return;
			this.#splatAsset = loaded;
			if (this.#lost) return;
			const { SparkRenderer, SplatMesh, SplatFileType } = await import("@sparkjsdev/spark");
			if (signal.aborted || this.#meshOnly || this.#lost || this.#splatAsset !== loaded) return;
			if (!this.#spark) {
				this.#spark = new SparkRenderer({
					renderer: this.#renderer,
					autoUpdate: false,
					depthTest: true,
					depthWrite: false,
				});
				this.scene.add(this.#spark);
			}
			const spark = this.#spark;
			// Spark transfers its buffer to a worker. Preserve the immutable asset cache.
			const mesh = new SplatMesh({ fileBytes: new Uint8Array(loaded.bytes), fileType: SplatFileType.SPZ });
			try {
				await decoded(mesh.initialized, signal);
			} catch (error) {
				// A late worker leaves nothing else to free. Spark uploads splats only once they are drawn.
				mesh.dispose();
				throw error;
			}
			if (signal.aborted || this.#spark !== spark || this.#splatAsset !== loaded) {
				mesh.dispose();
				return;
			}
			if (manifest.environment.transform) transform(mesh, manifest.environment.transform);
			this.#splats?.removeFromParent();
			this.#splats?.dispose();
			this.#splats = mesh;
			this.scene.add(mesh);
		} else {
			const [{ GLTFLoader }, { MeshoptDecoder }] = await Promise.all([
				import("three/addons/loaders/GLTFLoader.js"),
				import("three/addons/libs/meshopt_decoder.module.js"),
			]);
			// Only GLTFLoader's own embedded-image object URLs may be resolved.
			const manager = new THREE.LoadingManager().setURLModifier((url) => {
				if (!url.startsWith("blob:")) throw new Error("External GLB resource");
				return url;
			});
			if (signal.aborted) return;
			const loader = new GLTFLoader(manager).setMeshoptDecoder(MeshoptDecoder);
			const { scene, parser } = await decoded(
				loader.parseAsync(new Uint8Array(loaded.bytes).buffer, ""),
				signal,
				undefined,
				({ scene }) => dispose(scene),
			);
			if (signal.aborted) {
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
				if (previous) {
					this.videos?.detach(entity.id);
					// GLB clones borrow their geometry and materials from the source.
					if (this.#models.has(id)) previous.removeFromParent();
					else dispose(previous);
				}
				group.add(next);
				this.#geometry.set(entity.id, next);
			}
			const old = this.#models.get(id);
			if (old) dispose(old);
			this.#models.set(id, scene);
		}
		this.levels.set(id, loaded.level);
		this.invalidate();
	}

	resize(width: number, height: number) {
		if (!width || !height) return;
		this.camera.aspect = width / height;
		this.camera.updateProjectionMatrix();
		this.#renderer?.setSize(width, height, false);
		// Resizing a canvas clears it.
		this.invalidate();
	}

	/** Clip along the viewing ray. Clamping target coordinates independently
	 * would change the viewing direction on the next pointer movement. */
	#aim(orbit: OrbitControls, requested: number) {
		let radius = requested;
		const eye = this.camera.position;
		const forward = this.camera.getWorldDirection(new THREE.Vector3());
		const bounds = this.controller.manifest.cameraPolicy.freeCamBounds;
		if (bounds) {
			for (let i = 0; i < 3; i++) {
				const d = forward.getComponent(i);
				if (!d) continue;
				const face = d > 0 ? bounds.max[i] : bounds.min[i];
				radius = Math.min(radius, (face - eye.getComponent(i)) / d);
			}
		}
		this.#pivotClipped = radius < requested;
		// At a wall leave a millimetre between the eye and pivot so the
		// controls can still orbit. Shift both together to keep the heading.
		orbit.target.copy(eye).addScaledVector(forward, Math.max(0.001, radius));
		if (bounds && radius < 0.001) {
			const shift = orbit.target
				.clone()
				.clamp(new THREE.Vector3(...bounds.min), new THREE.Vector3(...bounds.max))
				.sub(orbit.target);
			this.controller.moveFreeCam(shift.toArray());
			eye.set(...this.controller.view.pos);
			orbit.target.add(shift);
		}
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
		if (this.canvas && this.controller.freeCam && !this.#lost) {
			if (!this.#controls) {
				const bounds = this.controller.manifest.bounds;
				const center = new THREE.Vector3(...bounds.min).lerp(new THREE.Vector3(...bounds.max), 0.5);
				const orbit = new OrbitControls(camera);
				orbit.enabled = this.#orbitEnabled;
				camera.position.set(...view.pos);
				camera.quaternion.set(...view.quat);
				// Keep the original scale for flight even as the orbit radius is clipped.
				this.#flightSpeed = Math.max(camera.near, camera.position.distanceTo(center));
				this.#aim(orbit, this.#flightSpeed);
				orbit.addEventListener("change", () => {
					const radius = camera.position.distanceTo(orbit.target);
					const current = this.controller.view;

					const delta = camera.position.clone().sub(new THREE.Vector3(...current.pos));
					this.controller.moveFreeCam(delta.toArray(), camera.quaternion.toArray());
					camera.position.set(...this.controller.view.pos);
					// Regain normal pan and wheel sensitivity when turning away from a wall.
					this.#aim(orbit, this.#pivotClipped ? this.#flightSpeed : radius);
				});
				orbit.update();
				orbit.connect(this.canvas);
				this.#controls = orbit;
			}
			if (this.controller.wasdCaptured) this.#keys.clear();
			if (this.#keys.size) {
				const down = (key: string) => Number(this.#keys.has(`Key${key}`));
				const movement = new THREE.Vector3(down("D") - down("A"), 0, down("S") - down("W"))
					.normalize()
					.applyQuaternion(camera.quaternion);
				// A key pressed after an idle spell starts from now, not from the last draw.
				const elapsed = THREE.MathUtils.clamp(now - (this.#last ?? now), 0, 100);
				movement.multiplyScalar((this.#flightSpeed * elapsed) / 1000);
				this.controller.moveFreeCam(movement.toArray());
				camera.position.set(...this.controller.view.pos);
				this.#aim(this.#controls, this.#flightSpeed);
				this.invalidate();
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
		if (!this.#lost) this.videos?.update(this, now);
	}
	#render = () => {
		this.#raf = undefined;
		if (this.#events.signal.aborted || this.#lost) return;
		this.update();
		if (this.controller.moving) this.invalidate();
		this.onDraw?.();
		try {
			this.#renderer?.render(this.scene, this.camera);
			this.frames++;
			// Drawing updates the camera world matrix and Spark's viewport. Spark sorts by distance
			// from the camera, so a new projection or canvas size keeps the same order.
			if (this.#spark && this.#splats && !this.#sorting) {
				if (this.#sortedMesh !== this.#splats || !this.#sortedView.equals(this.camera.matrixWorld))
					void this.#sort(this.#spark, this.#splats);
			}
		} catch (error) {
			console.warn("Stage rendering failed", error);
			if (this.#spark) this.#fallback();
			else {
				this.#warning = "WebGL2 rendering failed";
				this.#failed = true;
				this.#pause();
				this.videos?.stop();
			}
		}
		if (this.#raf === undefined) this.#last = undefined;
	};

	// Spark's automatic update rethrows failed GPU reads before the browser
	// dispatches webglcontextlost. Own the promise and serialize depth sorts
	// so movement during a read is picked up by the next draw.
	async #sort(spark: SparkRenderer, mesh: SplatMesh) {
		this.#sorting = true;
		this.#sortedMesh = mesh;
		this.#sortedView.copy(this.camera.matrixWorld);
		try {
			await spark.update({ scene: this.scene, camera: this.camera });
		} catch (error) {
			if (spark !== this.#spark || spark.renderer.getContext().isContextLost()) return;
			console.warn("Stage splat update failed", error);
			this.#fallback();
		} finally {
			if (spark === this.#spark) {
				this.#sorting = false;
				// Show the new order, and sort again if the view moved meanwhile.
				if (!spark.renderer.getContext().isContextLost()) this.invalidate();
			}
		}
	}

	#pause() {
		if (this.#raf !== undefined) cancelAnimationFrame(this.#raf);
		this.#raf = undefined;
	}

	#fallback() {
		this.#meshOnly = true;
		const id = this.controller.manifest.environment.splatAssetId;
		if (id) this.levels.delete(id);
		this.#splatAsset = undefined;
		this.#clearSplats();
		this.#warning = "Splats unavailable · mesh view";
		this.invalidate();
	}

	#clearSplats() {
		this.#sorting = false;
		this.#sortedMesh = undefined;
		this.#splats?.removeFromParent();
		this.#splats?.dispose();
		this.#splats = undefined;
		this.#spark?.removeFromParent();
		this.#spark?.dispose();
		this.#spark = undefined;
	}

	#clearScene() {
		this.#revision.abort();
		this.#splatAsset = undefined;
		this.#controls?.dispose();
		this.#controls = undefined;
		this.#keys.clear();
		this.videos?.unbind();
		this.#clearSplats();
		for (const { id, assetId } of this.controller.manifest.entities) {
			const object = this.#geometry.get(id);
			if (object && !(assetId && this.#models.has(assetId))) dispose(object);
		}
		for (const source of this.#models.values()) dispose(source);
		this.scene.clear();
	}

	close(releaseContext = true) {
		if (this.#events.signal.aborted) return;
		this.#events.abort();
		this.#pause();
		this.#clearScene();
		if (this.#videos?.onChange === this.#invalidate) this.#videos.onChange = undefined;
		this.#videos = undefined;
		if (this.#controller.onChange === this.#invalidate) this.#controller.onChange = undefined;
		this.#renderer?.dispose();
		if (releaseContext) this.#renderer?.forceContextLoss();
	}
}
