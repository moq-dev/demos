import { afterEach, beforeEach, expect, test } from "bun:test";
import * as Clock from "@moq/clock";
import { Manual } from "@moq/clock/test";
import type { Source } from "@moq/publish";
import { Signal } from "@moq/signals";
import { render } from "@solidjs/web";
import { flush } from "solid-js";
import { Prejoin } from "./prejoin";
import type { Local } from "./room/local";

class FakeContext {
	sample = 128;
}

class FakeNode {
	readonly context: FakeContext;
	constructor(context: FakeContext) {
		this.context = context;
	}
	connect() {}
	disconnect() {}
	getByteTimeDomainData(data: Uint8Array) {
		data.fill(this.context.sample);
	}
}

let clock: Manual;
let installed: Clock.Installed;
let dispose: (() => void) | undefined;
let prevAnalyser: unknown;
let prevRaf: typeof globalThis.requestAnimationFrame;
let prevCancelRaf: typeof globalThis.cancelAnimationFrame;
let rafCallbacks: Map<number, FrameRequestCallback>;
let nextRafId: number;
let rafCalls: number;
let visibility: DocumentVisibilityState;

function runRafFrame(now = 16) {
	const pending = [...rafCallbacks.entries()];
	rafCallbacks.clear();
	for (const [, cb] of pending) cb(now);
}

function setVisibility(state: DocumentVisibilityState) {
	visibility = state;
	document.dispatchEvent(new Event("visibilitychange"));
}

function makeCapture() {
	return {
		out: {
			state: new Signal<Source.State>({ kind: "off" }),
			source: new Signal<Source.Media | undefined>(undefined),
		},
		device: {
			out: {
				available: new Signal<MediaDeviceInfo[] | undefined>(undefined),
				requested: new Signal<string | undefined>(undefined),
				active: new Signal<string | undefined>(undefined),
			},
			preferred: new Signal<string | undefined>(undefined),
			requestPermission() {},
		},
		retry() {},
	};
}

function makeLocal(root: Signal<AudioNode | undefined>) {
	return {
		microphone: makeCapture(),
		microphoneMuted: new Signal(false),
		webcam: makeCapture(),
		cameraMuted: new Signal(false),
		screen: makeCapture(),
		camera: { role: "publish" as const, audio: { root, level: new Signal(0) } },
		core: {
			screen: { enabled: new Signal(false) },
			microphone: { enabled: new Signal(true) },
			camera: { enabled: new Signal(false) },
		},
	};
}

beforeEach(() => {
	clock = new Manual();
	installed = clock.install();
	prevAnalyser = (globalThis as Record<string, unknown>).AnalyserNode;
	prevRaf = globalThis.requestAnimationFrame;
	prevCancelRaf = globalThis.cancelAnimationFrame;
	rafCallbacks = new Map();
	nextRafId = 1;
	rafCalls = 0;
	visibility = "visible";

	Object.assign(globalThis, {
		AnalyserNode: FakeNode,
		requestAnimationFrame: (cb: FrameRequestCallback) => {
			rafCalls++;
			const id = nextRafId++;
			rafCallbacks.set(id, cb);
			return id;
		},
		cancelAnimationFrame: (id: number) => {
			rafCallbacks.delete(id);
		},
	});
	Object.defineProperty(document, "visibilityState", {
		configurable: true,
		get: () => visibility,
	});
});

afterEach(() => {
	dispose?.();
	dispose = undefined;
	document.body.replaceChildren();
	installed.close();
	Object.assign(globalThis, {
		AnalyserNode: prevAnalyser,
		requestAnimationFrame: prevRaf,
		cancelAnimationFrame: prevCancelRaf,
	});
	Reflect.deleteProperty(document, "visibilityState");
});

const settle = async (millis = 0) => {
	await clock.advance(Clock.Duration.millis(millis));
	flush();
};

test("prejoin parks its meter off rAF during silence, wakes on speech, and stops when hidden or OS-muted", async () => {
	const context = new FakeContext();
	const root = new Signal<AudioNode | undefined>(new FakeNode(context) as unknown as AudioNode);
	const local = makeLocal(root);
	dispose = render(
		() => <Prejoin room="test" local={local as unknown as Local} pending={false} join={() => {}} />,
		document.body,
	);
	await settle();

	// Initial rAF samples silence and parks onto the idle poll timer instead of re-queueing rAF.
	expect(rafCallbacks.size).toBe(1);
	runRafFrame();
	await settle();
	expect(local.camera.audio.level.peek()).toBe(0);
	expect(rafCallbacks.size).toBe(0);
	const rafAfterPark = rafCalls;

	// Remaining silent for a full second schedules zero rAF frames.
	await settle(1000);
	expect(rafCalls).toBe(rafAfterPark);
	expect(rafCallbacks.size).toBe(0);

	// Speaking wakes smooth rAF at the next idle probe.
	context.sample = 220;
	await settle(150);
	expect(local.camera.audio.level.peek()).toBeGreaterThan(0);
	expect(rafCallbacks.size).toBe(1);

	// While speaking, rAF continues frame by frame.
	runRafFrame();
	await settle();
	expect(rafCallbacks.size).toBe(1);

	// Going silent decays back to 0 and parks off rAF again.
	context.sample = 128;
	for (let i = 0; i < 40 && rafCallbacks.size > 0; i++) {
		runRafFrame();
		await settle();
	}
	expect(local.camera.audio.level.peek()).toBe(0);
	expect(rafCallbacks.size).toBe(0);

	// Hidden tab and OS mute both stop polling completely and clear level.
	context.sample = 220;
	await settle(150);
	expect(local.camera.audio.level.peek()).toBeGreaterThan(0);
	setVisibility("hidden");
	await settle();
	expect(local.camera.audio.level.peek()).toBe(0);
	expect(rafCallbacks.size).toBe(0);
	const rafWhileHidden = rafCalls;
	await settle(1000);
	expect(rafCalls).toBe(rafWhileHidden);

	setVisibility("visible");
	await settle();
	expect(rafCallbacks.size).toBe(1);
	runRafFrame();
	await settle();
	expect(local.camera.audio.level.peek()).toBeGreaterThan(0);

	local.microphoneMuted.set(true);
	await settle();
	expect(local.camera.audio.level.peek()).toBe(0);
	expect(rafCallbacks.size).toBe(0);
});
