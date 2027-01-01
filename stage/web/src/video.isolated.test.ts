import { afterAll, afterEach, beforeAll, expect, spyOn, test } from "bun:test";
import { readFileSync } from "node:fs";
import { Duration, yieldNow } from "@moq/clock";
import { Manual } from "@moq/clock/test";
import * as Moq from "@moq/net";
import * as THREE from "three";
import base from "../../fixtures/manifest.json";
import { CameraController } from "./camera.ts";
import { StageRenderer } from "./renderer.ts";
import { nowMs } from "./time.ts";
import { type Feed, MAX_VIDEO_DECODERS, openFeed, project, VideoTextures } from "./video.ts";
import { type Manifest, manifestSchema, type StateFrame } from "./wire.ts";

type Entry = Manifest["videoTextures"][number];

let failDraw = false;
class Canvas {
	constructor(
		public width: number,
		public height: number,
	) {}
	getContext() {
		return {
			setTransform() {},
			rotate() {},
			drawImage() {
				if (failDraw) throw new Error("draw failed");
			},
		};
	}
}
const original = globalThis.OffscreenCanvas;
beforeAll(() => {
	globalThis.OffscreenCanvas = Canvas as unknown as typeof OffscreenCanvas;
});
afterAll(() => {
	globalThis.OffscreenCanvas = original;
});

class Frame {
	closed = 0;
	constructor(
		readonly displayWidth = 640,
		readonly displayHeight = 480,
	) {}
	close() {
		this.closed++;
	}
}

class FakeFeed implements Feed {
	static open: FakeFeed[] = [];
	static opened = 0;
	received = 0;
	readonly failure = new Moq.Signals.Signal<Error | undefined>(undefined);
	turn: { rotation?: number; flip?: boolean } = {};
	#controller?: ReadableStreamDefaultController<VideoFrame>;
	constructor(readonly entry: Entry) {
		FakeFeed.open.push(this);
		FakeFeed.opened++;
		expect(FakeFeed.open.length).toBeLessThanOrEqual(MAX_VIDEO_DECODERS);
	}
	frames() {
		return new ReadableStream<VideoFrame>({
			start: (controller) => {
				this.#controller = controller;
			},
		});
	}
	async push(frame: Frame) {
		this.#controller?.enqueue(frame as unknown as VideoFrame);
		await yieldNow();
	}
	bytes = () => this.received;
	error = (effect?: Moq.Signals.Effect) => (effect ? effect.get(this.failure) : this.failure.peek());
	presentation = () => this.turn;
	close() {
		FakeFeed.open = FakeFeed.open.filter((feed) => feed !== this);
	}
}

const closers: (() => void)[] = [];
afterEach(() => {
	for (const close of closers.splice(0).reverse()) close();
	expect(FakeFeed.open).toEqual([]);
	FakeFeed.opened = 0;
	failDraw = false;
});

const proxyBox = { min: [-1, -1, -0.1], max: [1, 1, 0.1] };
/** Entity 5 is a screen. Entities 100 and up are asset-free screens. */
function scene(videoTextures: Entry[], revision = 1, asset = false): Manifest {
	const { kind, name, initialTransform } = base.entities.find(({ id }) => id === 5) ?? base.entities[0];
	const bare = { kind, name, initialTransform };
	return manifestSchema.parse({
		...base,
		revision,
		entities: [
			...base.entities.filter(({ id }) => id !== 5),
			asset ? { ...bare, id: 5, assetId: "panel" } : { ...bare, id: 5, proxyBox },
			...Array.from({ length: 6 }, (_, i) => ({ ...bare, id: 100 + i, proxyBox })),
		],
		videoTextures,
	});
}
const screens = (count: number): Entry[] =>
	Array.from({ length: count }, (_, i) => ({ id: `v${i}`, targetEntityId: 100 + i, broadcast: `cam/${i}.hang` }));

