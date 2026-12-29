import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { Duration } from "@moq/clock";
import { Manual } from "@moq/clock/test";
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
	for (const [axis, value] of [1, 0.5, 0].entries()) expect(view?.pos[axis]).toBeCloseTo(value, 12);
	controller.apply(delta(), 120);
	expect(controller.activeCamera).toBe("arm/wrist");
});

test("carries manual selection and permitted free-camera pose across revisions", () => {
	const first = manifestSchema.parse(manifest);
	const previous = new CameraController(first);
	previous.apply(keyframe(), 10);
	previous.selectCamera("arm/wrist");
	const selected = new CameraController({ ...first, revision: first.revision + 1 });
	selected.adoptInteraction(previous);
	expect(selected.activeCamera).toBe("arm/wrist");

	previous.selectCamera();
	previous.setFreeCam(true);
	previous.moveFreeCam([1, 2, 3], [0, 0.5, 0, 0.5]);
	const pose = previous.view;
	const free = new CameraController({ ...first, revision: first.revision + 2 });
	free.adoptInteraction(previous);
	expect(free.freeCam).toBe(true);
	expect(free.view.pos).toEqual(pose.pos);
	expect(free.view.quat).toEqual(pose.quat);

	const locked = new CameraController({
		...first,
		revision: first.revision + 3,
		cameraPolicy: { ...first.cameraPolicy, allowFreeCam: false },
	});
	locked.adoptInteraction(previous);
	expect(locked.freeCam).toBe(false);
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

test("director cuts snap only the newly selected camera and retain targets omitted by later deltas", () => {
	const c = new CameraController(manifestSchema.parse(manifest));
	const key = keyframe();
	c.apply(key, 0);
	const cut = delta();
	cut.cameras[0].flags = 1;
	cut.cameras.push({ ...key.cameras[0], flags: 0 });
	c.apply(cut, 50);
	expect(c.activeCamera).toBe("rover/front");
	expect(c.update(50).pos).toEqual(cut.cameras[0].pos);
	expect(c.worldTransform(4).pos[2]).toBe(1);
	c.update(60);
	expect(c.worldTransform(4).pos[2]).toBeCloseTo(0.9625);
	c.apply({ ...cut, timestampUs: cut.timestampUs + 1n, cameras: [], entities: [] }, 61);
	c.update(110);
	expect(c.worldTransform(4).pos[2]).toBe(0.875);
	c.setFreeCam(true);
	c.moveFreeCam([100, -100, -100]);
	expect(c.view.pos).toEqual([5, 0, -5]);
	c.selectCamera();
	expect(c.followingDirector).toBe(true);
});

test("a new keyframe removes stale records and broken groups cannot contribute deltas", () => {
	const c = new CameraController(manifestSchema.parse(manifest));
	const key = keyframe();
	key.entities.push({ ...key.entities[0], entityId: 1, flags: 0 });
	c.apply(key, 10);
	expect(c.visibility.get(1)).toBe(false);
	c.apply({ ...keyframe(), timestampUs: key.timestampUs + 1n, cameras: [] }, 20);
	expect(c.visibility.has(1)).toBe(false);
	expect(c.worldTransform(1).pos).toEqual([1, 0, 0]);
	expect(c.cameraView("rover/front").pos).toEqual([-2, 0.5, 0.75]);
	expect(() => c.apply(delta(), 30)).toThrow("camera");
	expect(c.ready).toBe(false);
	expect(c.apply({ ...delta(), cameras: [] }, 40)).toBe(false);
});

test("poses interpolate on the installed clock", async () => {
	const clock = new Manual();
	const installed = clock.install();
	try {
		const c = new CameraController(manifestSchema.parse(manifest));
		c.apply(keyframe());
		await clock.advance(Duration.secs(1));
		c.apply(delta());
		const from = c.worldTransform(4).pos;
		c.update();
		expect(c.worldTransform(4).pos).toEqual(from);
		await clock.advance(Duration.secs(1));
		c.update();
		expect(c.worldTransform(4).pos).not.toEqual(from);
	} finally {
		installed.close();
	}
});
