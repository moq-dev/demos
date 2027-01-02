import { afterEach, beforeEach, expect, test } from "bun:test";
import { Effect, Signal } from "@moq/signals";
import type { Broadcast } from "./broadcast";
import { Vector } from "./geometry";
import type { GLContext } from "./gl/context";
import { Video } from "./video";

const requests: string[] = [];
const uploads: string[] = [];
const sizes: number[] = [];
const glCalls: { kind: "texImage2D" | "texSubImage2D"; source: unknown }[] = [];
const broken = new Set<string>();

// Complete even cached loads inside the src setter.
class TestImage extends EventTarget {
	width = 0;
	height = 0;
	naturalWidth = 64;
	naturalHeight = 64;
	#src = "";

	get src() {
		return this.#src;
	}

	set src(value: string) {
		this.#src = new URL(value, location.href).href;
		const path = new URL(this.#src).pathname;
		requests.push(path);
		this.dispatchEvent(new Event(broken.has(path) ? "error" : "load"));
	}
}

const real = { image: globalThis.Image, random: Math.random, getContext: HTMLCanvasElement.prototype.getContext };
const page = (window as unknown as { happyDOM: { setURL(url: string): void } }).happyDOM;
const original = location.href;
let drawn: string;
const gl = {
	createTexture: () => ({}),
	deleteTexture() {},
	bindTexture() {},
	texParameteri() {},
	texImage2D(...args: unknown[]) {
		const source = args.at(-1);
		if (!(source instanceof Uint8Array)) glCalls.push({ kind: "texImage2D", source });
		if (source instanceof HTMLCanvasElement) {
			uploads.push(drawn);
			sizes.push(source.width);
		}
	},
	texSubImage2D(...args: unknown[]) {
		const source = args.at(-1);
		glCalls.push({ kind: "texSubImage2D", source });
		if (source instanceof HTMLCanvasElement) {
			uploads.push(drawn);
			sizes.push(source.width);
		}
	},
};

beforeEach(() => {
	requests.length = uploads.length = sizes.length = glCalls.length = 0;
	broken.clear();
	page.setURL("https://hang.test/");
	globalThis.Image = TestImage as unknown as typeof Image;
	Math.random = () => 0;
	HTMLCanvasElement.prototype.getContext = (() => ({
		drawImage(image: TestImage) {
			drawn = new URL(image.src).pathname;
		},
	})) as unknown as typeof HTMLCanvasElement.prototype.getContext;
});

afterEach(() => {
	page.setURL(original);
	globalThis.Image = real.image;
	Math.random = real.random;
	HTMLCanvasElement.prototype.getContext = real.getContext;
});

const settle = () => new Promise<void>((resolve) => setImmediate(resolve));

function tile(url: string) {
	const signals = new Effect();
	const avatar = new Signal<string | undefined>(url);
	const context = new Signal<Pick<GLContext, "gl"> | undefined>({ gl: gl as unknown as WebGL2RenderingContext });
	const visible = new Signal(true);
	let invalidations = 0;
	const broadcast = {
		signals,
		canvas: {
			context,
			visible,
			invalidate() {
				invalidations++;
			},
		},
		size: new Signal(Vector.create(128, 128)),
		source: {
			role: "watch",
			user: { avatar },
			video: {
				frame: new Signal<VideoFrame | undefined>(undefined),
				display: new Signal<{ width: number; height: number } | undefined>(undefined),
				flip: new Signal(false),
			},
		},
	};
	const video = new Video(broadcast as unknown as Broadcast);
	return {
		video,
		avatar,
		context,
		visible,
		frame: broadcast.source.video.frame,
		display: broadcast.source.video.display,
		flip: broadcast.source.video.flip,
		size: broadcast.size,
		invalidations: () => invalidations,
		[Symbol.dispose]: () => signals.close(),
	};
}

test("cached avatars upload immediately and a bad replacement keeps the last good avatar", async () => {
	using room = tile("/avatar/1.svg");
	await settle();
	expect(room.video.avatarSize.peek()?.x).toBe(64);
	expect(uploads).toEqual(["/avatar/1.svg"]);
	broken.add("/avatar/2.svg");
	room.avatar.set("/avatar/2.svg");
	await settle();
	expect(requests).toEqual(["/avatar/1.svg", "/avatar/2.svg", "/avatar/1.svg"]);
	expect(uploads.at(-1)).toBe("/avatar/1.svg");
});

test("when both URLs fail while WebGL is lost, a distinct bundled image reaches the restored texture", async () => {
	using room = tile("/avatar/1.svg");
	await settle();
	const context = room.context.peek();
	room.context.set(undefined);
	await settle();
	broken.add("/avatar/1.svg");
	broken.add("/avatar/2.svg");
	room.avatar.set("/avatar/2.svg");
	await settle();
	expect(requests).toEqual(["/avatar/1.svg", "/avatar/2.svg", "/avatar/1.svg", "/avatar/3.svg"]);
	expect(uploads).toEqual(["/avatar/1.svg"]);
	room.context.set(context);
	await settle();
	expect(uploads).toEqual(["/avatar/1.svg", "/avatar/3.svg"]);
});

test("failure of the bundled fallback ends the load attempts", async () => {
	broken.add("/avatar/1.svg");
	broken.add("/avatar/2.svg");
	using room = tile("/avatar/1.svg");
	await settle();
	expect(requests).toEqual(["/avatar/1.svg", "/avatar/2.svg"]);
	expect(room.video.avatarSize.peek()).toBeUndefined();
});

test("bad displays fall back to the avatar, oversized displays keep their aspect, and a collapsed tile uploads one pixel", async () => {
	using room = tile("/avatar/1.svg");
	await settle();
	for (const invalid of [0, -1, Number.NaN, Number.POSITIVE_INFINITY]) {
		for (const display of [
			{ width: invalid, height: 20 },
			{ width: 20, height: invalid },
		]) {
			room.display.set(display);
			await settle();
			expect(room.video.targetSize.peek()).toEqual(new Vector(256, 256));
		}
	}
	room.display.set({ width: 1e6, height: 5e5 });
	room.size.set(new Vector(0, 0));
	await settle();
	expect(room.video.targetSize.peek()).toEqual(new Vector(1920, 960));
	expect(sizes.at(-1)).toBe(1);
});

test("avatar upload is deferred while opaque video hides it and resumes as video fades out", async () => {
	using room = tile("/avatar/1.svg");
	await settle();
	expect(uploads).toEqual(["/avatar/1.svg"]);
	uploads.length = 0;

	// Activate video and advance past the 300ms fade so frameOpacity === 1.
	room.frame.set({} as VideoFrame);
	await settle();
	room.video.tick(performance.now() + 10_000);
	expect(room.video.frameOpacity).toBe(1);

	// While live video completely occludes the avatar, resizing and avatar URL changes do not upload.
	room.size.set(Vector.create(512, 512));
	room.avatar.set("/avatar/2.svg");
	await settle();
	expect(uploads).toEqual([]);

	// Once video turns off and tick() drops frameOpacity below 1, the deferred avatar uploads immediately
	// without triggering a redundant extra invalidation inside the render frame.
	room.frame.set(undefined);
	await settle();
	const beforeTick = room.invalidations();
	room.video.tick(performance.now() + 50);
	expect(room.video.frameOpacity).toBeLessThan(1);
	expect(uploads).toEqual(["/avatar/2.svg"]);
	expect(sizes.at(-1)).toBe(512);
	expect(room.invalidations()).toBe(beforeTick);
});

test("video frames coalesce until upload(), reuse GPU storage via texSubImage2D, and skip uploads while hidden", async () => {
	class FakeVideoFrame {
		readonly displayWidth: number;
		readonly displayHeight: number;
		constructor(displayWidth: number, displayHeight: number) {
			this.displayWidth = displayWidth;
			this.displayHeight = displayHeight;
		}
	}
	const prevVideoFrame = globalThis.VideoFrame;
	globalThis.VideoFrame = FakeVideoFrame as unknown as typeof VideoFrame;
	try {
		using room = tile("/avatar/1.svg");
		await settle();
		glCalls.length = 0;

		const f1 = new FakeVideoFrame(640, 360) as unknown as VideoFrame;
		const f2 = new FakeVideoFrame(640, 360) as unknown as VideoFrame;
		const f3 = new FakeVideoFrame(640, 360) as unknown as VideoFrame;
		const f4 = new FakeVideoFrame(1280, 720) as unknown as VideoFrame;

		const beforeInvalidations = room.invalidations();
		room.frame.set(f1);
		room.frame.set(f2);
		await settle();
		// Incoming frames never upload outside #render(); they only invalidate the canvas.
		expect(glCalls).toEqual([]);
		expect(room.invalidations()).toBeGreaterThan(beforeInvalidations);

		// First render upload allocates via texImage2D with the latest coalesced frame only.
		room.video.upload();
		expect(glCalls).toEqual([{ kind: "texImage2D", source: f2 }]);

		// Re-rendering without a new frame performs zero texture uploads.
		room.video.upload();
		expect(glCalls).toHaveLength(1);

		// Same-dimension next frame reuses texture storage via texSubImage2D.
		room.frame.set(f3);
		await settle();
		room.video.upload();
		expect(glCalls.at(-1)).toEqual({ kind: "texSubImage2D", source: f3 });

		// Dimension change reallocates via texImage2D, then subsequent same-size frames use texSubImage2D.
		room.frame.set(f4);
		await settle();
		room.video.upload();
		expect(glCalls.at(-1)).toEqual({ kind: "texImage2D", source: f4 });

		// Hidden canvas performs zero uploads, then catches up once visible again.
		const f5 = new FakeVideoFrame(1280, 720) as unknown as VideoFrame;
		room.visible.set(false);
		room.frame.set(f5);
		await settle();
		const countBeforeHidden = glCalls.length;
		room.video.upload();
		expect(glCalls).toHaveLength(countBeforeHidden);
		room.visible.set(true);
		room.video.upload();
		expect(glCalls.at(-1)).toEqual({ kind: "texSubImage2D", source: f5 });

		// Restoring the WebGL context re-uploads the held frame into the fresh texture via texImage2D.
		const ctx = room.context.peek();
		room.context.set(undefined);
		await settle();
		room.context.set(ctx);
		await settle();
		glCalls.length = 0;
		room.video.upload();
		expect(glCalls).toEqual([{ kind: "texImage2D", source: f5 }]);
	} finally {
		globalThis.VideoFrame = prevVideoFrame;
	}
});
