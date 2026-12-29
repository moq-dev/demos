import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import * as Moq from "@moq/net";
import { Object3D } from "three";
import chunks from "../../fixtures/chunks.json";
import manifest from "../../fixtures/manifest.json" with { type: "json" };
import { AssetLoader, sha256, validateAsset } from "./assets.ts";
import { CameraController } from "./camera.ts";
import { StageRenderer } from "./renderer.ts";
import { manifestSchema } from "./wire.ts";

test("hashes fixture bytes with the browser fallback", async () => {
	const bytes = readFileSync(new URL("../../fixtures/coarse.spz", import.meta.url));
	const ref = manifest.assets.bay.lods.coarse;
	expect(sha256(bytes)).toBe(ref.sha256);
	await validateAsset(ref, bytes, "spz");
	await expect(validateAsset(ref, new Uint8Array(bytes).subarray(1), "spz")).rejects.toThrow("byte length");
	bytes[0] ^= 1;
	await expect(validateAsset(ref, bytes, "spz")).rejects.toThrow("SHA-256");
});

test("rejects external GLB resources before parsing", async () => {
	const bytes = new Uint8Array(20 + 8 + 40);
	const view = new DataView(bytes.buffer);
	view.setUint32(0, 0x46546c67, true);
	view.setUint32(4, 2, true);
	view.setUint32(8, bytes.length, true);
	view.setUint32(12, 40, true);
	view.setUint32(16, 0x4e4f534a, true);
	new TextEncoder().encodeInto('{"buffers":[{"uri":"x.bin"}]}'.padEnd(40, " "), bytes.subarray(20));
	const ref = { ...manifest.assets.panel.lods.coarse, bytes: bytes.length };
	ref.sha256 = sha256(bytes);
	await expect(validateAsset(ref, bytes, "glb")).rejects.toThrow("external GLB");
});

const time = Moq.Time.Timestamp.fromMicros;
function publish(broadcast: Moq.Broadcast.Producer, name: string, frames: Uint8Array[]) {
	const track = broadcast.createTrack(name, { timescale: Moq.Time.Timescale.MICRO });
	if (!track) throw new Error(name);
	const group = track.appendGroup({ payload: frames[0], timestamp: time(1) });
	for (let i = 1; i < frames.length; i++) group.writeFrame({ payload: frames[i], timestamp: time(i + 1) });
	group.finish();
	track.finish();
}

test("chunked tracks upgrade a proxy through both GLBs and preserve attachments", async () => {
	const scene = manifestSchema.parse(manifest);
	const panel = scene.entities.find((e) => e.assetId === "panel");
	if (!panel) throw new Error("Missing panel");
	panel.proxyBox = scene.bounds;
	delete scene.environment.splatAssetId;
	delete scene.assets.bay;
	const broadcast = new Moq.Broadcast.Producer();
	for (const level of ["coarse", "fine"] as const) {
		const bytes = readFileSync(new URL(`../../fixtures/${level}.glb`, import.meta.url));
		let offset = 0;
		const frames = chunks[`${level}.glb`].map((length) => {
			const part = bytes.subarray(offset, offset + length);
			offset += length;
			return part;
		});
		publish(broadcast, manifest.assets.panel.lods[level].track, frames);
	}
	const shared = new Map<string, Uint8Array>();
	const loader = new AssetLoader(broadcast, scene, () => {}, shared);
	const renderer = new StageRenderer(new CameraController(scene));
	const anchor = renderer.entityObject(panel.id);
	if (!anchor) throw new Error("Missing entity");
	const attachment = new Object3D();
	anchor.add(attachment);
	let previous = anchor.children[0];
	const levels: string[] = [];
	try {
		await loader.stream(
			async (id, loaded) => {
				await renderer.setAsset(id, loaded);
				expect(renderer.entityObject(panel.id)).toBe(anchor);
				expect(attachment.parent).toBe(anchor);
				const model = anchor.children.find((child) => child !== attachment);
				if (!model) throw new Error("Missing geometry");
				expect(previous.parent).toBeNull();
				previous = model;
				levels.push(loaded.level);
			},
			(_, err) => {
				throw err;
			},
		);
		expect(levels).toEqual(["coarse", "fine"]);
		loader.close();
		const replacement = new AssetLoader(broadcast, scene, () => {}, shared);
		try {
			expect((await replacement.load("panel", "fine")).bytes).toEqual(
				readFileSync(new URL("../../fixtures/fine.glb", import.meta.url)),
			);
		} finally {
			replacement.close();
		}
	} finally {
		loader.close();
		renderer.close();
		broadcast.close();
	}
});

test("a file shared by both levels is final on its first load", async () => {
	const scene = manifestSchema.parse(manifest);
	delete scene.environment.splatAssetId;
	delete scene.assets.bay;
	const { lods } = scene.assets.panel;
	lods.fine = lods.coarse ?? lods.fine;
	const broadcast = new Moq.Broadcast.Producer();
	const bytes = readFileSync(new URL("../../fixtures/coarse.glb", import.meta.url));
	publish(broadcast, lods.fine.track, [bytes]);
	const loader = new AssetLoader(broadcast, scene);
	const levels: string[] = [];
	try {
		await loader.stream(
			async (_, { level }) => {
				levels.push(level);
			},
			(_, error) => {
				throw error;
			},
		);
		expect(levels).toEqual(["fine"]);
	} finally {
		loader.close();
		broadcast.close();
	}
});

for (const length of [0, 42, 44, 65537]) {
	test(`reject invalid immutable group of ${length} bytes`, async () => {
		const broadcast = new Moq.Broadcast.Producer();
		const loader = new AssetLoader(broadcast, manifestSchema.parse(manifest));
		try {
			publish(broadcast, manifest.assets.bay.lods.coarse.track, [new Uint8Array(length)]);
			await expect(loader.load("bay", "coarse")).rejects.toThrow(length === 42 ? "Incomplete" : "Invalid asset chunk");
		} finally {
			loader.close();
			broadcast.close();
		}
	});
}