function keyframe(manifest: Manifest, hidden: number[] = [], timestampUs = 1n): StateFrame {
	return {
		version: 1,
		flags: 1,
		keyframe: true,
		manifestRevision: manifest.revision,
		timestampUs,
		cameras: [
			{
				cameraIndex: 0,
				flags: 0,
				pos: [0, 2, 4],
				quat: [0, 0, 0, 1],
				quatI16: [0, 0, 0, 32767],
				fovDeg: 60,
				near: 0.125,
				far: 100,
			},
		],
		entities: manifest.entities.map(({ id }) => ({
			entityId: id,
			pos: [0, 0, 0],
			quat: [0, 0, 0, 1],
			quatI16: [0, 0, 0, 32767],
			uniformScale: 1,
			flags: hidden.includes(id) ? 0 : 1,
		})),
	};
}
function render(manifest: Manifest, videos: VideoTextures, ready = true) {
	const renderer = new StageRenderer(new CameraController(manifest));
	renderer.videos = videos;
	if (ready) renderer.controller.apply(keyframe(manifest));
	renderer.update();
	closers.push(() => renderer.close());
	return renderer;
}
function player(canvas?: HTMLCanvasElement) {
	const videos = new VideoTextures((entry) => new FakeFeed(entry), canvas);
	closers.push(() => videos.close());
	return videos;
}
const names = () => FakeFeed.open.map(({ entry }) => entry.broadcast).sort();
const material = (renderer: StageRenderer, id: number) =>
	(renderer.entityGeometry(id) as THREE.Mesh).material as THREE.MeshBasicMaterial;

test("plays at most four feeds in manifest order and reports the rest", () => {
	const videos = player();
	const manifest = scene(screens(6));
	const renderer = render(manifest, videos);
	expect(names()).toEqual(["cam/0.hang", "cam/1.hang", "cam/2.hang", "cam/3.hang"]);
	expect(videos.warning).toBe("Showing 4 of 6 video feeds");
	// Disabling targets frees their decoders for the entries that were waiting.
	renderer.controller.apply(keyframe(manifest, [100, 102], 2n));
	renderer.update();
	expect(names()).toEqual(["cam/1.hang", "cam/3.hang", "cam/4.hang", "cam/5.hang"]);
	expect(videos.warning).toBe("");
});

test("entries showing the same rendition share a decoder", async () => {
	const videos = player();
	const [a, b, c] = screens(3);
	const renderer = render(
		scene([a, { ...b, broadcast: a.broadcast }, { ...c, broadcast: a.broadcast, rendition: "main" }]),
		videos,
	);
	expect(FakeFeed.opened).toBe(2);
	await FakeFeed.open[0].push(new Frame());
	renderer.update();
	expect(material(renderer, 100).map).toBeTruthy();
	expect(material(renderer, 101).map).toBe(material(renderer, 100).map);
	expect(material(renderer, 102).map).toBeNull();
});

test("a revision adds, changes and removes entries without restarting the others", async () => {
	const videos = player();
	const [a, b, c, d] = screens(4);
	const first = render(scene([a, b, c]), videos);
	const kept = FakeFeed.open[0];
	await kept.push(new Frame());
	first.update();
	const texture = material(first, 100).map;
	first.close();
	expect(material(first, 100).map).toBeNull();
	expect(names()).toEqual(["cam/0.hang", "cam/1.hang", "cam/2.hang"]);
	// Until the first keyframe reveals which targets are visible, only existing streams play.
	const manifest = scene([{ ...a, targetEntityId: 105 }, { ...b, broadcast: "cam/new.hang" }, d], 2);
	const second = render(manifest, videos, false);
	expect(names()).toEqual(["cam/0.hang"]);
	second.controller.apply(keyframe(manifest));
	second.update();
	expect(names()).toEqual(["cam/0.hang", "cam/3.hang", "cam/new.hang"]);
	expect(FakeFeed.open[0]).toBe(kept);
	expect(FakeFeed.opened).toBe(5);
	expect(material(second, 105).map).toBe(texture);
	expect(material(second, 100).map).toBeNull();
});

