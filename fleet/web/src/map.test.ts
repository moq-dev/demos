import { expect, test } from "bun:test";
import * as fc from "fast-check";
import { interpolate, project } from "./map.ts";
import { pilotTag } from "./presence.ts";
import yard from "./yard_layout.json";

test("metres have identical scale in both axes with -Z up and positive yaw turning left", () => {
	const { minX, maxX, minZ, maxZ } = yard.bounds;
	expect(project({ x: minX, z: minZ, yaw: 0 })).toMatchObject({ left: 0, top: 0 });
	expect(project({ x: maxX, z: maxZ, yaw: Math.PI / 2 })).toEqual({ left: 100, top: 100, angle: -Math.PI / 2 });
	for (const {
		home: [x, , z],
	} of Object.values(yard.agents)) {
		const { left, top } = project({ x, z, yaw: 0 });
		expect(((left - 50) * (maxX - minX)) / 100).toBeCloseTo(x);
		expect(((top - 50) * (maxZ - minZ)) / 100).toBeCloseTo(z);
	}
	const extreme = Number.MAX_VALUE;
	const edge = project({ x: -extreme, z: extreme, yaw: extreme });
	expect(edge.left).toBe(0);
	expect(edge.top).toBe(100);
	expect(Number.isFinite(edge.angle)).toBe(true);
});

test("interpolation takes the short arc across north and the yaw discontinuity", () => {
	const from = { left: 10, top: 20, angle: Math.PI - 0.1 };
	const to = { left: 20, top: 30, angle: 0.1 - Math.PI };
	expect(interpolate(from, to, 0.5)).toEqual({ left: 15, top: 25, angle: Math.PI });
	expect(interpolate({ ...from, angle: -0.1 }, { ...to, angle: 0.1 }, 0.5).angle).toBeCloseTo(0);
});

test("arbitrary visitor input produces only a stable fixed-width pilot tag", () => {
	fc.assert(
		fc.property(fc.string({ unit: "grapheme" }), (driver) => {
			expect(pilotTag(driver)).toMatch(/^Pilot #[0-9a-f]{4}$/);
			expect(pilotTag(driver)).toBe(pilotTag(driver));
		}),
	);
});
