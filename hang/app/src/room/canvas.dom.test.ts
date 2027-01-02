import { afterEach, expect, spyOn, test } from "bun:test";
import { yieldNow } from "@moq/clock";
import Settings from "../settings";
import { Canvas } from "./canvas";
import { Bounds, Vector } from "./geometry";
import { Camera } from "./gl/camera";
import { Shader } from "./gl/shader";
import { Space } from "./space";

let canvas: Canvas | undefined;
afterEach(() => {
	canvas?.close();
	canvas = undefined;
});

// A WebGL2 context that accepts every call and draws nothing.
const gl = new Proxy({} as WebGL2RenderingContext, {
	get: (_, name) => (name === "getAttribLocation" ? () => 0 : name === "getExtension" ? () => null : () => ({})),
});

test("an empty room redraws once per layout change without starting a scene", async () => {
	const element = document.createElement("canvas");
	element.getContext = (() => gl) as unknown as typeof element.getContext;
	canvas = new Canvas(element);
	const context = canvas.context.peek();
	if (!context) throw new Error("missing WebGL context");
	const initial = Settings.layout.peek();
	Settings.layout.set("spatial");
	canvas.visible.set(true);
	await yieldNow();
	using clear = spyOn(context, "clear");
	try {
		Settings.layout.set("grid");
		await yieldNow();
		Settings.layout.set("spatial");
		await yieldNow();
		expect(clear.mock.calls).toEqual([[false], [true]]);
		expect(canvas.scene.peek()).toBeUndefined();
	} finally {
		Settings.layout.set(initial);
	}
});

test("a lost context reports the outage until one is restored, even after a restore that failed", async () => {
	const element = document.createElement("canvas");
	let available: WebGL2RenderingContext | null = gl;
	element.getContext = (() => available) as typeof element.getContext;
	const event = async (name: string) => {
		element.dispatchEvent(new Event(name, { cancelable: true }));
		await yieldNow();
	};

	canvas = new Canvas(element);
	expect(canvas.supported).toBe(true);
	expect(canvas.outage.peek()).toBeUndefined();

	await event("webglcontextlost");
	expect(canvas.outage.peek()).toBe("lost");
	expect(canvas.context.peek()).toBeUndefined();

	available = null;
	const logged = spyOn(console, "error").mockImplementation(() => {});
	try {
		await event("webglcontextrestored");
		expect(logged).toHaveBeenCalledTimes(1);
		expect(canvas.outage.peek()).toBe("failed");
		expect(canvas.context.peek()).toBeUndefined();

		// A restored context can still fail to allocate the background shader.
		available = new Proxy(gl, {
			get: (target, key) => (key === "createProgram" ? () => null : Reflect.get(target, key)),
		});
		await event("webglcontextrestored");
		expect(logged).toHaveBeenCalledTimes(2);
	} finally {
		logged.mockRestore();
	}
	expect(canvas.outage.peek()).toBe("failed");
	expect(canvas.context.peek()).toBeUndefined();

	available = gl;
	await event("webglcontextrestored");
	expect(canvas.outage.peek()).toBeUndefined();
	expect(canvas.context.peek()).toBeDefined();
});

test("canvas rect is cached across relative/page reads and DPR changes reuse last observed size", async () => {
	const previous = Settings.render.scale.peek();
	const observer = globalThis.ResizeObserver;
	let disconnects = 0;
	let observes = 0;
	const callbacks = new Map<Element, ResizeObserverCallback>();
	globalThis.ResizeObserver = class {
		readonly callback: ResizeObserverCallback;
		constructor(callback: ResizeObserverCallback) {
			this.callback = callback;
		}
		observe(el: Element) {
			observes++;
			callbacks.set(el, this.callback);
		}
		unobserve() {}
		disconnect() {
			disconnects++;
		}
	};

	const element = document.createElement("canvas");
	element.getContext = (() => gl) as unknown as typeof element.getContext;
	let rect = new DOMRect(10, 20, 400, 200);
	let reads = 0;
	element.getBoundingClientRect = () => {
		reads++;
		return rect;
	};
	Settings.render.scale.set(1);
	canvas = new Canvas(element);
	try {
		const entry = { contentBoxSize: [{ inlineSize: 400, blockSize: 200 }] } as unknown as ResizeObserverEntry;
		callbacks.get(element)?.([entry], {} as ResizeObserver);
		await yieldNow();
		const readsAfterResize = reads;

		const bounds = new Bounds(new Vector(20, 10), new Vector(80, 40));
		for (let i = 0; i < 50; i++) {
			expect(canvas.relative(210, 120)).toEqual(new Vector(200, 100));
			expect(canvas.page(bounds)).toEqual(new DOMRect(30, 30, 80, 40));
		}
		expect(reads).toBe(readsAfterResize);

		// Scrolling refreshes the cached rect without needing a ResizeObserver tick.
		rect = new DOMRect(10, -30, 400, 200);
		window.dispatchEvent(new Event("scroll"));
		expect(canvas.page(bounds).top).toBe(-20);
		expect(reads).toBe(readsAfterResize + 1);

		// Changing DPR resizes from stored (inlineSize, blockSize) without disconnecting ResizeObserver.
		const observesBefore = observes;
		const disconnectsBefore = disconnects;
		Settings.render.scale.set(2);
		await yieldNow();
		expect(element.width).toBe(800);
		expect(element.height).toBe(400);
		expect(observes).toBe(observesBefore);
		expect(disconnects).toBe(disconnectsBefore);
	} finally {
		globalThis.ResizeObserver = observer;
		Settings.render.scale.set(previous);
	}
});

