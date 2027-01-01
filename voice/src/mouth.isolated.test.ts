import { describe, expect, test } from "bun:test";
import { existsSync } from "node:fs";
import { Duration } from "@moq/clock";
import { Manual } from "@moq/clock/test";
import { centroid, follow, level, pick, SHAPES } from "./mouth";

describe("pick", () => {
	test("rests when quiet, whatever the width", () => {
		expect(pick(0, 0.8)).toBe("rest");
		expect(pick(0.05, 1.2)).toBe("rest");
	});

	test("opens a little: round when darker than usual, else a slit", () => {
		expect(pick(0.2, 0.8)).toBe("small-o");
		expect(pick(0.2, 1)).toBe("slit");
	});

	test("opens wide: round when darker than usual, else a D", () => {
		expect(pick(0.8, 0.8)).toBe("big-o");
		expect(pick(0.8, 1)).toBe("big-d");
	});
});

describe("follow", () => {
	test("opens faster than it closes", () => {
		const opened = follow(0, 1, 1000 / 60);
		const closed = 1 - follow(1, 0, 1000 / 60);
		expect(opened).toBeGreaterThan(closed);
	});

	test("lands in the same place at any frame rate", () => {
		let fast = 0;
		for (let i = 0; i < 4; i++) fast = follow(fast, 1, 1000 / 120);
		const slow = follow(follow(0, 1, 1000 / 60), 1, 1000 / 60);
		expect(fast).toBeCloseTo(slow, 6);
	});
});

describe("level", () => {
	test("is zero for silence and one for a loud tone", () => {
		expect(level(new Float32Array(1024))).toBe(0);
		const tone = Float32Array.from({ length: 1024 }, (_, i) => 0.5 * Math.sin(i / 4));
		expect(level(tone)).toBe(1);
	});
});

describe("centroid", () => {
	// 46.875 Hz bins: a 48 kHz context with a 1024-point FFT.
	const BIN = 46.875;
	const spectrum = (loud: (i: number) => boolean, floor: number) =>
		Float32Array.from({ length: 512 }, (_, i) => (loud(i) ? -20 : floor));

	test("finds a lone peak", () => {
		expect(
			centroid(
				spectrum((i) => i === 10, Number.NEGATIVE_INFINITY),
				BIN,
			),
		).toBeCloseTo(10 * BIN);
	});

	test("is not dragged bright by a quiet floor", () => {
		// Byte data would weigh this -80 dB floor at a quarter of the peak and land mid-band.
		expect(
			centroid(
				spectrum((i) => i < 12, -80),
				BIN,
			),
		).toBeLessThan(20 * BIN);
	});

	test("is zero for silence", () => {
		expect(
			centroid(
				spectrum(() => false, Number.NEGATIVE_INFINITY),
				BIN,
			),
		).toBe(0);
	});
});

test("every shape has a mouth file", () => {
	for (const shape of SHAPES) {
		expect(existsSync(new URL(`../public/voice/mouth/${shape}.svg`, import.meta.url))).toBe(true);
	}
});

test("the homepage cat embeds the five drawings and rests with reduced motion", async () => {
	await import("../../shared/test/test-dom.ts");
	await import("./cat.ts");
	document.documentElement.classList.add("still");
	const cat = document.createElement("moq-cat");
	cat.setAttribute("babble", "");
	cat.className = "logo";
	document.body.append(cat);
	try {
		expect(cat.className).toBe("logo");
		const root = cat.shadowRoot;
		if (!root) throw new Error("missing shadow root");
		expect(root.querySelectorAll("svg")).toHaveLength(1);
		expect(root.querySelector("image, title")).toBeNull();
		const groups = [...root.querySelectorAll("g[data-mouth]")];
		expect(groups.map((group) => group.getAttribute("data-mouth"))).toEqual([...SHAPES]);
		const visible = groups.filter((group) => group.getAttribute("visibility") === "visible");
		expect(visible.map((group) => group.getAttribute("data-mouth"))).toEqual(["rest"]);
	} finally {
		cat.remove();
		document.documentElement.classList.remove("still");
	}
	expect(cat.shadowRoot?.querySelector("svg")).toBeNull();
});

