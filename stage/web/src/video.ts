import * as Moq from "@moq/net";
import * as Watch from "@moq/watch";
import type { BorrowedConnection } from "@moq-demos/ui/embed";
import * as THREE from "three";
import type { StageRenderer } from "./renderer.ts";
import { nowMs } from "./time.ts";
import type { Manifest } from "./wire.ts";

export const MAX_VIDEO_DECODERS = 4;
/** Metres from a camera to its billboard, within its clip range. A wrist view this near clears the bench while gripping. */
const BILLBOARD_DISTANCE = 0.09;
/** How long a stream outlives its mesh while a new manifest revision reloads geometry. */
const RELOAD_GRACE_MS = 10_000;

type Entry = Manifest["videoTextures"][number];

/** One decoded broadcast. The reader closes every frame. */
export interface Feed {
	frames(effect: Moq.Signals.Effect): ReadableStream<VideoFrame>;
	/** Cumulative encoded bytes received. */
	bytes(): number;
	error(): Error | undefined;
	/** Clockwise degrees, then a horizontal mirror. */
	presentation(): { rotation?: number; flip?: boolean };
	close(): void;
}

export function openFeed(
	origin: BorrowedConnection["origin"],
	{ broadcast: name, rendition }: Pick<Entry, "broadcast" | "rendition">,
): Feed {
	const broadcast = new Watch.Broadcast({ origin, name: Moq.Path.from(name) });
	// A name overrides the size limit, which otherwise keeps a small surface from decoding 4K.
	const source = new Watch.Video.Source({ broadcast, target: { name: rendition, pixels: 1280 * 720 } });
	const sync = new Watch.Sync({ delay: "instant" });
	// Zero ranks below poses and coarse geometry, which also share this connection.
	const decoder = new Watch.Video.Decoder({ source, sync, priority: 0 });
	return {
		frames: (effect) => decoder.frames.subscribe(effect, 1),
		bytes: () => decoder.out.stats.peek()?.bytes ?? 0,
		error: () => broadcast.out.error.peek() ?? source.out.error.peek() ?? decoder.out.error.peek(),
		presentation: () => source.out.catalog.peek() ?? {},
		close() {
			decoder.close();
			sync.close();
			source.close();
			broadcast.close();
		},
	};
}

