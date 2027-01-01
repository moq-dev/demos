import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { Duration } from "@moq/clock";
import { Manual } from "@moq/clock/test";
import * as fc from "fast-check";
import manifest from "../../fixtures/manifest.json" with { type: "json" };
import { CameraController } from "./camera.ts";
import { decodeState, manifestSchema, type StateCamera, type StateEntity } from "./wire.ts";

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

test("a viewer that draws only on changes always shows the current scene, and repeated state draws nothing", () => {
	const scene = manifestSchema.parse(manifest);
	const streamed = scene.entities.filter(({ kind }) => kind === "dynamic" || kind === "robot").map(({ id }) => id);
	const pose = fc.record({
		pos: fc.constantFrom<[number, number, number][]>([0, 0, 0], [1, 0, 0], [0, 2, -1]),
		quat: fc.constantFrom<[number, number, number, number][]>([0, 0, 0, 1], [0, 1, 0, 0]),
		quatI16: fc.constant<[number, number, number, number]>([0, 0, 0, 0]),
		flags: fc.nat(1),
	});
	const entity = (entityId: number) =>
		fc
			.record({ pose, uniformScale: fc.constantFrom(1, 2) })
			.map(({ pose, uniformScale }): StateEntity => ({ entityId, ...pose, uniformScale }));
	const camera = (cameraIndex: number) =>
		fc
			.record({ pose, fovDeg: fc.constantFrom(60, 90), near: fc.constantFrom(0.125, 0.25) })
			.map(({ pose, fovDeg, near }): StateCamera => ({ cameraIndex, ...pose, fovDeg, near, far: 100 }));
	const cameras = fc
		.tuple(fc.option(camera(0)), fc.option(camera(1)))
		.map((all) => all.filter((item) => item !== null))
		.map((all) => all.map((item, i) => (i ? { ...item, flags: 0 } : item)));
	const state = (key: boolean) =>
		fc.record({
			flags: fc.constant(Number(key)),
			entities: key
				? fc.tuple(...streamed.map(entity))
				: fc.subarray(streamed).chain((ids) => fc.tuple(...ids.map(entity))),
			cameras,
		});
	/** Repeat the last keyframe with one field changed, which random frames rarely do. */
	const edit = fc.record({ edit: fc.constantFrom("scale", "flags", "fov", "near", "director", "drop") });
	const step = fc.record({
		wait: fc.constantFrom(0, 10, 30, 100),
		act: fc.oneof(
			{ weight: 4, arbitrary: fc.oneof(state(true), state(false)) },
			{ weight: 4, arbitrary: edit },
			{ weight: 1, arbitrary: fc.constantFrom(undefined, ...scene.cameras.map(({ id }) => id)) },
			{ weight: 1, arbitrary: fc.boolean() },
			{ weight: 1, arbitrary: fc.tuple(fc.constantFrom(-9, 0, 1), fc.constantFrom(0, 1)) },
		),
	});
	let drawn = 0;
	let rested = 0;
	fc.assert(
		fc.property(fc.array(step, { maxLength: 20 }), (steps) => {
			const c = new CameraController(scene);
			const look = (at: number) => {
				const { pos, quat, fovDeg, near, far } = c.update(at);
				const poses = scene.entities.flatMap(({ id }) => {
					const { pos, quat, uniformScale } = c.worldTransform(id);
					return [...pos, ...quat, uniformScale, Number(c.visibility.get(id) ?? true)];
				});
				return [...pos, ...quat, fovDeg, near, far, ...poses];
			};
			let dirty = false;
			c.onChange = () => {
				dirty = true;
			};
			let at = 0;
			let timestampUs = 0n;
			let shown = look(at);
			const pass = (ms: number) => {
				for (const end = at + ms; at <= end; at += 10) {
					if (dirty) {
						shown = look(at);
						dirty = c.moving;
						drawn++;
					} else {
						const current = look(at);
						// Interpolating between equal rotations may round.
						expect(current.every((value, i) => Math.abs(value - shown[i]) < 1e-12)).toBe(true);
						rested++;
					}
				}
			};
			const send = (frame: { flags: number; entities: StateEntity[]; cameras: StateCamera[] }) => {
				timestampUs++;
				const { revision } = scene;
				try {
					c.apply({ ...frame, version: 1, keyframe: frame.flags === 1, manifestRevision: revision, timestampUs }, at);
				} catch {
					// A delta for a camera its keyframe left out. The next keyframe recovers.
				}
			};
			let key: Parameters<typeof send>[0] | undefined;
			for (const { wait, act } of steps) {
				if (Array.isArray(act)) c.moveFreeCam([act[0], 0, 0], act[1] ? [0, 1, 0, 0] : undefined);
				else if (typeof act === "boolean") c.setFreeCam(act);
				else if (typeof act !== "object") c.selectCamera(act);
				else if ("edit" in act) {
					if (!key) continue;
					key = structuredClone(key);
					const [entity] = key.entities;
					const camera = key.cameras[0];
					if (act.edit === "scale") entity.uniformScale = 3 - entity.uniformScale;
					else if (act.edit === "flags") entity.flags = 1 - entity.flags;
					else if (act.edit === "drop") key.cameras.shift();
					else if (camera && act.edit === "fov") camera.fovDeg = 150 - camera.fovDeg;
					else if (camera && act.edit === "near") camera.near = 0.375 - camera.near;
					else if (camera) camera.flags = 1 - camera.flags;
					send(key);
				} else {
					send(act);
					key = act.flags ? act : undefined;
				}
				pass(wait);
			}
			if (!key || !c.ready) return;
			pass(100);
			send({ flags: 0, entities: [], cameras: [] });
			send({ ...key, entities: structuredClone(key.entities) });
			expect(dirty).toBe(false);
			expect(c.moving).toBe(false);
		}),
		{ numRuns: Number(process.env.FUZZ_CASES || 256), seed: Number(process.env.FUZZ_SEED || 1) },
	);
	expect(Math.min(drawn, rested)).toBeGreaterThan(100);
});
