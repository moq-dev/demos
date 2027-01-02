import { expect, test } from "bun:test";
import { Effect } from "@moq/signals";
import "../../test/test-dom.ts";
import { stubGlobals } from "../../test/test.ts";
import { graph } from "./graph.ts";

test("the stroke and fade follow the mounted canvas's theme on each redraw", () => {
	const effect = new Effect();
	const { el, push } = graph(effect, "Delay", { color: "var(--_accent)", format: (v) => `${v} ms` });
	const host = document.createElement("div");
	host.style.setProperty("--color-accent", "#112233");
	const root = host.attachShadow({ mode: "open" });
	const style = document.createElement("style");
	style.textContent = ":host { --_accent: var(--color-accent, #abcdef); }";
	root.append(style, el);
	document.body.append(host);
	try {
		const canvas = el.querySelector("canvas");
		if (!canvas) throw new Error("missing canvas");
		const stops: [number, string][] = [];
		const ctx = {
			strokeStyle: "",
			createLinearGradient: () => ({ addColorStop: (offset: number, color: string) => stops.push([offset, color]) }),
			setTransform() {},
			clearRect() {},
			beginPath() {},
			moveTo() {},
			lineTo() {},
			save() {},
			closePath() {},
			fill() {},
			restore() {},
			stroke() {},
		};
		Object.assign(canvas, {
			getContext: () => ctx,
			getBoundingClientRect: () => ({ width: 120, height: 32 }),
		});
		push(undefined);
		expect(el.querySelector(".graph-value")?.textContent).toBe("-");
		push(5);
		expect(el.querySelector(".graph-value")?.textContent).toBe("5 ms");
		expect(ctx.strokeStyle).toBe("#112233");
		expect(stops).toEqual([
			[0, "rgb(from #112233 r g b / 0.33)"],
			[1, "rgb(from #112233 r g b / 0)"],
		]);
		host.style.removeProperty("--color-accent");
		push(Number.NaN);
		expect(ctx.strokeStyle).toBe("#abcdef");
		expect(stops.at(-1)).toEqual([1, "rgb(from #abcdef r g b / 0)"]);
		// happy-dom cannot parse OKLCH, but browsers can return it as the computed color.
		using _style = stubGlobals({ getComputedStyle: () => ({ color: "oklch(65% 0.16 30)" }) });
		push(undefined);
		expect(stops.at(-2)).toEqual([0, "rgb(from oklch(65% 0.16 30) r g b / 0.33)"]);
		expect(el.querySelector(".graph-value")?.textContent).toBe("-");
	} finally {
		effect.close();
		host.remove();
	}
});

test("a missing sample breaks the line instead of dropping it to zero", () => {
	const effect = new Effect();
	const { el, push } = graph(effect, "RTT");
	document.body.append(el);
	try {
		const canvas = el.querySelector("canvas");
		if (!canvas) throw new Error("missing canvas");
		let path: [number, number][][] = [];
		let stroked: [number, number][][] = [];
		const ctx = {
			createLinearGradient: () => ({ addColorStop() {} }),
			setTransform() {},
			clearRect: () => {
				stroked = [];
			},
			beginPath: () => {
				path = [];
			},
			moveTo: (...point: [number, number]) => path.push([point]),
			lineTo: (...point: [number, number]) => path.at(-1)?.push(point),
			save() {},
			closePath() {},
			fill() {},
			restore() {},
			stroke: () => stroked.push(...path),
		};
		Object.assign(canvas, {
			getContext: () => ctx,
			getBoundingClientRect: () => ({ width: 119, height: 32 }),
		});
		// One pixel per sample, the newest at the right edge.
		for (const value of [10, 10, undefined, Number.NaN, 10, 10, 10, undefined, 10]) push(value);
		expect(stroked.map((line) => [line[0]?.[0], line.at(-1)?.[0]])).toEqual([
			[111, 112],
			[115, 117],
			// A lone sample still shows.
			[118, 119],
		]);
		expect(Math.max(...stroked.flat().map(([, y]) => y))).toBeLessThan(31);
		for (let i = 0; i < 120; i++) push(undefined);
		expect(stroked).toEqual([]);
		push(0);
		expect(stroked.flat().every(([, y]) => y === 31)).toBe(true);
	} finally {
		effect.close();
		el.remove();
	}
});