test("streams survive a geometry reload, but not a mesh that never returns", () => {
	const videos = player();
	const entry = { ...screens(1)[0], targetEntityId: 5 };
	render(scene([entry]), videos).close();
	const renderer = render(scene([entry], 2, true), videos);
	const start = nowMs();
	expect(FakeFeed.open.length).toBe(1);
	renderer.update(start + 60_000);
	expect(FakeFeed.open).toEqual([]);
	// Nor does one start before its geometry.
	renderer.update();
	expect(FakeFeed.open).toEqual([]);
});

test("closes every frame after upload, on failure and on teardown", async () => {
	const warn = spyOn(console, "warn").mockImplementation(() => {});
	closers.push(() => warn.mockRestore());
	const videos = player();
	const renderer = render(scene(screens(2)), videos);
	const [feed, broken] = FakeFeed.open;
	const shown = [new Frame(), new Frame(), new Frame(1280, 720)];
	for (const frame of shown) {
		await feed.push(frame);
		renderer.update();
		expect(frame.closed).toBe(1);
	}
	expect(material(renderer, 100).map?.image).toMatchObject({ width: 1280, height: 720 });
	feed.turn = { rotation: 90, flip: true };
	await feed.push(new Frame(1280, 720));
	expect(material(renderer, 100).map?.image).toMatchObject({ width: 720, height: 1280 });

	failDraw = true;
	const failed = new Frame();
	await broken.push(failed);
	failDraw = false;
	renderer.update();
	expect(failed.closed).toBe(1);
	expect(videos.warning).toBe("Video unavailable");
	expect(FakeFeed.open).toEqual([feed]);

	// A frame already on its way when the stream ends.
	const late = new Frame();
	const pushed = feed.push(late);
	videos.close();
	await pushed;
	expect(late.closed).toBe(1);
	expect(material(renderer, 100).map).toBeNull();
	renderer.update();
	expect(FakeFeed.open).toEqual([]);
});

test("counts bytes across streams that come and go", () => {
	const videos = player();
	const manifest = scene(screens(2));
	const renderer = render(manifest, videos);
	FakeFeed.open[0].received = 1000;
	FakeFeed.open[1].received = 500;
	expect(videos.bytes).toBe(1500);
	renderer.controller.apply(keyframe(manifest, [100], 2n));
	renderer.update();
	expect(names()).toEqual(["cam/1.hang"]);
	expect(videos.bytes).toBe(1500);
	FakeFeed.open[0].received = 700;
	expect(videos.bytes).toBe(1700);
	videos.stop();
	expect(videos.bytes).toBe(1700);
});

test("unsubscribes while the tab is hidden, the canvas is off screen or the mesh is disabled", () => {
	const tab = Object.assign(new EventTarget(), { hidden: false });
	let seen: (visible: boolean) => void = () => {};
	let observing = 0;
	class Observer {
		constructor(callback: (entries: { isIntersecting: boolean }[]) => void) {
			seen = (isIntersecting) => callback([{ isIntersecting }]);
		}
		observe() {
			observing++;
		}
		disconnect() {
			observing--;
		}
	}
	const globals = globalThis as Record<string, unknown>;
	const before = { document: globals.document, IntersectionObserver: globals.IntersectionObserver };
	Object.assign(globals, { document: tab, IntersectionObserver: Observer });
	try {
		const videos = player({} as HTMLCanvasElement);
		const renderer = render(scene(screens(1)), videos);
		const check = (playing: boolean) => {
			renderer.update();
			expect(FakeFeed.open.length).toBe(Number(playing));
		};
		const hide = (hidden: boolean) => {
			tab.hidden = hidden;
			tab.dispatchEvent(new Event("visibilitychange"));
		};
		check(true);
		hide(true);
		// No draw happens in a hidden tab.
		expect(FakeFeed.open).toEqual([]);
		check(false);
		hide(false);
		check(true);
		seen(false);
		expect(FakeFeed.open).toEqual([]);
		check(false);
		seen(true);
		check(true);
		const mesh = renderer.entityGeometry(100) as THREE.Mesh;
		mesh.visible = false;
		check(false);
		mesh.visible = true;
		check(true);
		videos.close();
		expect(observing).toBe(0);
		check(false);
	} finally {
		Object.assign(globals, before);
	}
});

