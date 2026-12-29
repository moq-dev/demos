import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import manifest from "../../fixtures/manifest.json" with { type: "json" };
import { sha256, validateAsset } from "./assets.ts";

test("hashes fixture bytes with the browser fallback", async () => {
	const bytes = readFileSync(new URL("../../fixtures/coarse.spz", import.meta.url));
	const ref = manifest.assets.bay.lods.coarse;
	expect(sha256(bytes)).toBe(ref.sha256);
	await validateAsset(ref, bytes, "spz");
	expect(validateAsset(ref, new Uint8Array(bytes).subarray(1), "spz")).rejects.toThrow("byte length");
});

test("rejects external GLB resources before parsing", async () => {
	const bytes = new Uint8Array(20 + 8 + 40);
	const view = new DataView(bytes.buffer);
	view.setUint32(0, 0x46546c67, true);
	view.setUint32(4, 2, true);
	view.setUint32(8, bytes.length, true);
	view.setUint32(12, 40, true);
	view.setUint32(16, 0x4e4f534a, true);
	new TextEncoder().encodeInto('{"buffers":[{"uri":"x.bin"}]}'.padEnd(32, " "), bytes.subarray(20));
	const ref = { ...manifest.assets.panel.lods.coarse, bytes: bytes.length };
	ref.sha256 = sha256(bytes);
	await expect(validateAsset(ref, bytes, "glb")).rejects.toThrow("external GLB");
});
