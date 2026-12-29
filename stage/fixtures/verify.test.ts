import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import chunks from "./chunks.json";
import commands from "./control.json";
import manifest from "./manifest.json";
import vectors from "./state-vectors.json";
import status from "./status.json";

const read = (file: string) => readFileSync(new URL(file, import.meta.url));

test("scene references, streamed sets and camera policy", () => {
	const { entities, cameras, cameraPolicy, videoTextures, assets, environment } = manifest;
	expect(manifest.version).toBe(1);
	expect(manifest.targetHz).toBe(30);
	expect(entities.length).toBeLessThanOrEqual(4096);
	expect(cameras.length).toBeLessThanOrEqual(64);
	const ids = entities.map((e) => e.id);
	const views = cameras.map((c) => c.id);
	expect(new Set(ids).size).toBe(ids.length);
	expect(new Set(views).size).toBe(views.length);
	expect(views).toContain(cameraPolicy.defaultCamera);
	expect(cameraPolicy.allowFreeCam).toBe(true);
	expect(environment.splatAssetId).toBe("bay");
	expect(assets.bay.kind).toBe("spz");
	expect(assets.panel.kind).toBe("glb");
	expect(new Set(entities.map((e) => e.kind))).toEqual(new Set(["static", "dynamic", "robot", "screen"]));
	for (const e of entities) {
		if (e.parentId !== undefined) expect(ids).toContain(e.parentId);
		if (e.assetId) expect(e.assetId).toBe("panel");
		expect(Math.hypot(...e.initialTransform.quat)).toBeCloseTo(1);
	}
	for (const c of cameras) if (c.entityId !== undefined) expect(ids).toContain(c.entityId);
	expect(videoTextures).toHaveLength(2);
	for (const v of videoTextures) {
		expect(ids).toContain(v.targetEntityId);
		expect(v.broadcast).toEndWith(".hang");
		if (v.frustumCameraId) expect(views).toContain(v.frustumCameraId);
	}
	const { keyframe: key, delta } = vectors;
	expect(key.entities.map((e) => e.entityId)).toEqual(
		entities.filter((e) => ["dynamic", "robot"].includes(e.kind)).map((e) => e.id),
	);
	expect(key.cameras.map((c) => views[c.cameraIndex])).toEqual(["director", "rover/front"]);
	expect(delta.entities.map((e) => e.entityId)).toEqual([4]);
	expect(delta.cameras.map((c) => c.cameraIndex)).toEqual([2]);
	expect(delta.header.timestampUs - key.header.timestampUs).toBe(Math.round(1e6 / manifest.targetHz));
});

test("commands and lease echoes after IK, drive and stop", () => {
	const agents = manifest.entities.flatMap((e) => (e.controllable ? [e.controllable] : []));
	expect(agents.map((a) => [a.agentId, a.kind])).toEqual([
		["arm", "ik_target"],
		["rover", "drive"],
		["spare", "drive"],
	]);
	expect(commands.map((c) => c.type)).toEqual(["ik_target", "drive", "estop", "reset_estop", "respawn"]);
	const [ik, drive, stop] = commands;
	expect([ik.x, ik.y, ik.z, ik.gripper]).toEqual([2.25, 1, -0.5, 0.75]);
	expect(ik.x).toBeGreaterThan(agents[0].bounds?.max[0] ?? Infinity);
	expect([drive.linear, drive.angular]).toEqual([0.5, -0.25]);
	for (const [i, cmd] of commands.entries()) {
		expect(cmd.sequence).toBe(i + 1);
		expect(cmd.timestamps).toEqual([{ label: "sent", ts: 1000000 + 250000 * cmd.sequence }]);
	}
	const pilot = (pilotId: string, { sequence, timestamps }: typeof stop) => ({
		mode: "piloted",
		pilotId,
		sequence,
		timestamps,
	});
	expect(status).toEqual({
		tickHz: manifest.targetHz,
		demand: true,
		parked: false,
		equivalentVideoKbps: 6000,
		agents: {
			arm: { ...pilot("alice", ik), workspaceClamped: true },
			rover: { ...pilot("bob", stop), estopped: true },
			spare: { mode: "autonomous" },
		},
	});
});

