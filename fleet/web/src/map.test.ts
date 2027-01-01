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

import scans from "../../fixtures/lidar.json";
import { decodeScan, nearest, projector, returns } from "./scan.ts";

function fixture() {
	const scan = decodeScan(Buffer.from(scans.valid, "hex").subarray(6));
	if (!scan) throw new Error("invalid fixture");
	return scan;
}

test("a hard turn and a spring-arm pull-in use the captured eye and orientation, independent of chassis yaw", () => {
	const scan = fixture();
	const h = Math.SQRT1_2;
	// The chassis has turned left, but the boom still points north.
	scan.yaw = Math.PI / 2;
	scan.camera = [1, 3, 8];
	scan.fov = 90;
	expect(projector(scan, 1280, 720)(1, 3, 0)).toEqual({ left: 640, top: 360 });
	// The eye now looks west, 2 m from the target. +Z is to the camera's left.
	scan.quaternion = [0, h, 0, h];
	scan.camera = [3, 3, 0];
	const project = projector(scan, 1280, 720);
	expect(project(1, 3, 0)?.left).toBeCloseTo(640);
	expect(project(1, 4, 1)?.left).toBeCloseTo(460);
	expect(project(1, 4, 1)?.top).toBeCloseTo(180);
	expect(project(4, 3, 0)).toBeUndefined();
	expect(project(1, 6, 0)).toBeUndefined();
});

test("projection follows the closest displayed RGB timestamp and rejects excessive skew", () => {
	const older = fixture();
	const newer = { ...older, timestamp: 100_000n };
	expect(nearest([older, newer], 36_000)).toBe(older);
	expect(nearest([older, newer], 94_000)).toBe(newer);
	expect(nearest([older, newer], 150_001)).toBeUndefined();
	expect(nearest([older, newer])).toBeUndefined();
});

test("a sweep's world coordinates line up with yard markers despite agent rotation and offset", () => {
	const scan = fixture();
	scan.min = [-42, -1, -30];
	scan.max = [42, 21, 30];
	scan.vertices.set([0x55, 0x55, 0, 0, 0xaa, 0xaa]);
	let marker: ReturnType<typeof project> | undefined;
	returns(scan, (x, _, z) => {
		marker = project({ x, z, yaw: 0 });
	});
	expect(marker).toEqual(project({ x: -14, z: 10, yaw: 0 }));
});

test("a matched projection stays steady between 11-agent sweeps and clears on a stall or switch", () => {
	const first = fixture();
	const next = { ...first, timestamp: first.timestamp + 366_667n };
	for (let tick = 0; tick < 11; tick++) {
		const painted = Number(first.timestamp) + (tick * 1e6) / 30;
		expect(nearest([first], painted, first)).toBe(first);
	}
	expect(nearest([first, next], Number(next.timestamp), first)).toBe(next);
	expect(nearest([first], Number(first.timestamp) + 400_001, first)).toBeUndefined();
	expect(nearest([], Number(first.timestamp) + 100_000, first)).toBeUndefined();
});
