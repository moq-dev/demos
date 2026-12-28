import { expect, test } from "bun:test";
import { yieldNow } from "@moq/clock";
import * as Moq from "@moq/net";
import { Camera } from "./camera.ts";
import { Tiles } from "./tiles.ts";
import { type Manifest, manifestSchema } from "./wire.ts";

const bounds: Manifest["bounds"] = { min: [-1, -1, -1], max: [1, 1, 1] };
const tile = {
	...bounds,
	id: "unrelated",
	lods: { coarse: { track: "overview", maxPoints: 1 }, fine: { track: "sensors/high", maxPoints: 2 } },
};
const manifest: Manifest = { version: 1, bounds, tiles: [tile], targetHz: 10 };

function setup() {
	const source = new Moq.Broadcast.Producer();
	const info = { timescale: Moq.Time.Timescale.MICRO, maxAge: Moq.Clock.Duration.secs(1) };
	const fine = source.createTrack("sensors/high", info);
	const coarse = source.createTrack("overview", info);
	if (!fine || !coarse) throw new Error("Cannot open test tracks");
	const active = source.consume();
	const tiles = new Tiles(active, manifest);
	const camera = new Camera(bounds);
	// Identity matrix so we can position the eye and frustum independently.
	tiles.update(camera, 0);
	return {
		fine,
		coarse,
		tiles,
		camera,
		[Symbol.dispose]() {
			tiles.close();
			active.close();
			source.close();
		},
	};
}

test("reject unsupported versions, reversed bounds and aliased tracks", () => {
	expect(manifestSchema.parse(manifest)).toEqual(manifest);
	expect(manifestSchema.safeParse({ ...manifest, version: 2 }).success).toBe(false);
	expect(manifestSchema.safeParse({ ...manifest, bounds: { ...bounds, min: bounds.max } }).success).toBe(false);
	expect(manifestSchema.safeParse({ ...manifest, tiles: [tile, { ...tile, id: "2" }] }).success).toBe(false);
});

test("subscribe by manifest name, replace a layer, debounce exit, cancel exit on re-entry", async () => {
	using fixture = setup();
	const { camera, tiles, fine, coarse } = fixture;
	expect(fine.subscription.peek()).toBeDefined();
	expect(coarse.subscription.peek()).toBeUndefined();
	camera.eye[0] = 5;
	tiles.update(camera, 1);
	await yieldNow();
	expect(fine.subscription.peek()).toBeUndefined();
	expect(coarse.subscription.peek()).toBeDefined();
	expect(tiles.stats).toMatchObject({ fine: 0, coarse: 1 });
	expect(tiles.stats.saved).toBeCloseTo(1 - 26 / 36);
	camera.matrix[12] = 3;
	tiles.update(camera, 2);
	tiles.update(camera, 240);
	camera.matrix[12] = 2.05;
	tiles.update(camera, 300);
	expect(coarse.subscription.peek()).toBeDefined();
	camera.matrix[12] = 3;
	tiles.update(camera, 301);
	tiles.update(camera, 550);
	expect(coarse.subscription.peek()).toBeDefined();
	tiles.update(camera, 551);
	await yieldNow();
	expect(coarse.subscription.peek()).toBeUndefined();
	camera.matrix[12] = 0;
	tiles.update(camera, 552);
	expect(coarse.subscription.peek()).toBeDefined();
	tiles.close();
	await yieldNow();
	expect(coarse.subscription.peek()).toBeUndefined();
});

function frame(at: number) {
	const payload = new Uint8Array(26);
	payload[0] = payload[4] = 1;
	new DataView(payload.buffer).setBigUint64(8, BigInt(at), true);
	return { timestamp: Moq.Time.Timestamp.fromMicros(at), payload };
}