test("one group per asset, ordered chunks and digest over exact bytes", () => {
	expect(Object.keys(manifest.assets).length).toBeLessThanOrEqual(256);
	for (const { kind, lods } of Object.values(manifest.assets)) {
		for (const level of ["coarse", "fine"] as const) {
			const ref = lods[level];
			const file = `${level}.${kind}` as keyof typeof chunks;
			const data = read(file);
			expect(ref.bytes).toBe(data.length);
			expect(ref.bytes).toBeLessThanOrEqual((level === "coarse" ? 4 : 24) * 1024 * 1024);
			const hash = createHash("sha256");
			let offset = 0;
			for (const length of chunks[file]) {
				expect(length).toBeGreaterThan(0);
				expect(length).toBe(Math.min(65536, data.length - offset));
				hash.update(data.subarray(offset, offset + length));
				offset += length;
			}
			expect(offset).toBe(ref.bytes);
			expect(hash.digest("hex")).toBe(ref.sha256);
			expect(ref.track).toBe(`assets/${ref.sha256}`);
		}
	}
});

function header(b: Buffer) {
	if (b.length < 20) throw Error("truncated");
	if (b[0] !== 1) throw Error("bad version");
	const entityCount = b.readUInt16LE(16),
		cameraCount = b.readUInt16LE(18);
	if (entityCount > 4096) throw Error("entity count overflow");
	if (cameraCount > 64) throw Error("camera count overflow");
	const length = 20 + 32 * entityCount + 36 * cameraCount;
	if (b.length < length) throw Error("truncated record");
	if (b.length > length) throw Error("trailing bytes");
	return {
		version: b[0],
		flags: b[1],
		reserved: b.readUInt16LE(2),
		manifestRevision: b.readUInt32LE(4),
		timestampUs: b.readBigUInt64LE(8),
		entityCount,
		cameraCount,
	};
}

for (const frame of [vectors.keyframe, vectors.delta]) {
	test(frame.file, () => {
		const b = read(frame.file);
		expect(b.length).toBe(frame.bytes);
		expect(header(b)).toEqual({ ...frame.header, timestampUs: BigInt(frame.header.timestampUs) });
		expect(frame.header).toMatchObject({
			flags: Number(frame === vectors.keyframe),
			reserved: 0,
			manifestRevision: manifest.revision,
			entityCount: frame.entities.length,
			cameraCount: frame.cameras.length,
		});
		function pose(offset: number, expected: (typeof frame.entities)[number] | (typeof frame.cameras)[number]) {
			expect([0, 4, 8].map((i) => b.readFloatLE(offset + i))).toEqual(expected.pos);
			const q = [0, 2, 4, 6].map((i) => b.readInt16LE(offset + 12 + i));
			expect(q).toEqual(expected.quatI16);
			const norm = Math.hypot(...q);
			for (const [i, value] of q.entries()) {
				const unit = expected.quat[i];
				expect(value / norm).toBeCloseTo(unit, 12);
				expect(Math.sign(unit) * Math.round(Math.abs(unit) * 32767)).toBe(value);
			}
		}
		let offset = 20;
		for (const e of frame.entities) {
			expect(b.readUInt32LE(offset)).toBe(e.entityId);
			pose(offset + 4, e);
			expect(b.readFloatLE(offset + 24)).toBe(e.uniformScale);
			expect(b.readUInt32LE(offset + 28)).toBe(e.flags);
			offset += 32;
		}
		for (const c of frame.cameras) {
			expect(b.readUInt16LE(offset)).toBe(c.cameraIndex);
			expect(b.readUInt16LE(offset + 2)).toBe(c.flags);
			pose(offset + 4, c);
			expect([24, 28, 32].map((i) => b.readFloatLE(offset + i))).toEqual([c.fovDeg, c.near, c.far]);
			offset += 36;
		}
		expect(offset).toBe(b.length);
	});
}

for (const { reason, hex, file } of vectors.invalid) {
	test(reason, () => {
		const data = hex !== undefined ? Buffer.from(hex, "hex") : read(file);
		if (hex !== undefined) expect(data.toString("hex")).toBe(hex);
		else expect(data.length).toBe(20 + 32 * data.readUInt16LE(16) + 36 * data.readUInt16LE(18));
		expect(() => header(data)).toThrow(reason);
	});
}
