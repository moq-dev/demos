import { expect, test } from "bun:test";
import { deepStrictEqual } from "node:assert/strict";
import { readFileSync } from "node:fs";
import commands from "../../fixtures/control.json";
import manifest from "../../fixtures/manifest.json";
import vectors from "../../fixtures/state-vectors.json";
import status from "../../fixtures/status.json";
import { controlSchema, decodeState, encodeState, manifestSchema, statusSchema } from "./wire.ts";

const read = (file: string) => readFileSync(new URL(`../../fixtures/${file}`, import.meta.url));
const scene = manifestSchema.parse(manifest);
for (const vector of [vectors.keyframe, vectors.delta]) {
	test(`round trip ${vector.file} byte for byte`, () => {
		const bytes = read(vector.file);
		const frame = decodeState(bytes, scene);
		expect(frame.keyframe).toBe(vector === vectors.keyframe);
		expect(frame.timestampUs).toBe(BigInt(vector.header.timestampUs));
		expect(frame.manifestRevision).toBe(vector.header.manifestRevision);
		const expected = [...vector.entities, ...vector.cameras];
		const records = [...frame.entities, ...frame.cameras];
		expect(records.length).toBe(expected.length);
		for (const [i, { quat, ...record }] of records.entries()) {
			const { quat: unit, ...fields } = expected[i];
			deepStrictEqual(record, fields);
			for (const [j, value] of unit.entries()) expect(quat[j]).toBeCloseTo(value, 12);
		}
		expect(encodeState(frame)).toEqual(new Uint8Array(bytes));
	});
}
for (const [index, row] of vectors.invalid.entries()) {
	test(`reject hostile vector ${index} · ${row.reason}`, () => {
		const bytes = row.file ? read(row.file) : Buffer.from(row.hex ?? "", "hex");
		expect(() => decodeState(bytes, scene)).toThrow();
	});
}
test("strict snapshots and commands", () => {
	deepStrictEqual(statusSchema.parse(status), status);
	for (const command of commands) {
		deepStrictEqual(controlSchema.parse(command), command);
		for (const edit of [
			{ extra: true },
			{ timestamps: [] },
			{ timestamps: [{ label: "sent", ts: 0.5 }] },
			{ sequence: Number.MAX_SAFE_INTEGER + 1 },
		]) {
			expect(controlSchema.safeParse({ ...command, ...edit }).success).toBe(false);
		}
	}
	expect(statusSchema.safeParse({ ...status, agents: { arm: { mode: "piloted" } } }).success).toBe(false);
	expect(manifestSchema.safeParse({ ...manifest, revision: 0 }).success).toBe(false);
	for (const key of ["coarse", "fine"] as const) {
		const invalid = structuredClone(manifest);
		invalid.assets.panel.lods[key].bytes = (key === "coarse" ? 4 : 24) * 1024 * 1024 + 1;
		expect(manifestSchema.safeParse(invalid).success).toBe(false);
	}
	const invalid = structuredClone(manifest);
	invalid.assets.bay.lods.coarse.track = "assets/wrong";
	expect(manifestSchema.safeParse(invalid).success).toBe(false);
});

test("compares agent workspace bounds structurally regardless of key order", () => {
	const reordered = structuredClone(manifest);
	const arm = reordered.entities.find((e) => e.controllable?.agentId === "arm");
	const bounds = arm?.controllable?.bounds;
	if (!arm || !bounds) throw new Error("expected controllable arm with bounds");
	const second = structuredClone(arm);
	second.id = 999;
	second.name = "arm_tip";
	second.controllable = {
		agentId: "arm",
		kind: "ik_target",
		bounds: { max: [...bounds.max], min: [...bounds.min] } as typeof bounds,
	};
	reordered.entities.push(second);
	expect(manifestSchema.safeParse(reordered).success).toBe(true);

	const mismatched = structuredClone(reordered);
	const mismatchedSecond = mismatched.entities.find((e) => e.id === 999);
	if (!mismatchedSecond?.controllable) throw new Error("expected second arm entity");
	mismatchedSecond.controllable.bounds = {
		min: [...bounds.min],
		max: [bounds.max[0] + 1, bounds.max[1], bounds.max[2]],
	};
	expect(manifestSchema.safeParse(mismatched).success).toBe(false);

	const missing = structuredClone(reordered);
	const missingSecond = missing.entities.find((e) => e.id === 999);
	if (!missingSecond?.controllable) throw new Error("expected second arm entity");
	delete missingSecond.controllable.bounds;
	expect(manifestSchema.safeParse(missing).success).toBe(false);
});