test("skip a sleeping tile's first frame and an unfinished superseded group, then expire stalled data", async () => {
	using fixture = setup();
	const { camera, tiles, fine } = fixture;
	fine.writeFrame(frame(1));
	await yieldNow();
	expect(tiles.active.get(tile)?.frame).toBeUndefined();
	const stalled = fine.appendFrame({ size: 26, timestamp: Moq.Time.Timestamp.fromMicros(2) });
	await yieldNow();
	fine.writeFrame(frame(200002));
	await yieldNow();
	expect(tiles.active.get(tile)?.frame?.timestamp).toBe(200002n);
	stalled.abort();
	tiles.update(camera, 500);
	expect(tiles.stats.pointsPerSecond).toBe(2);
	expect(tiles.stats.bitsPerSecond).toBe(26 * 2 * 8 * 2);
	tiles.update(camera, 2000);
	expect(tiles.active.get(tile)?.frame).toBeUndefined();
	expect(tiles.stats.pointsPerSecond).toBe(0);
});

test("closing during an incomplete group releases demand and ignores late bytes", async () => {
	using fixture = setup();
	const { fine, tiles } = fixture;
	const { timestamp, payload } = frame(1);
	const pending = fine.appendFrame({ size: 26, timestamp });
	await yieldNow();
	tiles.close();
	await yieldNow();
	expect(fine.subscription.peek()).toBeUndefined();
	pending.write(payload);
	pending.finish().finish();
	await yieldNow();
	expect(tiles.active.size).toBe(0);
});

test("a frame can finish a tick late while the next one is incomplete", async () => {
	using fixture = setup();
	const { fine, tiles, camera } = fixture;
	fine.writeFrame(frame(1));
	await yieldNow();
	const slow = frame(100001);
	const older = fine.appendFrame({ size: 26, timestamp: slow.timestamp });
	await yieldNow();
	const newer = fine.appendFrame({ size: 26, timestamp: frame(200001).timestamp });
	await yieldNow();
	older.write(slow.payload);
	older.finish().finish();
	await yieldNow();
	expect(tiles.active.get(tile)?.frame?.timestamp).toBe(100001n);
	camera.eye[0] = 5;
	tiles.update(camera, 300);
	expect(tiles.active.get(tile)?.lod).toBe("coarse");
	expect(tiles.active.get(tile)?.frame?.lod).toBe("fine");
	newer.abort();
});

test("a starved fine subscription yields to higher-priority coarse coverage before a later upgrade", async () => {
	using fixture = setup();
	const { fine, coarse, tiles, camera } = fixture;
	const priority = fine.subscription.peek()?.ranges?.[0].priority ?? 0;
	fine.writeFrame(frame(1));
	await yieldNow();
	const pending = fine.appendFrame({ size: 26, timestamp: frame(100001).timestamp });
	tiles.update(camera, 999);
	expect(tiles.active.get(tile)?.lod).toBe("fine");
	tiles.update(camera, 1000);
	await yieldNow();
	expect(fine.subscription.peek()).toBeUndefined();
	expect(coarse.subscription.peek()?.ranges?.[0].priority).toBeGreaterThan(priority);
	pending.abort();
	tiles.update(camera, 8900);
	coarse.writeFrame(frame(200001));
	await yieldNow();
	coarse.writeFrame(frame(300001));
	await yieldNow();
	tiles.update(camera, 8999);
	expect(tiles.active.get(tile)?.lod).toBe("coarse");
	tiles.update(camera, 9000);
	expect(tiles.active.get(tile)?.lod).toBe("fine");
	expect(tiles.active.get(tile)?.frame?.lod).toBe("coarse");
});

test("a slow initial join does not demote a healthy fine track", async () => {
	using fixture = setup();
	const { fine, tiles, camera } = fixture;
	for (let i = 0; i <= 10; i++) {
		tiles.update(camera, 700 + i * 100);
		fine.writeFrame(frame(1 + i * 100000));
		await yieldNow();
		expect(tiles.active.get(tile)?.lod).toBe("fine");
	}
});