test("a frustum billboard fills its camera's view and hides when looking through it", async () => {
	const videos = player();
	const pov: Entry = { id: "pov", targetEntityId: 3, broadcast: "cam/pov.hang", frustumCameraId: "arm/wrist" };
	const renderer = render(scene([pov]), videos);
	await FakeFeed.open[0].push(new Frame());
	renderer.update();
	const board = renderer.scene.children.find((object) => object instanceof THREE.Mesh) as THREE.Mesh;
	// Clamped out to the camera's near plane.
	const height = 2 * 0.125 * Math.tan(Math.PI / 6);
	expect(board.scale.y).toBeCloseTo(height);
	expect(board.scale.x).toBeCloseTo((height * 640) / 480);
	expect(board.position.toArray()).toEqual([0, 0.25, -0.125]);
	renderer.controller.selectCamera("arm/wrist");
	renderer.update();
	expect(board.parent).toBeNull();
	expect(FakeFeed.open).toEqual([]);
	// Free view starts at the same pose, so the billboard waits until the visitor backs away.
	renderer.controller.setFreeCam(true);
	renderer.update();
	expect(FakeFeed.open).toEqual([]);
	renderer.controller.moveFreeCam([0, 0, 1]);
	renderer.update();
	expect(names()).toEqual(["cam/pov.hang"]);
});

test("a named mesh keeps its texture coordinates and a missing one is reported", async () => {
	const videos = player();
	const entry = { ...screens(1)[0], targetEntityId: 5 };
	const renderer = render(scene([{ ...entry, meshName: "panel" }], 1, false), videos);
	expect(videos.warning).toBe("Video surface missing");
	expect(FakeFeed.open).toEqual([]);
	renderer.close();

	const next = new StageRenderer(new CameraController(scene([{ ...entry, meshName: "panel" }], 2)));
	closers.push(() => next.close());
	const mesh = next.entityGeometry(5) as THREE.Mesh;
	mesh.userData.meshName = "panel";
	const { geometry, material } = mesh;
	next.videos = videos;
	next.controller.apply(keyframe(next.controller.manifest));
	next.update();
	await FakeFeed.open[0].push(new Frame());
	next.update();
	expect(mesh.material).not.toBe(material);
	expect(mesh.geometry).toBe(geometry);
	videos.stop();
	expect(mesh.material).toBe(material);
});

test("projects an upright picture onto the widest face", () => {
	const uvAt = (size: [number, number, number], corner: [number, number, number]) => {
		const geometry = project(new THREE.BoxGeometry(...size));
		const position = geometry.getAttribute("position");
		const uv = geometry.getAttribute("uv");
		const at = new THREE.Vector3();
		for (let i = 0; i < position.count; i++) {
			at.fromBufferAttribute(position, i);
			if (corner.every((sign, axis) => Math.sign(at.getComponent(axis)) === sign)) return [uv.getX(i), uv.getY(i)];
		}
		throw new Error("missing corner");
	};
	// The top left, seen from +Z, +X and above.
	expect(uvAt([4, 2, 0.1], [-1, 1, 1])).toEqual([0, 0]);
	expect(uvAt([0.1, 2, 4], [1, 1, 1])).toEqual([0, 0]);
	expect(uvAt([4, 0.1, 2], [-1, 1, -1])).toEqual([0, 0]);
	expect(uvAt([4, 2, 0.1], [1, -1, 1])).toEqual([1, 1]);
});