test("ResizeObserver caches size (including 0x0 hidden transitions) and caches gradient until color or height changes", () => {
	let notify: ((entries: ResizeObserverEntry[]) => void) | undefined;
	class StubResizeObserver {
		constructor(cb: ResizeObserverCallback) {
			notify = (entries) => cb(entries, this as unknown as ResizeObserver);
		}
		observe() {}
		unobserve() {}
		disconnect() {}
	}
	using _ro = stubGlobals({ ResizeObserver: StubResizeObserver });

	const effect = new Effect();
	let currentColor = "#112233";
	const { el, push } = graph(effect, "RTT", {
		color: "var(--_accent)",
		resolveColor: () => currentColor,
	});
	document.body.append(el);
	try {
		const canvas = el.querySelector("canvas");
		if (!canvas) throw new Error("missing canvas");
		let rectCalls = 0;
		let gradCalls = 0;
		let filledPaths: [number, number][][] = [];
		let currentPath: [number, number][] = [];
		const ctx = {
			strokeStyle: "",
			fillStyle: "",
			createLinearGradient: () => {
				gradCalls++;
				return { addColorStop() {} };
			},
			setTransform() {},
			clearRect() {
				filledPaths = [];
			},
			beginPath() {
				currentPath = [];
			},
			moveTo(x: number, y: number) {
				currentPath.push([x, y]);
			},
			lineTo(x: number, y: number) {
				currentPath.push([x, y]);
			},
			closePath() {},
			fill() {
				filledPaths.push([...currentPath]);
			},
			stroke() {},
		};
		Object.assign(canvas, {
			getContext: () => ctx,
			getBoundingClientRect: () => {
				rectCalls++;
				return { width: 119, height: 32 };
			},
		});
		const resize = (width: number, height: number) =>
			notify?.([
				{
					contentBoxSize: [{ inlineSize: width, blockSize: height }],
					contentRect: { width, height },
				} as unknown as ResizeObserverEntry,
			]);

		resize(119, 32);
		expect(rectCalls).toBe(0);
		push(10);
		expect(rectCalls).toBe(0);
		expect(gradCalls).toBe(1);
		// Single-point fill closes to (left - 1, h), forming a 1px-wide rectangle.
		expect(filledPaths[0]?.at(-1)).toEqual([118, 32]);
		expect(filledPaths[0]?.at(-2)).toEqual([119, 32]);

		// Subsequent pushes with same color and height reuse cached size and gradient.
		push(20);
		push(30);
		expect(rectCalls).toBe(0);
		expect(gradCalls).toBe(1);

		// Color change invalidates the cached gradient.
		currentColor = "#445566";
		push(40);
		expect(gradCalls).toBe(2);

		// Height change invalidates the cached gradient; 0x0 hides without calling getBoundingClientRect.
		resize(119, 48);
		expect(gradCalls).toBe(3);
		resize(0, 0);
		push(50);
		expect(rectCalls).toBe(0);
		expect(filledPaths).toEqual([]);
	} finally {
		effect.close();
		el.remove();
	}
});

test("falls back cleanly when addColorStop rejects CSS Color 5 relative color syntax", () => {
	const effect = new Effect();
	const { el, push } = graph(effect, "RTT", { color: "#112233" });
	document.body.append(el);
	try {
		const canvas = el.querySelector("canvas");
		if (!canvas) throw new Error("missing canvas");
		const accepted: [number, string][] = [];
		const ctx = {
			strokeStyle: "",
			fillStyle: "",
			createLinearGradient: () => ({
				addColorStop(offset: number, color: string) {
					if (color.startsWith("rgb(from ")) throw new DOMException("unsupported", "SyntaxError");
					accepted.push([offset, color]);
				},
			}),
			setTransform() {},
			clearRect() {},
			beginPath() {},
			moveTo() {},
			lineTo() {},
			closePath() {},
			fill() {},
			stroke() {},
		};
		Object.assign(canvas, {
			getContext: () => ctx,
			getBoundingClientRect: () => ({ width: 120, height: 32 }),
		});
		push(12);
		expect(accepted).toEqual([
			[0, "rgba(17, 34, 51, 0.33)"],
			[1, "rgba(17, 34, 51, 0)"],
		]);
	} finally {
		effect.close();
		el.remove();
	}
});