test("the default backing store initializes the projection, and a DPR-only resize remeasures the room", async () => {
	const previous = Settings.render.scale.peek();
	const observer = globalThis.ResizeObserver;
	const callbacks = new Map<Element, ResizeObserverCallback>();
	globalThis.ResizeObserver = class {
		readonly callback: ResizeObserverCallback;
		constructor(callback: ResizeObserverCallback) {
			this.callback = callback;
		}
		observe(el: Element) {
			callbacks.set(el, this.callback);
		}
		unobserve() {}
		disconnect() {}
	};
	const element = document.createElement("canvas");
	element.width = 300;
	element.height = 150;
	element.getContext = (() => gl) as unknown as typeof element.getContext;
	let rect = new DOMRect(10, 20, 300, 150);
	element.getBoundingClientRect = () => rect;
	Settings.render.scale.set(1);
	canvas = new Canvas(element);
	const space = new Space(canvas);
	const stage = document.createElement("div");
	const toolbar = document.createElement("div");
	stage.getBoundingClientRect = () => new DOMRect(10, 40, 300, 100);
	toolbar.getBoundingClientRect = () => new DOMRect(10, 140, 300, 30);
	const stop = space.measure(stage, toolbar);
	const resize = async (width: number, height: number) => {
		const entry = { contentBoxSize: [{ inlineSize: width, blockSize: height }] } as unknown as ResizeObserverEntry;
		callbacks.get(element)?.([entry], {} as ResizeObserver);
		await yieldNow();
	};
	try {
		const bounds = new Bounds(new Vector(10, 15), new Vector(20, 30));
		expect(canvas.relative(45, 60)).toEqual(new Vector(0, 0));
		expect(canvas.page(bounds).width).toBe(0);
		await resize(300, 150);
		expect(canvas.viewport.peek()).toEqual(new Vector(300, 150));
		expect(canvas.camera.projection[0]).toBeCloseTo(2 / 300);
		expect(canvas.camera.projection[5]).toBeCloseTo(-2 / 150);
		expect(space.area.peek()).toEqual(new Bounds(new Vector(0, 20), new Vector(300, 100)));
		Settings.render.scale.set(2);
		await resize(150, 75);
		expect(canvas.viewport.peek()).toEqual(new Vector(150, 75));
		expect(canvas.camera.projection[0]).toBeCloseTo(2 / 150);
		expect(space.area.peek()).toEqual(new Bounds(new Vector(0, 10), new Vector(150, 50)));
		const area = space.area.peek();
		if (!area) throw new Error("missing room area");
		expect(canvas.page(area).bottom).toBe(140);
		toolbar.getBoundingClientRect = () => new DOMRect(10, 120, 300, 50);
		callbacks.get(toolbar)?.([], {} as ResizeObserver);
		expect(space.area.peek()?.size.y).toBe(40);
		stage.getBoundingClientRect = () => new DOMRect(10, 145, 300, 0);
		callbacks.get(stage)?.([], {} as ResizeObserver);
		const collapsed = space.area.peek();
		if (!collapsed) throw new Error("lost toolbar clearance");
		expect(canvas.page(collapsed).bottom).toBe(120);
		expect(collapsed.size.y).toBe(0);
		rect = new DOMRect(10, 20, 0, 0);
		window.dispatchEvent(new Event("resize"));
		expect(canvas.relative(45, 60)).toEqual(new Vector(0, 0));
		expect(canvas.page(bounds).height).toBe(0);
	} finally {
		stop();
		space.close();
		globalThis.ResizeObserver = observer;
		Settings.render.scale.set(previous);
	}
});

test("a higher tile projects nearer, with the video in front of every ring and border", () => {
	const camera = new Camera();
	camera.updateOrtho(new Vector(300, 150));
	const depth = (z: number, offset = 0) => camera.projection[10] * (camera.zToDepth(z, 100) + offset);
	expect(depth(100)).toBeLessThan(depth(1));
	expect(depth(1)).toBeLessThan(depth(100, -0.02));
	expect(depth(1, -0.02)).toBeLessThan(depth(100, -0.04));
	expect(Number.isFinite(camera.zToDepth(0, 0))).toBe(true);
});