test("a live feed subscribes on the borrowed origin and releases it", async () => {
	const origin = new Moq.Origin.Producer();
	using route = origin.route(Moq.Path.from("cam/0.hang"));
	const catalog = route.broadcast.createTrack("catalog.json", { compression: "deflate" });
	if (!catalog) throw new Error("missing catalog");
	const borrowed = new Moq.Signals.Signal<Moq.Origin.Table | undefined>(origin);
	const videos = new VideoTextures((entry) => openFeed(borrowed, entry));
	closers.push(() => origin.close());
	const renderer = render(scene(screens(1)), videos);
	try {
		await yieldNow();
		expect(catalog.demand().wanted.peek()).toBe(true);
		videos.stop();
		await yieldNow();
		expect(catalog.demand().wanted.peek()).toBe(false);
		renderer.update();
		await yieldNow();
		expect(catalog.demand().wanted.peek()).toBe(true);
	} finally {
		videos.close();
	}
	await yieldNow();
	expect(catalog.demand().wanted.peek()).toBe(false);
	expect(borrowed.peek()).toBe(origin);
});

test("proxy, coarse and fine GLB screens return their geometry before disposal and share one live texture", async () => {
	const [screen, other] = screens(2);
	const manifest = scene(
		[
			{ ...screen, targetEntityId: 5 },
			{ ...other, broadcast: screen.broadcast },
		],
		1,
		true,
	);
	const panel = manifest.entities.find(({ id }) => id === 5);
	if (!panel) throw new Error("missing panel");
	panel.proxyBox = manifest.bounds;
	const videos = player();
	const renderer = render(manifest, videos);
	const mesh = () => {
		const root = renderer.entityGeometry(5);
		const mesh = root?.getObjectByProperty("isMesh", true);
		if (!(mesh instanceof THREE.Mesh)) throw new Error("missing mesh");
		return mesh;
	};
	const feed = FakeFeed.open[0];
	await feed.push(new Frame());
	let disposed = 0;
	for (const level of ["coarse", "fine"] as const) {
		const old = mesh();
		const { geometry, material: original } = old;
		let releases = 0;
		geometry.addEventListener("dispose", () => releases++);
		original.addEventListener("dispose", () => releases++);
		renderer.update();
		const texture = old.material.map;
		expect(texture).toBeTruthy();
		expect(texture).toBe(material(renderer, 101).map);
		texture.addEventListener("dispose", () => disposed++);
		old.material.addEventListener("dispose", () => disposed++);
		const projected = old.geometry;
		expect(projected).not.toBe(geometry);
		projected.addEventListener("dispose", () => releases++);
		const bytes = readFileSync(new URL(`../../fixtures/${level}.glb`, import.meta.url));
		await renderer.setAsset("panel", { level, bytes, ref: base.assets.panel.lods[level] });
		expect(old.geometry).toBe(geometry);
		expect(old.material).toBe(original);
		expect(releases).toBe(3);
		expect(disposed).toBe(0);
	}
	renderer.update();
	expect(mesh().material.map).toBe(material(renderer, 101).map);
	expect(FakeFeed.opened).toBe(1);
});

test("a failed stream gives up its slot and retries after backoff", async () => {
	const videos = player();
	const renderer = render(scene(screens(5)), videos);
	const first = FakeFeed.open[0];
	await first.push(new Frame());
	renderer.update();
	expect(material(renderer, 100).map).toBeTruthy();
	const warn = spyOn(console, "warn").mockImplementation(() => {});
	closers.push(() => warn.mockRestore());
	first.failure.set(new Error("lost feed"));
	const now = nowMs();
	renderer.update(now);
	expect(material(renderer, 100).map).toBeNull();
	expect(names()).toEqual(["cam/1.hang", "cam/2.hang", "cam/3.hang", "cam/4.hang"]);
	renderer.update(now + 100);
	expect(FakeFeed.opened).toBe(5);
	renderer.update(now + 5000);
	expect(names()).toEqual(["cam/0.hang", "cam/1.hang", "cam/2.hang", "cam/3.hang"]);
	expect(FakeFeed.opened).toBe(6);
});

