import { expect, test } from "bun:test";
import { Duration } from "@moq/clock";
import { Manual } from "@moq/clock/test";
import * as Json from "@moq/json";
import * as Moq from "@moq/net";
import * as fc from "fast-check";
import controls from "../../fixtures/control.json";
import snapshots from "../../fixtures/status.json";
import { controlFromHeld, FleetControl, mapGamepad, mapKeyboard } from "./controls.ts";
import { type AgentKind, type ControlInput, FleetStatusSchema, parseFleetStatus } from "./schemas.ts";

// A fixed seed keeps `just ci` repeatable. FUZZ_CASES and FUZZ_SEED widen it.
fc.configureGlobal({ numRuns: Number(process.env.FUZZ_CASES || 256), seed: Number(process.env.FUZZ_SEED || 1) });

/** What the worker's JSON reader sees. */
const wire = (value: unknown) => JSON.parse(JSON.stringify(value));

for (const [index, snapshot] of snapshots.valid.entries()) {
	test(`golden worker status ${index} decodes unchanged`, () => {
		// The schema strips unknown fields, so equality also proves it knows every one.
		expect(parseFleetStatus(snapshot)).toEqual(snapshot as never);
	});
}

type Tree = Record<string | number, unknown>;
function edit(path: (string | number)[], change: (parent: Tree, key: string | number) => void) {
	const copy = structuredClone(snapshots.valid[0]);
	const parent = path.slice(0, -1).reduce<Tree>((node, key) => node[key] as Tree, copy as Tree);
	const key = path[path.length - 1];
	expect(parent).toHaveProperty([key]);
	change(parent, key);
	return copy;
}

for (const { reason, path, ...row } of snapshots.hostile) {
	test(`refuses hostile status: ${reason}`, () => {
		const status = edit(path, (parent, key) => {
			if ("value" in row) parent[key] = row.value;
			else delete parent[key];
		});
		expect(FleetStatusSchema.safeParse(status).success).toBe(false);
	});
}

test("any status the worker can publish decodes unchanged", async () => {
	const count = fc.nat(0xffffffff);
	const safe = fc.maxSafeNat();
	const number = fc.double({ noNaN: true, noDefaultInfinity: true });
	const name = fc.string({ minLength: 1 });
	const status = fc.record({
		version: fc.constant(1),
		seq: safe,
		timestamp_us: safe,
		parked: fc.boolean(),
		capacity: fc.record({
			hd_active: count,
			hd_max: fc.option(count),
			sd_active: count,
			sd_max: fc.option(count),
			degraded: fc.boolean(),
		}),
		agents: fc.array(
			fc.record({
				id: name,
				kind: fc.constantFrom("car", "robot", "drone"),
				cameras: fc.array(fc.record({ id: name, video_state: fc.constantFrom("ok", "sd_fallback", "unavailable") }), {
					maxLength: 3,
				}),
				pose: fc.record({ x: number, y: number, z: number, yaw: number, pitch: number, roll: number, speed: number }),
				lease: fc.record({
					mode: fc.constantFrom("autonomous", "piloted"),
					driver_id: fc.option(name),
					cmd_seq: fc.option(safe),
					cmd_sent_ms: fc.option(safe),
				}),
			}),
			{ maxLength: 4 },
		),
	});
	await fc.assert(
		fc.property(status, (status) => {
			const sent = wire(status);
			expect(parseFleetStatus(sent)).toEqual(sent);
		}),
	);
});

test("arbitrary JSON in any field never throws, and what passes is finite", async () => {
	const paths: (string | number)[][] = [];
	const walk = (node: unknown, path: (string | number)[]) => {
		if (path.length) paths.push(path);
		if (node && typeof node === "object")
			for (const key of Object.keys(node))
				walk((node as Tree)[key], [...path, Array.isArray(node) ? Number(key) : key]);
	};
	walk(snapshots.valid[0], []);
	const finite = (node: unknown): boolean =>
		typeof node === "number"
			? Number.isFinite(node)
			: !node || typeof node !== "object" || Object.values(node).every(finite);
	const value = fc.oneof(
		fc.jsonValue(),
		fc.constantFrom<unknown>(Number.NaN, Number.POSITIVE_INFINITY, -1, 0.5, 2 ** 53, "", undefined),
	);
	await fc.assert(
		fc.property(fc.constantFrom(...paths), value, (path, value) => {
			const result = FleetStatusSchema.safeParse(
				edit(path, (parent, key) => {
					parent[key] = value;
				}),
			);
			if (result.success) expect(finite(result.data)).toBe(true);
		}),
	);
	await fc.assert(
		fc.property(fc.anything(), (value) => expect(FleetStatusSchema.safeParse(value).success).toBe(false)),
	);
});

for (const { kind, steps } of controls.sessions) {
	test(`${kind} input matches what the worker decodes`, async () => {
		const clock = new Manual();
		const installed = clock.install();
		const origin = new Moq.Origin.Producer();
		const prefix = Moq.Path.from(`viewer/fleet/${kind}-1`);
		const control = new FleetControl({
			origin: new Moq.Signals.Signal(origin),
			viewerPrefix: new Moq.Signals.Signal(prefix),
			kind: new Moq.Signals.Signal(kind as AgentKind),
		});
		try {
			control.start();
			const broadcast = await origin.request(Moq.Path.from(prefix, control.viewer.peek() ?? "")).broadcast();
			const consumer = new Json.Snapshot.Consumer<ControlInput>({
				track: broadcast.track("control"),
				delay: Duration.millis(250),
			});
			await consumer.next();
			for (const { held, action, input } of steps) {
				const { seq: sequence, sent_ms: sentMs } = input;
				if (held) {
					const sent = controlFromHeld(kind as AgentKind, held, { sequence, sentMs, sentUs: sentMs * 1000 });
					expect(wire(sent)).toEqual(input);
					continue;
				}
				if (action === "respawn") control.respawn();
				else control.release();
				const sent = (await consumer.next())?.value;
				// The publisher stamps these itself. The worker needs both as whole numbers.
				expect([sent?.seq, sent?.sent_ms].every(Number.isSafeInteger)).toBe(true);
				expect({ ...sent, seq: sequence, sent_ms: sentMs } as unknown).toEqual(input);
			}
			consumer.close();
		} finally {
			control.close();
			origin.close();
			installed.close();
		}
	});
}

