import { describe, expect, test } from "bun:test";
import { existsSync } from "node:fs";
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
	const { default: Cat } = await import("@moq/demo-voice/cat");
	document.documentElement.classList.add("still");
	const cat = Cat({ babble: true, class: "logo" });
	if (!(cat instanceof HTMLElement)) throw new Error("missing cat");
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
