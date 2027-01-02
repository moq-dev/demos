import { expect, test } from "bun:test";
import * as Clock from "@moq/clock";
import { Manual } from "@moq/clock/test";
import { Bounds, Vector } from "./geometry";
import { grid, layout, pixels, Speaker, stage } from "./layout";

test("a missing or obsolete session preference starts in Spatial", () => {
	expect(layout(null)).toBe("spatial");
	expect(layout("other")).toBe("spatial");
	expect(layout("speaker")).toBe("speaker");
	expect(layout("grid")).toBe("grid");
});

test("grid and stage keep mixed portrait, camera and avatar tiles inside the usable viewport", () => {
	for (const size of [new Vector(320, 470), new Vector(1600, 720), new Vector(700, 700)]) {
		const area = new Bounds(new Vector(12, 78), size);
		for (const count of [1, 2, 3, 7, 14]) {
			const aspects = Array.from({ length: count }, (_, i) => [16 / 9, 9 / 16, 1, 4 / 3][i % 4]);
			for (const slots of [grid(area, aspects), stage(area, aspects, count >> 1)]) {
				expect(slots).toHaveLength(count);
				for (const [index, { bounds }] of slots.entries()) {
					expect(bounds.area()).toBeGreaterThan(0);
					expect(area.contains(bounds.position)).toBe(true);
					expect(area.contains(bounds.position.add(bounds.size))).toBe(true);
					expect(bounds.size.x / bounds.size.y).toBeCloseTo(aspects[index]);
					for (const other of slots.slice(0, index)) expect(bounds.intersects(other.bounds)).toBeUndefined();
				}
			}
		}
	}
});

test("the grid rotates with the viewport and uses the render scale on both axes", () => {
	const origin = new Vector(0, 0);
	const [a, b] = grid(new Bounds(origin, new Vector(1400, 600)), [1, 1]);
	expect(a.bounds.middle().y).toBe(b.bounds.middle().y);
	expect(pixels(a, 2)).toBe(a.bounds.area() * 4);
	const [c, d] = grid(new Bounds(origin, new Vector(600, 1400)), [1, 1]);
	expect(c.bounds.middle().x).toBe(d.bounds.middle().x);
	expect(grid(a.bounds, [])).toEqual([]);
});

test("a wide stage can pull HD while even a dense display requests at most SD for the strip", () => {
	const area = new Bounds(new Vector(0, 0), new Vector(1920, 960));
	const [strip, main] = stage(area, [16 / 9, 16 / 9], 1);
	expect(main.bounds.size.x).toBeGreaterThan(1280);
	expect(pixels(main, 1)).toBeGreaterThan(1280 * 720);
	expect(strip.bounds.position.x).toBeGreaterThan(main.bounds.position.x + main.bounds.size.x);
	expect(pixels(strip, 4)).toBe(640 * 360);
});

test("degenerate aspect ratios still yield finite square slots", () => {
	const area = new Bounds(new Vector(0, 0), new Vector(640, 480));
	const aspects = [0, -1, Number.NaN, Number.POSITIVE_INFINITY];
	for (const { bounds } of [...grid(area, aspects), ...stage(area, aspects, 1)]) {
		expect(bounds.size.x).toBeGreaterThan(0);
		expect(bounds.size.x).toBe(bounds.size.y);
		expect(area.contains(bounds.middle())).toBe(true);
	}
});

test("Speaker.forget clears a departing candidate so its hold timer resets", async () => {
	const clock = new Manual();
	const installed = clock.install();
	try {
		const speaker = new Speaker<string>();
		expect(speaker.update("alice")).toBeUndefined();
		await clock.advance(Clock.Duration.millis(200));
		speaker.forget("alice");
		// Re-appearing after forget must serve a full 350 ms window rather than 150 ms.
		expect(speaker.update("alice")).toBeUndefined();
		await clock.advance(Clock.Duration.millis(200));
		expect(speaker.update("alice")).toBeUndefined();
		await clock.advance(Clock.Duration.millis(150));
		expect(speaker.update("alice")).toBe("alice");
	} finally {
		installed.close();
	}
});
