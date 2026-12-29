import * as THREE from "three";
import type { AssetLevel, LoadedAsset } from "./assets.ts";
import { CameraController } from "./camera.ts";
import type { Manifest } from "./wire.ts";

export interface StageRendererOptions {
	canvas?: HTMLCanvasElement;
	container?: HTMLElement;
}

export interface RenderStats {
	frames: number;
	assets: number;
	status: string;
}

/** Three.js WebGL2 renderer for Stage geometry. Spark is loaded opportunistically for SPZ. */
export class StageRenderer {
	readonly scene = new THREE.Scene();
	readonly camera = new THREE.PerspectiveCamera(60, 1, 0.125, 100);
	readonly controller: CameraController;
	readonly stats: RenderStats = { frames: 0, assets: 0, status: "initializing" };
	readonly canvas?: HTMLCanvasElement;
	#renderer?: THREE.WebGLRenderer;
	#root = new THREE.Group();
	#entities = new Map<number, THREE.Object3D>();
	#assets = new Map<string, THREE.Object3D>();
	#raf?: number;
	#closed = false;

	constructor(manifest: Manifest, options: StageRendererOptions = {}) {
		this.controller = new CameraController(manifest);
		this.canvas = options.canvas;
		this.scene.background = new THREE.Color(...(manifest.environment.skyColor ?? [0.03, 0.06, 0.1]));
		this.scene.add(this.#root);
		const ambient = new THREE.AmbientLight(0xffffff, manifest.environment.ambientIntensity ?? 0.5);
		this.scene.add(ambient);
		if (manifest.environment.directionalLight) {
			const light = manifest.environment.directionalLight;
			const directional = new THREE.DirectionalLight(new THREE.Color(...light.color), light.intensity);
			directional.position.set(...light.direction).multiplyScalar(-10);
			this.scene.add(directional);
		}
		if (options.canvas) this.#initialize(options.canvas);
	}

	#initialize(canvas: HTMLCanvasElement): void {
		try {
			this.#renderer = new THREE.WebGLRenderer({
				canvas,
				antialias: true,
				alpha: false,
				powerPreference: "high-performance",
			});
			this.#renderer.outputColorSpace = THREE.SRGBColorSpace;
			this.stats.status = "ready";
			this.#renderLoop();
		} catch {
			this.stats.status = "WebGL2 unavailable, showing proxies";
		}
	}

	setManifest(manifest: Manifest): void {
		this.controller.setManifest(manifest);
		this.scene.background = new THREE.Color(...(manifest.environment.skyColor ?? [0.03, 0.06, 0.1]));
	}

	applyState(frame: Parameters<CameraController["apply"]>[0], at = performance.now()): boolean {
		return this.controller.apply(frame, at);
	}

	/** Add or replace a loaded GLB/SPZ object. Parsers are intentionally isolated from wire logic. */
	async setAsset(assetId: string, loaded: LoadedAsset, kind: "glb" | "spz"): Promise<void> {
		let object: THREE.Object3D;
		if (kind === "glb") object = await this.#loadGlb(loaded.bytes);
		else object = await this.#loadSpz(loaded.bytes);
		const old = this.#assets.get(assetId);
		if (old) old.removeFromParent();
		this.#assets.set(assetId, object);
		this.#root.add(object);
		this.stats.assets = this.#assets.size;
	}

	/** Show a wireframe proxy until an entity's actual asset is ready. */
	setProxy(entityId: number, box: { min: [number, number, number]; max: [number, number, number] }): void {
		const size = [box.max[0] - box.min[0], box.max[1] - box.min[1], box.max[2] - box.min[2]];
		const geometry = new THREE.BoxGeometry(...size);
		const material = new THREE.MeshBasicMaterial({
			color: 0x47d7ff,
			wireframe: true,
			transparent: true,
			opacity: 0.75,
		});
		this.#setEntity(entityId, new THREE.Mesh(geometry, material));
	}

	bindEntity(entityId: number, assetId: string, transform?: THREE.Object3D): void {
		const source = this.#assets.get(assetId);
		if (source) this.#setEntity(entityId, transform ? transform : source.clone(true));
	}

	update(now = performance.now()): void {
		const view = this.controller.update(now);
		if (view) {
			this.camera.position.set(...view.pos);
			this.camera.quaternion.set(...view.quat);
			this.camera.fov = view.fovDeg;
			this.camera.near = view.near;
			this.camera.far = view.far;
			this.camera.updateProjectionMatrix();
		}
		for (const [id, object] of this.#entities) {
			const world = this.controller.worldTransform(id);
			object.position.set(...world.pos);
			object.quaternion.set(...world.quat);
			object.scale.setScalar(world.uniformScale);
		}
	}

	resize(width: number, height: number): void {
		if (!height) return;
		this.camera.aspect = width / height;
		this.camera.updateProjectionMatrix();
		this.#renderer?.setSize(width, height, false);
	}

	#renderLoop = (): void => {
		if (this.#closed) return;
		this.update();
		this.#renderer?.render(this.scene, this.camera);
		this.stats.frames++;
		this.#raf = requestAnimationFrame(this.#renderLoop);
	};

	#setEntity(entityId: number, object: THREE.Object3D): void {
		this.#entities.get(entityId)?.removeFromParent();
		this.#entities.set(entityId, object);
		this.#root.add(object);
	}

	async #loadGlb(bytes: Uint8Array): Promise<THREE.Object3D> {
		const { GLTFLoader } = await import("three/examples/jsm/loaders/GLTFLoader.js");
		const loader = new GLTFLoader();
		const copy = new Uint8Array(bytes);
		const result = await loader.parseAsync(copy.buffer, "");
		return result.scene;
	}

	async #loadSpz(bytes: Uint8Array): Promise<THREE.Object3D> {
		try {
			const spark = await import("@sparkjsdev/spark");
			const renderer = this.#renderer ? new spark.SparkRenderer({ renderer: this.#renderer }) : undefined;
			const mesh = new spark.SplatMesh({ fileBytes: bytes });
			if (renderer) (renderer as unknown as { scene?: THREE.Scene }).scene?.add(mesh);
			return mesh;
		} catch {
			this.stats.status = "Spark unavailable, showing GLB and proxies";
			return new THREE.Group();
		}
	}

	close(): void {
		this.#closed = true;
		if (this.#raf !== undefined) cancelAnimationFrame(this.#raf);
		this.#renderer?.dispose();
		this.controller.entities.clear();
	}
}

export type Renderer = StageRenderer;
export type { AssetLevel };