test("a mesh name wins over an ancestor and primitives without positions are skipped", async () => {
	expect(project(new THREE.BufferGeometry()).hasAttribute("uv")).toBe(false);
	const videos = player();
	const renderer = render(scene([{ ...screens(1)[0], targetEntityId: 5, meshName: "panel" }], 1, true), videos);
	const bytes = readFileSync(new URL("../../fixtures/coarse.glb", import.meta.url));
	await renderer.setAsset("panel", { level: "coarse", bytes, ref: base.assets.panel.lods.coarse });
	const root = renderer.entityGeometry(5);
	if (!root) throw new Error("missing model");
	root.name = "panel";
	root.traverse((object) => {
		if (object instanceof THREE.Mesh) {
			object.name = "other";
			object.userData = {};
		}
	});
	const empty = new THREE.Mesh();
	empty.name = "panel";
	const screen = new THREE.Mesh(new THREE.PlaneGeometry(), new THREE.MeshBasicMaterial());
	screen.name = "panel";
	root.add(empty, screen);
	renderer.update();
	await FakeFeed.open[0].push(new Frame());
	renderer.update();
	expect(screen.material.map).toBeTruthy();
});

test("asks for an update on each picture, failure, retry and return to the screen, and otherwise stays quiet", async () => {
	const clock = new Manual();
	const installed = clock.install();
	const warn = spyOn(console, "warn").mockImplementation(() => {});
	const tab = Object.assign(new EventTarget(), { hidden: false });
	const globals = globalThis as Record<string, unknown>;
	const before = globals.document;
	globals.document = tab;
	try {
		const videos = player();
		const renderer = render(scene(screens(1)), videos);
		let changes = 0;
		videos.onChange = () => {
			changes++;
			renderer.update();
		};
		const expectChanges = async (count: number) => {
			await yieldNow();
			expect(changes).toBe(count);
			changes = 0;
		};
		await clock.advance(Duration.secs(60));
		await expectChanges(0);
		await FakeFeed.open[0].push(new Frame());
		await expectChanges(1);
		expect(material(renderer, 100).map).toBeTruthy();
		FakeFeed.open[0].failure.set(new Error("lost feed"));
		await expectChanges(1);
		expect(FakeFeed.open).toEqual([]);
		await clock.advance(Duration.millis(4999));
		await expectChanges(0);
		await clock.advance(Duration.millis(1));
		await expectChanges(1);
		expect(names()).toEqual(["cam/0.hang"]);
		tab.hidden = true;
		tab.dispatchEvent(new Event("visibilitychange"));
		await expectChanges(0);
		tab.hidden = false;
		tab.dispatchEvent(new Event("visibilitychange"));
		await expectChanges(1);
		expect(names()).toEqual(["cam/0.hang"]);
	} finally {
		globals.document = before;
		warn.mockRestore();
		installed.close();
	}
});

test("a stream whose mesh never returns ends without another frame", async () => {
	const clock = new Manual();
	const installed = clock.install();
	try {
		const videos = player();
		const entry = { ...screens(1)[0], targetEntityId: 5 };
		render(scene([entry]), videos).close();
		const renderer = render(scene([entry], 2, true), videos);
		videos.onChange = () => renderer.update();
		await clock.advance(Duration.millis(9999));
		expect(FakeFeed.open.length).toBe(1);
		await clock.advance(Duration.millis(1));
		expect(FakeFeed.open).toEqual([]);
	} finally {
		installed.close();
	}
});
