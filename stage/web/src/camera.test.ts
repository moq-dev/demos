import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import manifest from "../../fixtures/manifest.json" with { type: "json" };
import { CameraController } from "./camera.ts";
import { decodeState, manifestSchema } from "./wire.ts";

const keyframe = () => decodeState(readFileSync(new URL("../../fixtures/state-keyframe.bin", import.meta.url)));
const delta = () => decodeState(readFileSync(new URL("../../fixtures/state-delta.bin", import.meta.url)));

test("keyframe defines streamed world poses and deltas retain omitted targets", () => {
	const controller = new CameraController(manifestSchema.parse(manifest));
	expect(controller.apply(delta(), 10)).toBe(false);
	expect(controller.apply(keyframe(), 20)).toBe(true);
	controller.update(100);
	expect(controller.worldTransform(2).pos).toEqual([1, 0.5, 0]);
	expect(controller.apply(delta(), 120)).toBe(true);
	controller.update(200);
	expect(controller.worldTransform(4).pos).toEqual([-2, 0, 0.875]);
});

test("manifest policy locks free camera and camera changes do not compound attachment offsets", () => {
	const parsed = manifestSchema.parse(manifest);
	parsed.cameraPolicy.allowFreeCam = false;
	const controller = new CameraController(parsed);
	controller.setFreeCam(true);
	expect(controller.freeCam).toBe(false);
	controller.apply(keyframe(), 10);
	controller.selectCamera("arm/wrist");
	const view = controller.update(100);
	expect(view?.pos).toEqual([1, 0.5, 0]);
	controller.apply(delta(), 120);
	expect(controller.activeCamera).toBe("arm/wrist");
});

test("rejects parent cycles and wrong-revision deltas", () => {
	const invalid = structuredClone(manifest);
	invalid.entities[0].parentId = invalid.entities[1].id;
	expect(() => manifestSchema.parse(invalid)).toThrow("cycle");
	const controller = new CameraController(manifestSchema.parse(manifest));
	const frame = delta();
	frame.manifestRevision++;
	expect(controller.apply(frame)).toBe(false);
});
