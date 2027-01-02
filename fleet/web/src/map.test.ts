import { expect, test } from "bun:test";
import * as fc from "fast-check";
import { decodeBase64, interpolate, project } from "./map.ts";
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
import { drawProjection, drawYardScan } from "./draw.ts";
import { decodeScan, MAX_POINTS, nearest, projector, projectReturns, returns, STRIDE } from "./scan.ts";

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

test("15 Hz sweeps cover each 30 Hz picture but never leave old pixels over a turn or respawn", () => {
	const first = fixture();
	const scans = [];
	for (let tick = 0; tick < 30; tick++) {
		const painted = Math.round((tick * 1e6) / 30);
		if (tick % 2 === 0) scans.push({ ...first, timestamp: BigInt(painted + 2000) });
		expect(nearest(scans, painted)).toBe(scans.at(-1));
	}
	expect(nearest(scans, 1_000_000)).toBeUndefined();
	expect(nearest(scans, 1_300_000)).toBeUndefined();
});

test("decodeBase64 decodes arbitrary binary payloads without Uint8Array.fromBase64", () => {
	const bytes = Uint8Array.from({ length: 256 }, (_, i) => i);
	const encoded = Buffer.from(bytes).toString("base64");
	expect(decodeBase64(encoded)).toEqual(bytes);
});

test("projectReturns matches projector across arbitrary cameras and quantized points", () => {
	fc.assert(
		fc.property(
			fc.record({
				qx: fc.double({ min: -1, max: 1, noNaN: true }),
				qy: fc.double({ min: -1, max: 1, noNaN: true }),
				qz: fc.double({ min: -1, max: 1, noNaN: true }),
				qw: fc.double({ min: -1, max: 1, noNaN: true }),
				cx: fc.double({ min: -10, max: 10, noNaN: true }),
				cy: fc.double({ min: -10, max: 10, noNaN: true }),
				cz: fc.double({ min: -10, max: 10, noNaN: true }),
				fov: fc.double({ min: 30, max: 120, noNaN: true }),
				points: fc.array(
					fc.tuple(
						fc.integer({ min: 0, max: 65535 }),
						fc.integer({ min: 0, max: 65535 }),
						fc.integer({ min: 0, max: 65535 }),
						fc.integer({ min: 0, max: 2 }),
					),
					{ minLength: 1, maxLength: 32 },
				),
			}),
			({ qx, qy, qz, qw, cx, cy, cz, fov, points }) => {
				const norm = Math.hypot(qx, qy, qz, qw);
				if (norm < 0.01) return;
				const scan = fixture();
				scan.quaternion = [qx / norm, qy / norm, qz / norm, qw / norm];
				scan.camera = [cx, cy, cz];
				scan.fov = fov;
				scan.min = [-20, -5, -20];
				scan.max = [20, 15, 20];
				scan.count = points.length;
				const vertices = new Uint8Array(points.length * STRIDE);
				const view = new DataView(vertices.buffer);
				for (let i = 0; i < points.length; i++) {
					const [px, py, pz, s] = points[i];
					view.setUint16(i * STRIDE, px, true);
					view.setUint16(i * STRIDE + 2, py, true);
					view.setUint16(i * STRIDE + 4, pz, true);
					vertices[i * STRIDE + 8] = s;
				}
				scan.vertices = vertices;

				const project = projector(scan, 1280, 720);
				const expected: [number, number, number][] = [];
				returns(scan, (x, y, z, s) => {
					const hit = project(x, y, z);
					if (hit) expected.push([hit.left, hit.top, s]);
				});
				const actual: [number, number, number][] = [];
				projectReturns(scan, 1280, 720, (left, top, s) => actual.push([left, top, s]));
				expect(actual.length).toBe(expected.length);
				for (let i = 0; i < expected.length; i++) {
					expect(actual[i][0]).toBeCloseTo(expected[i][0], 6);
					expect(actual[i][1]).toBeCloseTo(expected[i][1], 6);
					expect(actual[i][2]).toBe(expected[i][2]);
				}
			},
		),
	);
});

test("drawProjection and drawYardScan batch 1,536 multi-class points into at most 3 fill passes with 0 fillRect calls", () => {
	const scan = fixture();
	scan.camera = [0, 2, 10];
	scan.quaternion = [0, 0, 0, 1];
	scan.fov = 90;
	scan.min = [-10, -2, -20];
	scan.max = [10, 8, 5];
	scan.count = MAX_POINTS;
	const vertices = new Uint8Array(MAX_POINTS * STRIDE);
	const view = new DataView(vertices.buffer);
	for (let i = 0; i < MAX_POINTS; i++) {
		view.setUint16(i * STRIDE, Math.round(((i % 64) / 63) * 65535), true);
		view.setUint16(i * STRIDE + 2, 32768, true);
		view.setUint16(i * STRIDE + 4, Math.round((Math.floor(i / 64) / 24) * 30000), true);
		vertices[i * STRIDE + 8] = i % 3;
	}
	scan.vertices = vertices;

	for (const render of [
		(ctx: CanvasRenderingContext2D) => drawYardScan(ctx, scan),
		(ctx: CanvasRenderingContext2D) => drawProjection(ctx, scan, 1280, 720),
	]) {
		let fillRects = 0;
		let fills = 0;
		let beginPaths = 0;
		let rects = 0;
		const ctx = {
			fillStyle: "",
			clearRect() {},
			fillRect() {
				fillRects++;
			},
			beginPath() {
				beginPaths++;
			},
			rect() {
				rects++;
			},
			fill() {
				fills++;
			},
		} as unknown as CanvasRenderingContext2D;
		render(ctx);
		expect(fillRects).toBe(0);
		expect(beginPaths).toBeLessThanOrEqual(3);
		expect(fills).toBe(beginPaths);
		expect(fills).toBeGreaterThan(0);
		expect(rects).toBeGreaterThan(0);
	}
});