test("multiple cats in one tree resolve every SVG reference within its own mouth", async () => {
	await import("../../shared/test/test-dom.ts");
	const { mountCat } = await import("./cat.ts");
	const parent = document.createElement("div");
	const first = mountCat(parent);
	const second = mountCat(parent);
	try {
		const ids = [...parent.querySelectorAll("[id]")].map((node) => node.id);
		expect(ids.length).toBeGreaterThan(0);
		expect(new Set(ids).size).toBe(ids.length);
		for (const group of parent.querySelectorAll("g[data-mouth]")) {
			expect(group.getAttribute("transform")).toBe("translate(108 265)");
			expect(group.querySelector("path")).not.toBeNull();
			for (const [, id] of group.innerHTML.matchAll(/(?:href="#|url\(#)([\w-]+)/g)) {
				expect(group.querySelector(`#${id}`)).not.toBeNull();
			}
		}
	} finally {
		first();
		second();
	}
});

test("a player that disconnected its audio graph first leaves the cat at rest", async () => {
	await import("../../shared/test/test-dom.ts");
	const { stubGlobals } = await import("../../shared/test/test.ts");
	const { Signal } = await import("@moq/signals");
	const { mountCat } = await import("./cat");
	let frame: FrameRequestCallback | undefined;
	const connected = Promise.withResolvers<void>();
	const disconnected = Promise.withResolvers<void>();
	const voice = new Signal<AudioNode | undefined>({
		connect() {
			connected.resolve();
		},
		disconnect() {
			disconnected.resolve();
			throw new DOMException("already detached", "InvalidAccessError");
		},
	} as unknown as AudioNode);
	using _globals = stubGlobals({
		requestAnimationFrame(next: FrameRequestCallback) {
			frame = next;
			return 1;
		},
		cancelAnimationFrame() {},
		AnalyserNode: class {
			fftSize = 1024;
			frequencyBinCount = 512;
			context = { sampleRate: 48_000 };
			getFloatTimeDomainData(samples: Float32Array) {
				samples.fill(1);
			}
			getFloatFrequencyData(bins: Float32Array) {
				bins.fill(-40);
			}
		},
	});
	const container = document.createElement("div");
	const dispose = mountCat(container, { voice });
	const mouth = () => container.querySelector("g[visibility=visible]")?.getAttribute("data-mouth");
	try {
		await connected.promise;
		expect(mouth()).toBe("rest");
		const now = performance.now();
		frame?.(now);
		frame?.(now + 1000);
		expect(mouth()).toBe("big-d");
		voice.set(undefined);
		await disconnected.promise;
		frame?.(now + 2000);
		expect(mouth()).toBe("rest");
	} finally {
		dispose();
	}
});

/** Every frame the cat schedules, run by hand, with a switchable OS motion setting and a loud voice. */
async function loopRig() {
	const { hideTab } = await import("../../shared/test/test-dom.ts");
	const { stubGlobals } = await import("../../shared/test/test.ts");
	const { Signal } = await import("@moq/signals");
	const { mountCat } = await import("./cat.ts");
	const manual = new Manual();
	const installed = manual.install();
	const pending = new Map<number, FrameRequestCallback>();
	let scheduled = 0;
	let now = 1000;
	const reduce = Object.assign(new EventTarget(), { matches: false });
	const globals = stubGlobals({
		requestAnimationFrame(next: FrameRequestCallback) {
			pending.set(++scheduled, next);
			return scheduled;
		},
		cancelAnimationFrame(id: number) {
			pending.delete(id);
		},
		matchMedia: () => reduce,
		AnalyserNode: class {
			fftSize = 1024;
			frequencyBinCount = 512;
			context = { sampleRate: 48_000 };
			getFloatTimeDomainData(samples: Float32Array) {
				samples.fill(1);
			}
			getFloatFrequencyData(bins: Float32Array) {
				bins.fill(-40);
			}
		},
	});
	const root = document.documentElement;
	const container = document.createElement("div");
	const voice = new Signal<AudioNode | undefined>(undefined);
	const disposers: (() => void)[] = [];
	return {
		pending,
		advance: (ms: number) => manual.advance(Duration.millis(ms)),
		reduce,
		voice,
		container,
		hideTab,
		node: { connect() {}, disconnect() {} } as unknown as AudioNode,
		scheduled: () => scheduled,
		mount(babble = false) {
			const dispose = mountCat(container, { voice, babble });
			disposers.push(dispose);
			return dispose;
		},
		/** Run the pending frame `ms` after the last one. */
		step(ms = 100) {
			now += ms;
			const frames = [...pending.values()];
			pending.clear();
			for (const frame of frames) frame(now);
		},
		still(on: boolean) {
			root.classList.toggle("still", on);
			document.dispatchEvent(new Event("motion"));
		},
		/** Let signal effects run. */
		settle: () => new Promise((resolve) => setTimeout(resolve, 0)),
		mouth: () => container.querySelector("g[visibility=visible]")?.getAttribute("data-mouth"),
		blinking: () => container.querySelector("svg > g")?.hasAttribute("transform"),
		[Symbol.dispose]() {
			for (const dispose of disposers) dispose();
			root.classList.remove("still");
			hideTab(false);
			globals[Symbol.dispose]();
			installed.close();
		},
	};
}

test("a cat mounted paused schedules nothing until motion resumes", async () => {
	using rig = await loopRig();
	rig.still(true);
	rig.mount(true);
	await rig.settle();
	expect(rig.scheduled()).toBe(0);
	rig.still(false);
	expect(rig.pending.size).toBe(1);
	rig.still(false);
	rig.still(false);
	expect(rig.pending.size).toBe(1);
	expect(rig.scheduled()).toBe(1);
});

test("pausing cancels the pending frame, shuts the mouth, and opens the eyes", async () => {
	using rig = await loopRig();
	rig.mount(true);
	// The first phrase starts with a breath of at most 2.2 s, and the first blink is at 2.5 s.
	rig.step();
	for (let i = 0; i < 24; i++) rig.step();
	rig.step();
	await rig.advance(2500);
	expect(rig.blinking()).toBe(true);
	for (let i = 0; i < 100 && rig.mouth() === "rest"; i++) rig.step();
	expect(rig.mouth()).not.toBe("rest");
	rig.still(true);
	expect(rig.pending.size).toBe(0);
	expect(rig.mouth()).toBe("rest");
	expect(rig.blinking()).toBe(false);

	// The pause does not count toward the next blink.
	rig.still(false);
	rig.step(60_000);
	expect(rig.blinking()).toBe(false);
	await rig.advance(2500);
	expect(rig.blinking()).toBe(true);
	rig.still(true);
	expect(rig.blinking()).toBe(false);
});

test("the OS reduced-motion setting stops and restarts the loop", async () => {
	using rig = await loopRig();
	rig.mount(true);
	for (const matches of [true, false]) {
		rig.reduce.matches = matches;
		rig.reduce.dispatchEvent(new Event("change"));
		expect(rig.pending.size).toBe(matches ? 0 : 1);
	}
});

test("a paused cat lip-syncs to a voice, then settles and stops", async () => {
	using rig = await loopRig();
	rig.still(true);
	rig.mount();
	rig.voice.set(rig.node);
	await rig.settle();
	expect(rig.pending.size).toBe(1);
	rig.step();
	rig.step();
	expect(rig.mouth()).toBe("big-d");

	rig.voice.set(undefined);
	await rig.settle();
	expect(rig.pending.size).toBe(1);
	let frames = 0;
	while (rig.pending.size && frames < 60) {
		rig.step(1000 / 60);
		frames++;
	}
	expect(frames).toBeGreaterThan(1);
	expect(frames).toBeLessThan(60);
	expect(rig.mouth()).toBe("rest");
});

test("a hidden tab stops the loop, voice or not, and showing it resumes without a jump", async () => {
	using rig = await loopRig();
	rig.mount();
	rig.voice.set(rig.node);
	await rig.settle();
	rig.step();
	rig.hideTab(true);
	expect(rig.pending.size).toBe(0);
	rig.hideTab(false);
	expect(rig.pending.size).toBe(1);
	rig.step(60_000);
	expect(rig.mouth()).toBe("rest");
	rig.step();
	expect(rig.mouth()).toBe("big-d");

	rig.hideTab(true);
	rig.voice.set(undefined);
	rig.still(true);
	await rig.settle();
	rig.hideTab(false);
	expect(rig.pending.size).toBe(0);
	expect(rig.mouth()).toBe("rest");
});

test("disposing a talking cat leaves no frame or listener behind", async () => {
	using rig = await loopRig();
	const dispose = rig.mount();
	rig.voice.set(rig.node);
	await rig.settle();
	rig.step();
	rig.step();
	dispose();
	await rig.settle();
	const scheduled = rig.scheduled();
	rig.still(true);
	rig.still(false);
	rig.hideTab(true);
	rig.hideTab(false);
	rig.reduce.dispatchEvent(new Event("change"));
	expect(rig.pending.size).toBe(0);
	expect(rig.scheduled()).toBe(scheduled);
});

test("removing the element stops its loop and reattaching restarts it once", async () => {
	using rig = await loopRig();
	await import("./cat.ts");
	const cat = document.createElement("moq-cat");
	cat.setAttribute("babble", "");
	document.body.append(cat);
	(cat as HTMLElement & { connectedCallback(): void }).connectedCallback();
	expect(rig.pending.size).toBe(1);
	cat.remove();
	expect(rig.pending.size).toBe(0);
	document.body.append(cat);
	expect(rig.pending.size).toBe(1);
	cat.remove();
	expect(rig.pending.size).toBe(0);
});

test("an idle cat blinks on a timer without requesting any frames", async () => {
	using rig = await loopRig();
	const dispose = rig.mount();
	await rig.advance(2499);
	expect(rig.blinking()).toBe(false);
	await rig.advance(1);
	expect(rig.blinking()).toBe(true);
	await rig.advance(120);
	expect(rig.blinking()).toBe(false);
	rig.hideTab(true);
	await rig.advance(6000);
	rig.hideTab(false);
	await rig.advance(2500);
	expect(rig.blinking()).toBe(true);
	dispose();
	await rig.advance(10000);
	expect(rig.scheduled()).toBe(0);
});
