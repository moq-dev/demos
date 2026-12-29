import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import manifest from "../../fixtures/manifest.json" with { type: "json" };
import { decodeState, manifestSchema } from "./wire.ts";

test("decodes both Stage fixture frames and rejects hostile lengths", () => {
	const key = decodeState(readFileSync(new URL("../../fixtures/state-keyframe.bin", import.meta.url)));
	const delta = decodeState(readFileSync(new URL("../../fixtures/state-delta.bin", import.meta.url)));
	expect(key.keyframe).toBe(true);
	expect(key.entities).toHaveLength(4);
	expect(delta.keyframe).toBe(false);
	expect(delta.entities[0]?.entityId).toBe(4);
	expect(() => decodeState(new Uint8Array(19))).toThrow("truncated");
	const parsed = manifestSchema.parse(manifest);
	expect(parsed.cameraPolicy.defaultCamera).toBe("director");
});

test("rejects invalid manifest references and asset sizes", () => {
	const invalid = structuredClone(manifest) as typeof manifest;
	invalid.assets.panel.lods.fine.bytes = 25 * 1024 * 1024;
	expect(() => manifestSchema.parse(invalid)).toThrow();
});
