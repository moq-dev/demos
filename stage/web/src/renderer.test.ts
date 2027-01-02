import { expect, spyOn, test } from "bun:test";
import { Duration, Instant, yieldNow } from "@moq/clock";
import { Manual } from "@moq/clock/test";
import * as Spark from "@sparkjsdev/spark";
import * as THREE from "three";
import manifestFixture from "../../fixtures/manifest.json";
import { CameraController } from "./camera.ts";
import { decoded, StageRenderer } from "./renderer.ts";
import { VideoTextures } from "./video.ts";
import { manifestSchema } from "./wire.ts";

const sceneManifest = () => manifestSchema.parse(structuredClone(manifestFixture));

function fakeCanvas() {
	const target = new EventTarget();
	return Object.assign(target, {
		clientWidth: 800,
		clientHeight: 480,
		ownerDocument: new EventTarget(),
		style: { touchAction: "", cursor: "" },
		getBoundingClientRect: () => ({ left: 0, top: 0, width: 800, height: 480 }),
		setPointerCapture: () => {},
		releasePointerCapture: () => {},
	}) as unknown as HTMLCanvasElement;
}

function stubRaf() {
	const globals = globalThis as Record<string, unknown>;
	const prevRequest = globals.requestAnimationFrame;
	const prevCancel = globals.cancelAnimationFrame;
	let nextId = 1;
	const pending = new Map<number, FrameRequestCallback>();
	let scheduled = 0;
	globals.requestAnimationFrame = (cb: FrameRequestCallback) => {
		scheduled++;
		const id = nextId++;
		pending.set(id, cb);
		return id;
	};
	globals.cancelAnimationFrame = (id: number) => {
		pending.delete(id);
	};
	return {
		pending,
		get scheduled() {
			return scheduled;
		},
		resetCount() {
			scheduled = 0;
		},
		flush() {
			const batch = [...pending.entries()];
			pending.clear();
			for (const [, cb] of batch) cb(0);
		},
		restore() {
			globals.requestAnimationFrame = prevRequest;
			globals.cancelAnimationFrame = prevCancel;
		},
	};
}

function stubWebGL(isContextLost: () => boolean) {
	return spyOn(THREE, "WebGLRenderer").mockImplementation(
		(() =>
			({
				setSize() {},
				render() {},
				getContext: () => ({ isContextLost }),
				dispose() {},
				forceContextLoss() {},
			}) as unknown as THREE.WebGLRenderer) as unknown as never,
	);
}

test("a decode whose worker never starts ends at the deadline or when the renderer closes", async () => {
	const stuck = new Promise<never>(() => {});
	const open = new AbortController();
	await expect(decoded(stuck, open.signal, Duration.millis(1))).rejects.toThrow("timed out");
	const pending = decoded(stuck, open.signal);
	open.abort(new Error("closed"));
	await expect(pending).rejects.toThrow("closed");
	await expect(decoded(stuck, open.signal)).rejects.toThrow("closed");
	expect(await decoded(Promise.resolve(1), new AbortController().signal)).toBe(1);
});

test("completion disarms the deadline and late decoder results are discarded exactly once", async () => {
	const clock = new Manual();
	const installed = clock.install();
	try {
		const open = new AbortController();
		expect(await decoded(Promise.resolve(1), open.signal, Duration.secs(1))).toBe(1);
		const late = Promise.withResolvers<number>();
		const discarded: number[] = [];
		const pending = decoded(late.promise, open.signal, Duration.secs(2), (value) => discarded.push(value));
		const rejected = pending.catch((error) => error);
		const fired = await clock.fire();
		expect(fired.since(Instant.ZERO).asMillis()).toBe(2000);
		expect((await rejected).message).toContain("timed out");
		late.resolve(2);
		await late.promise;
		expect(discarded).toEqual([2]);
	} finally {
		installed.close();
	}
});

test("replacing videos and closing a renderer clear the previous VideoTextures onChange callback", () => {
	const makeVideos = () =>
		new VideoTextures(() => {
			throw new Error("unused");
		});
	const first = makeVideos();
	const second = makeVideos();
	const renderer = new StageRenderer(new CameraController(sceneManifest()));
	const other = new StageRenderer(new CameraController(sceneManifest()));
	try {
		renderer.videos = first;
		expect(first.onChange).toBeTypeOf("function");

		renderer.videos = second;
		expect(first.onChange).toBeUndefined();
		expect(second.onChange).toBeTypeOf("function");

		// Reassigning a shared VideoTextures to another renderer keeps the newer owner's callback on close.
		other.videos = second;
		const otherCallback = second.onChange;
		renderer.close();
		expect(second.onChange).toBe(otherCallback);

		other.videos = undefined;
		expect(second.onChange).toBeUndefined();

		other.videos = first;
		expect(first.onChange).toBeTypeOf("function");
		other.close();
		expect(first.onChange).toBeUndefined();
	} finally {
		renderer.close();
		other.close();
		first.close();
		second.close();
	}
});