/** Copies each frame into a canvas texture, so no frame outlives its paint. */
class Stream {
	readonly #effect = new Moq.Signals.Effect();
	readonly #canvas = new OffscreenCanvas(1, 1);
	readonly texture = new THREE.CanvasTexture(this.#canvas);
	#painted = false;
	#failure?: Error;
	#warned = false;

	constructor(readonly feed: Feed) {
		this.texture.colorSpace = THREE.SRGBColorSpace;
		// Match glTF, whose texture coordinates start at the top left.
		this.texture.flipY = false;
		this.texture.generateMipmaps = false;
		this.texture.minFilter = THREE.LinearFilter;
		this.#effect.cleanup(() => feed.close());
		this.#effect.spawn(() => this.#read());
	}

	/** Width over height of the last picture, or undefined before the first. */
	get aspect() {
		return this.#painted ? this.#canvas.width / this.#canvas.height : undefined;
	}

	get error() {
		const error = this.#failure ?? this.feed.error();
		if (error && !this.#warned) console.warn("Stage video unavailable", error);
		this.#warned = !!error;
		return error;
	}

	async #read() {
		const reader = this.feed.frames(this.#effect).getReader();
		try {
			for (;;) {
				const { value: frame, done } = await reader.read();
				if (done) return;
				try {
					if (this.#effect.abort.aborted) return;
					this.#paint(frame);
				} finally {
					frame.close();
				}
			}
		} catch (error) {
			if (this.#effect.abort.aborted) return;
			this.#failure = error instanceof Error ? error : new Error(String(error));
			this.feed.close();
		} finally {
			reader.cancel().catch(() => {});
		}
	}

	#paint(frame: VideoFrame) {
		const { rotation = 0, flip } = this.feed.presentation();
		const { displayWidth, displayHeight } = frame;
		const turns = Math.round(rotation / 90);
		const [width, height] = turns % 2 ? [displayHeight, displayWidth] : [displayWidth, displayHeight];
		const canvas = this.#canvas;
		if (canvas.width !== width || canvas.height !== height) {
			canvas.width = width;
			canvas.height = height;
			// GPU storage has a fixed size.
			this.texture.dispose();
		}
		const context = canvas.getContext("2d");
		if (!context) throw new Error("Canvas2D unavailable");
		context.setTransform(flip ? -1 : 1, 0, 0, 1, width / 2, height / 2);
		context.rotate((turns * Math.PI) / 2);
		context.drawImage(frame, -displayWidth / 2, -displayHeight / 2, displayWidth, displayHeight);
		this.#painted = true;
		this.texture.needsUpdate = true;
	}

	close() {
		this.#effect.close();
		this.texture.dispose();
	}
}

/** Spread the picture over a mesh's two widest axes, upright when seen from its positive side. */
export function project(source: THREE.BufferGeometry): THREE.BufferGeometry {
	const geometry = source.clone();
	geometry.computeBoundingBox();
	const { min, max } = geometry.boundingBox ?? new THREE.Box3();
	const size = max.clone().sub(min);
	const position = geometry.getAttribute("position");
	const uv = new Float32Array(position.count * 2);
	const thin = size.z <= size.x && size.z <= size.y ? "z" : size.x <= size.y ? "x" : "y";
	for (let i = 0; i < position.count; i++) {
		const right = (position.getX(i) - min.x) / (size.x || 1);
		const down = (max.y - position.getY(i)) / (size.y || 1);
		const front = (position.getZ(i) - min.z) / (size.z || 1);
		uv[2 * i] = thin === "x" ? 1 - front : right;
		uv[2 * i + 1] = thin === "y" ? front : down;
	}
	geometry.setAttribute("uv", new THREE.BufferAttribute(uv, 2));
	return geometry;
}

function findMesh(root: THREE.Object3D, name?: string): THREE.Mesh | undefined {
	const meshes: THREE.Mesh[] = [];
	root.traverse((object) => {
		if (object instanceof THREE.Mesh) meshes.push(object);
	});
	if (name === undefined) {
		const screen = ({ material }: THREE.Mesh) =>
			(Array.isArray(material) ? material : [material]).some((m) => /screen/i.test(m.name));
		return meshes.find(screen) ?? meshes[0];
	}
	// GLTFLoader sanitizes names, so prefer the originals kept in userData.
	return meshes.find((mesh) => {
		for (let object: THREE.Object3D | null = mesh; object; object = object.parent) {
			if ([object.userData.meshName, object.userData.name, object.name].includes(name)) return true;
			if (object === root) break;
		}
		return false;
	});
}

/** Whether the mesh and its ancestors are enabled. Entity visibility sits on the outermost group. */
function enabled(mesh: THREE.Object3D) {
	for (let object: THREE.Object3D | null = mesh; object; object = object.parent) if (!object.visible) return false;
	return true;
}

function billboardDistance({ near, far }: { near: number; far: number }) {
	return Math.min(far, Math.max(near, BILLBOARD_DISTANCE));
}

/** One manifest entry on one renderer. */
class Binding {
	readonly key: string;
	readonly #material = new THREE.MeshBasicMaterial({ toneMapped: false, side: THREE.DoubleSide });
	#root?: THREE.Object3D;
	#mesh?: THREE.Mesh;
	#billboard?: THREE.Mesh;
	#restore?: () => void;
	missing = false;

	constructor(readonly entry: Entry) {
		this.key = JSON.stringify([entry.broadcast, entry.rendition]);
	}

	/** The surface to draw on, or whether its geometry is still loading. */
	target(renderer: StageRenderer): THREE.Mesh | "loading" | undefined {
		const { targetEntityId, meshName, frustumCameraId } = this.entry;
		const { controller } = renderer;
		this.missing = false;
		const group = renderer.entityObject(targetEntityId);
		if (!group?.visible) return undefined;
		if (frustumCameraId !== undefined) {
			// Looking through this camera, or just leaving it in free view, its picture would cover the scene.
			const camera = controller.cameraView(frustumCameraId);
			const viewer = new THREE.Vector3(...controller.view.pos);
			if (viewer.distanceTo(new THREE.Vector3(...camera.pos)) < billboardDistance(camera)) return undefined;
			this.#billboard ??= new THREE.Mesh(project(new THREE.PlaneGeometry()), this.#material);
			return this.#billboard;
		}
		const assetId = controller.manifest.entities.find((entity) => entity.id === targetEntityId)?.assetId;
		const level = assetId === undefined ? "fine" : renderer.levels.get(assetId);
		if (!level) return "loading";
		const root = renderer.entityGeometry(targetEntityId);
		if (root !== this.#root) {
			this.hide();
			this.#root = root;
			this.#mesh = root && findMesh(root, meshName);
		}
		if (!this.#mesh) {
			this.missing = level === "fine";
			return this.missing ? undefined : "loading";
		}
		return enabled(this.#mesh) ? this.#mesh : undefined;
	}

	show(mesh: THREE.Mesh, stream: Stream, renderer: StageRenderer) {
		const { aspect } = stream;
		if (aspect === undefined) {
			this.hide();
			return;
		}
		if (this.#material.map !== stream.texture) {
			this.#material.map = stream.texture;
			this.#material.needsUpdate = true;
		}
		if (mesh === this.#billboard) {
			const view = renderer.controller.cameraView(this.entry.frustumCameraId ?? "");
			const distance = billboardDistance(view);
			const height = 2 * distance * Math.tan(THREE.MathUtils.degToRad(view.fovDeg / 2));
			mesh.quaternion.set(...view.quat);
			mesh.position
				.set(0, 0, -distance)
				.applyQuaternion(mesh.quaternion)
				.add(new THREE.Vector3(...view.pos));
			mesh.scale.set(height * (this.entry.aspect ?? aspect), height, 1);
			if (this.#restore) return;
			renderer.scene.add(mesh);
			this.#restore = () => mesh.removeFromParent();
			return;
		}
		if (this.#restore) return;
		const { material, geometry } = mesh;
		// An unnamed screen may have no texture coordinates, or a box's atlas of six faces.
		const projected = this.entry.meshName === undefined || !geometry.getAttribute("uv") ? project(geometry) : undefined;
		mesh.material = this.#material;
		if (projected) mesh.geometry = projected;
		this.#restore = () => {
			mesh.material = material;
			mesh.geometry = geometry;
			projected?.dispose();
		};
	}

	/** Give the mesh its own material back. */
	hide() {
		this.#restore?.();
		this.#restore = undefined;
	}

	close() {
		this.hide();
		this.#billboard?.geometry.dispose();
		this.#material.dispose();
	}
}

/**
 * Plays a manifest's video textures. Streams are keyed by broadcast and rendition, so they survive
 * manifest revisions and entries showing the same picture share a decoder.
 */
export class VideoTextures {
	readonly #streams = new Map<string, Stream>();
	readonly #events = new AbortController();
	readonly #open: (entry: Entry) => Feed;
	#renderer?: StageRenderer;
	#bindings: Binding[] = [];
	#boundAt = 0;
	#closedBytes = 0;
	#hidden = false;
	#onScreen = true;
	warning = "";

	constructor(open: (entry: Entry) => Feed, canvas?: HTMLCanvasElement) {
		this.#open = open;
		const { signal } = this.#events;
		if (typeof document !== "undefined") {
			this.#hidden = document.hidden;
			document.addEventListener(
				"visibilitychange",
				() => {
					this.#hidden = document.hidden;
					if (this.#hidden) this.stop();
				},
				{ signal },
			);
		}
		if (canvas && typeof IntersectionObserver !== "undefined") {
			const observer = new IntersectionObserver((entries) => {
				this.#onScreen = entries[entries.length - 1].isIntersecting;
				if (!this.#onScreen) this.stop();
			});
			observer.observe(canvas);
			signal.addEventListener("abort", () => observer.disconnect());
		}
	}

	/** Cumulative encoded bytes received, including by streams that have ended. */
	get bytes() {
		let total = this.#closedBytes;
		for (const stream of this.#streams.values()) total += stream.feed.bytes();
		return total;
	}

	/** Reconcile streams and surfaces before a draw. */
	update(renderer: StageRenderer, now = nowMs()) {
		if (this.#events.signal.aborted || this.#hidden || !this.#onScreen) return;
		if (renderer !== this.#renderer) {
			this.unbind();
			this.#renderer = renderer;
			this.#boundAt = now;
			this.#bindings = renderer.controller.manifest.videoTextures.map((entry) => new Binding(entry));
		}
		const wanted = new Map<string, { entry: Entry; surfaces: Map<Binding, THREE.Mesh> }>();
		const claimed = new Set<THREE.Mesh>();
		for (const binding of this.#bindings) {
			const { key, entry } = binding;
			const target = binding.target(renderer);
			const streaming = this.#streams.has(key);
			// Visibility is only known once a keyframe has applied.
			const usable =
				target === "loading"
					? streaming && now - this.#boundAt < RELOAD_GRACE_MS
					: target && !claimed.has(target) && (streaming || renderer.controller.ready);
			if (!usable) {
				binding.hide();
				continue;
			}
			const want = wanted.get(key) ?? { entry, surfaces: new Map() };
			wanted.set(key, want);
			if (target instanceof THREE.Mesh) {
				claimed.add(target);
				want.surfaces.set(binding, target);
			}
		}
		const feeds = wanted.size;
		// Manifest order decides which feeds play.
		for (const [key, { surfaces }] of [...wanted].slice(MAX_VIDEO_DECODERS)) {
			for (const binding of surfaces.keys()) binding.hide();
			wanted.delete(key);
		}
		for (const key of [...this.#streams.keys()]) if (!wanted.has(key)) this.#end(key);
		let failed = false;
		for (const [key, { entry, surfaces }] of wanted) {
			let stream = this.#streams.get(key);
			if (!stream) {
				stream = new Stream(this.#open(entry));
				this.#streams.set(key, stream);
			}
			for (const [binding, mesh] of surfaces) binding.show(mesh, stream, renderer);
			if (stream.error) failed = true;
		}
		if (feeds > MAX_VIDEO_DECODERS) this.warning = `Showing ${MAX_VIDEO_DECODERS} of ${feeds} video feeds`;
		else if (failed) this.warning = "Video unavailable";
		else this.warning = this.#bindings.some((binding) => binding.missing) ? "Video surface missing" : "";
	}

	#end(key: string) {
		const stream = this.#streams.get(key);
		if (!stream) return;
		this.#streams.delete(key);
		this.#closedBytes += stream.feed.bytes();
		stream.close();
	}

	/** Let go of the renderer's scene. Streams keep playing for the next one. */
	unbind() {
		for (const binding of this.#bindings) binding.close();
		this.#bindings = [];
		// The next renderer may share this GL context, but not its record of the uploads.
		for (const { texture } of this.#streams.values()) texture.dispose();
		this.#renderer = undefined;
	}

	/** End every subscription. The next update starts the ones it still wants. */
	stop() {
		for (const binding of this.#bindings) binding.hide();
		for (const key of [...this.#streams.keys()]) this.#end(key);
		this.warning = "";
	}

	close() {
		this.stop();
		this.unbind();
		this.#events.abort();
	}
}
