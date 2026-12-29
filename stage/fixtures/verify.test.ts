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
	if ((b[1] & ~1) !== 0) throw Error("unknown header flag bits");
	const reserved = b.readUInt16LE(2);
	if (reserved !== 0) throw Error("non-zero reserved bits");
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
		reserved,
		manifestRevision: b.readUInt32LE(4),
		timestampUs: b.readBigUInt64LE(8),
		entityCount,
		cameraCount,
	};
}

const knownEntities = new Set(manifest.entities.map((entity) => entity.id));

function finite(value: number, field: string) {
	if (!Number.isFinite(value)) throw Error(`non-finite ${field}`);
	return value;
}

function pose(b: Buffer, offset: number, kind: string) {
	const pos = [4, 8, 12].map((i) => finite(b.readFloatLE(offset + i), `${kind} position`));
	const quatI16 = [16, 18, 20, 22].map((i) => b.readInt16LE(offset + i));
	if (quatI16.includes(-32768)) throw Error(`${kind} quatI16 contains -32768`);
	const norm = Math.hypot(...quatI16);
	if (norm === 0) throw Error(`${kind} zero quaternion`);
	return { pos, quatI16, quat: quatI16.map((value) => value / norm) };
}

function decode(b: Buffer) {
	const parsed = header(b);
	const entities = [];
	const entityIds = new Set<number>();
	let offset = 20;
	for (let i = 0; i < parsed.entityCount; i++, offset += 32) {
		const entityId = b.readUInt32LE(offset);
		if (!knownEntities.has(entityId)) throw Error("unknown entityId");
		if (entityIds.has(entityId)) throw Error("duplicate entityId");
		entityIds.add(entityId);
		const uniformScale = finite(b.readFloatLE(offset + 24), "uniformScale");
		if (uniformScale <= 0) throw Error("uniformScale <= 0");
		const flags = b.readUInt32LE(offset + 28);
		if (flags & ~1) throw Error("unknown entity flag bits");
		entities.push({ entityId, ...pose(b, offset, "entity"), uniformScale, flags });
	}
	const cameras = [];
	const cameraIndices = new Set<number>();
	for (let i = 0; i < parsed.cameraCount; i++, offset += 36) {
		const cameraIndex = b.readUInt16LE(offset);
		if (cameraIndex >= manifest.cameras.length) throw Error("unknown cameraIndex");
		if (cameraIndices.has(cameraIndex)) throw Error("duplicate cameraIndex");
		cameraIndices.add(cameraIndex);
		const flags = b.readUInt16LE(offset + 2);
		if (flags & ~1) throw Error("unknown camera flag bits");
		const fovDeg = finite(b.readFloatLE(offset + 24), "fovDeg");
		const near = finite(b.readFloatLE(offset + 28), "near");
		const far = finite(b.readFloatLE(offset + 32), "far");
		if (fovDeg <= 0) throw Error("fovDeg <= 0");
		if (fovDeg >= 180) throw Error("fovDeg >= 180");
		if (near <= 0) throw Error("near <= 0");
		if (near >= far) throw Error("near >= far");
		cameras.push({ cameraIndex, flags, ...pose(b, offset, "camera"), fovDeg, near, far });
	}
	return { header: parsed, entities, cameras };
}

for (const frame of [vectors.keyframe, vectors.delta]) {
	test(frame.file, () => {
		const b = read(frame.file);
		expect(b.length).toBe(frame.bytes);
		const decoded = decode(b);
		expect(decoded.header).toEqual({ ...frame.header, timestampUs: BigInt(frame.header.timestampUs) });
		expect(frame.header).toMatchObject({
			flags: Number(frame === vectors.keyframe),
			reserved: 0,
			manifestRevision: manifest.revision,
			entityCount: frame.entities.length,
			cameraCount: frame.cameras.length,
		});
		const expected = [...frame.entities, ...frame.cameras];
		for (const [i, record] of [...decoded.entities, ...decoded.cameras].entries()) {
			const { quat, ...fields } = record;
			const { quat: unit, ...golden } = expected[i];
			expect(fields).toEqual(golden);
			for (const [j, value] of unit.entries()) {
				expect(quat[j]).toBeCloseTo(value, 12);
				expect(Math.sign(value) * Math.round(Math.abs(value) * 32767)).toBe(record.quatI16[j]);
			}
		}
	});
}

function fromHex(hex: string) {
	const bytes = Buffer.from(hex, "hex");
	expect(bytes.toString("hex")).toBe(hex);
	return bytes;
}

function materialize({ hex, file }: (typeof vectors.invalid)[number]) {
	if (hex !== undefined) return fromHex(hex);
	if (file === undefined) throw Error("invalid vector has no payload");
	const data = read(file);
	expect(data.length).toBe(20 + 32 * data.readUInt16LE(16) + 36 * data.readUInt16LE(18));
	return data;
}

for (const [index, row] of vectors.invalid.entries()) {
	test(`invalid state ${index} — ${row.reason}`, () => {
		const data = materialize(row);
		expect(() => decode(data)).toThrow(new Error(row.reason));
	});
}