test("a failed fragment, program or link frees all shaders and any allocated program", () => {
	for (const fail of ["fragment", "program", "link"]) {
		const shaders = new Set();
		const programs = new Set();
		const context = {
			createShader: () => {
				const shader = {};
				shaders.add(shader);
				return shader;
			},
			shaderSource() {},
			compileShader() {},
			getShaderParameter: () => fail !== "fragment" || shaders.size === 1,
			getShaderInfoLog: () => fail,
			deleteShader: (shader: unknown) => shaders.delete(shader),
			createProgram: () => {
				if (fail === "program") return null;
				const program = {};
				programs.add(program);
				return program;
			},
			attachShader() {},
			linkProgram() {},
			getProgramParameter: () => false,
			getProgramInfoLog: () => fail,
			deleteProgram: (program: unknown) => programs.delete(program),
		} as unknown as WebGL2RenderingContext;
		expect(() => new Shader(context, "vertex", "fragment")).toThrow();
		expect(shaders.size).toBe(0);
		expect(programs.size).toBe(0);
	}
});

test("failure in the last tile renderer releases the whole partially built scene", async () => {
	const element = document.createElement("canvas");
	let programs = 0;
	let vaos = 0;
	const api = new Proxy(gl, {
		get: (target, key) => {
			switch (key) {
				case "createProgram":
					return () => ({ id: ++programs });
				case "deleteProgram":
					return () => programs--;
				case "createVertexArray":
					return () => ({ id: ++vaos });
				case "deleteVertexArray":
					return () => vaos--;
				case "getUniformLocation":
					return (_: unknown, name: string) => (name === "u_frameOpacity" ? null : {});
				default:
					return Reflect.get(target, key);
			}
		},
	});
	element.getContext = (() => api) as unknown as typeof element.getContext;
	canvas = new Canvas(element);
	await yieldNow();
	const logged = spyOn(console, "error").mockImplementation(() => {});
	const space = new Space(canvas);
	try {
		await yieldNow();
		expect(canvas.outage.peek()).toBe("failed");
		expect(programs).toBe(0);
		expect(vaos).toBe(0);
	} finally {
		space.close();
		logged.mockRestore();
	}
});

test("GLContext disables hardware MSAA and Canvas parks rAF when static in grid/speaker until invalidated", async () => {
	const element = document.createElement("canvas");
	let requestedAttrs: WebGLContextAttributes | undefined;
	element.getContext = ((_type: string, attrs?: WebGLContextAttributes) => {
		requestedAttrs = attrs;
		return gl;
	}) as unknown as typeof element.getContext;

	const realRaf = globalThis.requestAnimationFrame;
	const realCancel = globalThis.cancelAnimationFrame;
	const queued = new Map<number, FrameRequestCallback>();
	let nextId = 1;
	globalThis.requestAnimationFrame = (cb) => {
		const id = nextId++;
		queued.set(id, cb);
		return id;
	};
	globalThis.cancelAnimationFrame = (id) => {
		queued.delete(id);
	};

	const initialLayout = Settings.layout.peek();
	try {
		Settings.layout.set("grid");
		canvas = new Canvas(element);
		expect(requestedAttrs?.antialias).toBe(false);

		let keepAnimating = false;
		let draws = 0;
		canvas.visible.set(true);
		canvas.scene.set(() => {
			draws++;
			return keepAnimating;
		});
		await yieldNow();

		// Initial draw is scheduled once.
		expect(queued.size).toBe(1);
		const flush = () => {
			const entries = [...queued.entries()];
			queued.clear();
			for (const [, cb] of entries) cb(1000);
		};

		// Static grid scene draws once and parks rAF (0 pending callbacks).
		flush();
		expect(draws).toBe(1);
		expect(queued.size).toBe(0);

		// Multiple invalidations coalesce into a single rAF, draw once, and re-park.
		canvas.invalidate();
		canvas.invalidate();
		canvas.invalidate();
		expect(queued.size).toBe(1);
		flush();
		expect(draws).toBe(2);
		expect(queued.size).toBe(0);

		// Active transition (scene returns true) keeps rAF running until it settles.
		keepAnimating = true;
		canvas.invalidate();
		flush();
		expect(draws).toBe(3);
		expect(queued.size).toBe(1);
		keepAnimating = false;
		flush();
		expect(draws).toBe(4);
		expect(queued.size).toBe(0);

		// Spatial layout keeps rAF running for the animated background, even after a transient draw error.
		Settings.layout.set("spatial");
		await yieldNow();
		expect(queued.size).toBe(1);
		flush();
		expect(queued.size).toBe(1);

		const logged = spyOn(console, "error").mockImplementation(() => {});
		try {
			canvas.scene.set(() => {
				throw new Error("transient");
			});
			await yieldNow();
			flush();
			expect(logged).toHaveBeenCalledTimes(1);
			expect(queued.size).toBe(1);
		} finally {
			logged.mockRestore();
		}

		canvas.scene.set(() => {
			draws++;
			return keepAnimating;
		});
		Settings.layout.set("grid");
		await yieldNow();
		flush();
		expect(queued.size).toBe(0);

		// Hiding cancels any queued rAF.
		canvas.invalidate();
		expect(queued.size).toBe(1);
		canvas.visible.set(false);
		await yieldNow();
		expect(queued.size).toBe(0);
	} finally {
		Settings.layout.set(initialLayout);
		globalThis.requestAnimationFrame = realRaf;
		globalThis.cancelAnimationFrame = realCancel;
	}
});