test("setAsset ignores unknown and prototype asset ids instead of throwing", async () => {
	const manifest = sceneManifest();
	const renderer = new StageRenderer(new CameraController(manifest));
	const loaded = { level: "fine" as const, bytes: new Uint8Array(), ref: manifest.assets.panel.lods.fine };
	try {
		await expect(renderer.setAsset("missing-asset", loaded)).resolves.toBeUndefined();
		await expect(renderer.setAsset("toString", loaded)).resolves.toBeUndefined();
		expect(renderer.levels.size).toBe(0);
	} finally {
		renderer.close();
	}
});

test("a lost-context throw from Spark sort does not spin rAF before webglcontextlost fires", async () => {
	const raf = stubRaf();
	let lost = false;
	const webgl = stubWebGL(() => lost);
	const sparkSpy = spyOn(Spark, "SparkRenderer").mockImplementation(((options?: { renderer: THREE.WebGLRenderer }) => {
		const node = new THREE.Object3D() as unknown as Spark.SparkRenderer;
		Object.assign(node, {
			renderer: options?.renderer,
			update: async () => {
				lost = true;
				throw new Error("GPU readback failed on lost context");
			},
			dispose() {},
		});
		return node;
	}) as unknown as never);
	const splatSpy = spyOn(Spark, "SplatMesh").mockImplementation((() => {
		const node = new THREE.Object3D() as unknown as Spark.SplatMesh;
		Object.assign(node, { initialized: Promise.resolve(), dispose() {} });
		return node;
	}) as unknown as never);
	const manifest = sceneManifest();
	const coarseRef = manifest.assets.bay.lods.coarse;
	if (!coarseRef) throw new Error("expected coarse bay splat");
	const renderer = new StageRenderer(new CameraController(manifest), fakeCanvas());
	try {
		await renderer.setAsset("bay", {
			level: "coarse",
			bytes: new Uint8Array([1]),
			ref: coarseRef,
		});
		raf.resetCount();
		raf.flush();
		await yieldNow();
		expect(renderer.warning).toBe("");
		expect(raf.scheduled).toBe(0);
		expect(raf.pending.size).toBe(0);
	} finally {
		renderer.close();
		splatSpy.mockRestore();
		sparkSpy.mockRestore();
		webgl.mockRestore();
		raf.restore();
	}
});

test("webglcontextlost disconnects OrbitControls so unseen freeCam input cannot accumulate while lost", () => {
	const raf = stubRaf();
	let lost = false;
	const webgl = stubWebGL(() => lost);
	const canvas = fakeCanvas();
	const controller = new CameraController(sceneManifest());
	const renderer = new StageRenderer(controller, canvas);
	const wheel = () => Object.assign(new Event("wheel", { cancelable: true }), { deltaY: 120, deltaMode: 0 });
	try {
		controller.setFreeCam(true);
		raf.flush();
		const initialPos = [...controller.view.pos] as [number, number, number];
		canvas.dispatchEvent(wheel());
		expect(controller.view.pos).not.toEqual(initialPos);

		lost = true;
		const lostEvent = new Event("webglcontextlost", { cancelable: true });
		canvas.dispatchEvent(lostEvent);
		expect(lostEvent.defaultPrevented).toBe(true);

		const frozenPos = [...controller.view.pos] as [number, number, number];
		const frozenQuat = [...controller.view.quat] as [number, number, number, number];
		// Wheel input, gizmo orbit re-enable, and WASD must not mutate freeCam while context is lost.
		canvas.dispatchEvent(wheel());
		renderer.orbitEnabled = true;
		canvas.dispatchEvent(wheel());
		canvas.dispatchEvent(Object.assign(new Event("keydown", { cancelable: true }), { code: "KeyW" }));
		renderer.update(100);
		expect(controller.view.pos).toEqual(frozenPos);
		expect(controller.view.quat).toEqual(frozenQuat);

		// Restoring the context reconnects OrbitControls on the next draw.
		lost = false;
		canvas.dispatchEvent(new Event("webglcontextrestored"));
		raf.flush();
		canvas.dispatchEvent(wheel());
		expect(controller.view.pos).not.toEqual(frozenPos);
	} finally {
		renderer.close();
		webgl.mockRestore();
		raf.restore();
	}
});
