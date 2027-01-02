import { expect, test } from "bun:test";
import { Signal } from "@moq/signals";
import { Audio, detach, meterLevel, ringVisible } from "./audio";
import type { BroadcastSource } from "./broadcast";

// A source node whose `disconnect` records the target and optionally throws.
function source(error?: unknown) {
	const calls: AudioNode[] = [];
	const node = {
		disconnect(target: AudioNode) {
			calls.push(target);
			if (error) throw error;
		},
	} as unknown as AudioNode;
	return { node, calls };
}

const analyser = {} as AudioNode;

test("detach disconnects only the analyser's edge", () => {
	const { node, calls } = source();
	detach(node, analyser);
	expect(calls).toEqual([analyser]);
});

test("detach treats an already-removed edge as detached", () => {
	const { node } = source(new DOMException("not connected", "InvalidAccessError"));
	expect(() => detach(node, analyser)).not.toThrow();
});

test("detach rethrows other failures", () => {
	const failure = new DOMException("closed", "InvalidStateError");
	expect(() => detach(source(failure).node, analyser)).toThrow(failure);
	const other = new Error("boom");
	expect(() => detach(source(other).node, analyser)).toThrow(other);
});

// Signals settle on microtasks, all of which run before the next task.
const settle = () => new Promise<void>((resolve) => setImmediate(resolve));

// A context whose analysers all read `sample`, a byte where 128 is silence.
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

test("our level and ring follow the microphone, and fall silent with it", async () => {
	Object.assign(globalThis, { AnalyserNode: FakeNode });
	const microphone = new FakeContext();
	const root = new Signal<AudioNode | undefined>(new FakeNode(microphone) as unknown as AudioNode);
	const level = new Signal(0);
	const audio = new Audio({ role: "publish", audio: { root, level } } as unknown as BroadcastSource);
	await settle();

	audio.tick();
	expect(audio.volume).toBe(0);
	expect(level.peek()).toBe(0);

	microphone.sample = 255;
	audio.tick();
	const spoken = audio.volume;
	expect(spoken).toBeCloseTo((0.3 * 127) / 128);
	expect(meterLevel(spoken)).toBe(1);
	expect(level.peek()).toBe(1);
	expect(meterLevel(0.01)).toBeCloseTo(0.04);
	microphone.sample = 0;
	for (let i = 0; i < 100; i++) audio.tick();
	expect(audio.volume).toBeCloseTo(1);
	expect(audio.volume).toBeLessThanOrEqual(1);
	expect(level.peek()).toBe(1);

	root.set(undefined);
	await settle();
	expect(level.peek()).toBe(0);
	audio.tick();
	expect(level.peek()).toBe(0);
	expect(audio.volume).toBeCloseTo(0.7);
	// Without an analyser, decay snaps to exact 0 below 0.001 instead of running into denormals.
	for (let i = 0; i < 25; i++) audio.tick();
	expect(audio.volume).toBe(0);
	audio.close();
});

test("level quantizes to 1% meter steps and suppresses redundant notifications", async () => {
	Object.assign(globalThis, { AnalyserNode: FakeNode });
	const microphone = new FakeContext();
	const root = new Signal<AudioNode | undefined>(new FakeNode(microphone) as unknown as AudioNode);
	const level = new Signal(0);
	const seen: number[] = [];
	const unsub = level.subscribe((value) => seen.push(value));
	const audio = new Audio({ role: "publish", audio: { root, level } } as unknown as BroadcastSource);
	try {
		await settle();

		// Silence stays at 0 with zero notifications.
		for (let i = 0; i < 10; i++) {
			audio.tick();
			await settle();
		}
		expect(seen).toEqual([]);

		// Loud speech above meter saturation (volume >= 0.25) emits 1 once, not on every tick.
		for (const sample of [255, 220, 240, 200, 255]) {
			microphone.sample = sample;
			audio.tick();
			await settle();
		}
		expect(seen).toEqual([1]);

		// Returning to silence decays smoothly to 0 in quantized 0.01 steps, then stops notifying.
		microphone.sample = 128;
		for (let i = 0; i < 50; i++) {
			audio.tick();
			await settle();
		}
		expect(audio.volume).toBe(0);
		expect(level.peek()).toBe(0);
		expect(seen.at(-1)).toBe(0);
		for (const value of seen) {
			expect(Math.round(value * 100)).toBeCloseTo(value * 100, 10);
		}
		const countAtSilence = seen.length;
		for (let i = 0; i < 20; i++) {
			audio.tick();
			await settle();
		}
		expect(seen.length).toBe(countAtSilence);
	} finally {
		unsub();
		audio.close();
	}
});

test("ringVisible rejects silent and fully-clipped thumbnail rings while keeping audible ones", () => {
	expect(ringVisible(0, 1, 12)).toBe(false);
	expect(ringVisible(0.5, 0, 12)).toBe(false);
	// A 3px thumbnail border with 0.01 RMS noise has opacity 0.4, but audio.frag clips everything inside 2px.
	expect(ringVisible(0.01, 1, 3)).toBe(false);
	// The same thumbnail with loud speech expands past the 2px inner cutoff.
	expect(ringVisible(0.25, 1, 3)).toBe(true);
	// A normal 7px border with 0.01 RMS reaches past 2px and remains visible.
	expect(ringVisible(0.01, 1, 7)).toBe(true);
});