test("no keys or gamepad can leave the worker's axis ranges", async () => {
	const fields = {
		car: ["throttle", "steer", "brake"],
		robot: ["linear", "angular"],
		drone: ["vx", "vy", "vz", "yaw_rate"],
	};
	const key = fc.constantFrom(
		"KeyW",
		"KeyA",
		"KeyS",
		"KeyD",
		"ArrowUp",
		"ArrowLeft",
		"KeyQ",
		"KeyE",
		"ShiftLeft",
		"Space",
	);
	const pad = fc.record({
		axes: fc.array(fc.double({ noNaN: true, noDefaultInfinity: true }), { maxLength: 4 }),
		buttons: fc.array(fc.record({ pressed: fc.boolean(), value: fc.double({ min: 0, max: 1, noNaN: true }) }), {
			maxLength: 6,
		}),
	});
	const kinds = fc.constantFrom<AgentKind>("car", "robot", "drone");
	await fc.assert(
		fc.property(kinds, fc.uniqueArray(key), pad, fc.maxSafeNat(), (kind, held, pad, sequence) => {
			const stamp = { sequence, sentMs: sequence, sentUs: 0 };
			for (const mapped of [mapKeyboard(kind, new Set(held)), mapGamepad(kind, pad as unknown as Gamepad)]) {
				const { type, seq, sent_ms, kind: sent, ...axes } = wire(controlFromHeld(kind, mapped, stamp));
				expect([type, seq, sent_ms, sent]).toEqual(["control", sequence, sequence, kind]);
				expect(Object.keys(axes)).toEqual(fields[kind]);
				for (const [name, value] of Object.entries(axes)) {
					expect(value).toBeGreaterThanOrEqual(name === "brake" ? 0 : -1);
					expect(value).toBeLessThanOrEqual(1);
				}
			}
		}),
	);
});

import scans from "../../fixtures/lidar.json";
import { decodeScan, MAX_SCAN } from "./scan.ts";

test("sensor envelopes contain one bounded scan", () => {
	const unpack = (hex: string) => {
		const bytes = Buffer.from(hex, "hex");
		if (bytes.readUInt16LE() >= 24 || bytes.readUInt32LE(2) !== bytes.length - 6) return;
		return decodeScan(bytes.subarray(6));
	};
	expect(unpack(scans.valid)).toMatchObject({
		timestamp: 33999n,
		count: 1,
		origin: [1, 2, 3],
		yaw: 0.5,
		quaternion: [0, 0, 0, 1],
		fov: 60,
	});
	for (const [reason, hex] of Object.entries(scans.hostile)) expect(unpack(hex), reason).toBeUndefined();
	expect(decodeScan(new Uint8Array(MAX_SCAN + 1))).toBeUndefined();
});
test("mutated sweeps cannot expose out-of-range vertices", () => {
	fc.assert(
		fc.property(fc.array(fc.tuple(fc.nat(93), fc.nat(255)), { maxLength: 8 }), (edits) => {
			const bytes = Buffer.from(scans.valid, "hex").subarray(6);
			for (const [i, v] of edits) bytes[i] = v;
			const scan = decodeScan(bytes);
			if (scan) {
				expect(scan.count).toBe(1);
				expect(scan.vertices.byteLength).toBe(10);
				expect(scan.origin.every(Number.isFinite)).toBe(true);
			}
		}),
	);
});

import overlays from "../../fixtures/overlay.json";
import { decodeOverlay, MAX_OVERLAY } from "./overlay.ts";

test("only bounded, matching overlay updates reach the viewer", () => {
	for (const frame of overlays.valid) {
		const decode = (patch: object) => decodeOverlay(Buffer.from(JSON.stringify({ ...frame, ...patch })), frame.agent);
		expect(decode({})).toEqual(frame as never);
		expect(decode({ futureField: true })).toEqual(frame as never);
		for (const [reason, patch] of Object.entries(overlays.hostile)) expect(decode(patch), reason).toBeUndefined();
		expect(decode({ agent: "another" })).toBeUndefined();
		expect(decode({ state: frame.state === "piloted" ? "patrol" : "piloted" })).toBeUndefined();
		expect(decodeOverlay(Buffer.from(JSON.stringify(frame).padEnd(MAX_OVERLAY + 1)), frame.agent)).toBeUndefined();
	}
});

test("arbitrary overlay mutations cannot enlarge the draw budget", () => {
	const frame = overlays.valid[0];
	fc.assert(
		fc.property(fc.constantFrom(...Object.keys(frame)), fc.jsonValue(), (field, value) => {
			const bytes = Buffer.from(JSON.stringify({ ...frame, [field]: value }));
			const result = decodeOverlay(bytes, frame.agent);
			if (result) {
				expect(result.path.length).toBe(result.state === "piloted" ? 0 : 10);
				expect(result.proximity.length).toBe(12);
				expect(result.proximity.every((d) => d >= 0 && d <= 12)).toBe(true);
				expect(Number.isSafeInteger(result.timestamp_us)).toBe(true);
			}
		}),
	);
});
