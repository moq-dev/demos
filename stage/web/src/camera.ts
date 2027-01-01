import { Quaternion, Vector3 } from "three";
import { nowMs } from "./time.ts";
import type { Box, Manifest, StateCamera, StateEntity, StateFrame } from "./wire.ts";

export type Vec3 = [number, number, number];
export type Quat = [number, number, number, number];

export interface Pose {
	pos: Vec3;
	quat: Quat;
	uniformScale: number;
}

export interface CameraView extends Pose {
	fovDeg: number;
	near: number;
	far: number;
}

const identity: Pose = { pos: [0, 0, 0], quat: [0, 0, 0, 1], uniformScale: 1 };

export function compose(parent: Pose, local: Pose): Pose {
	const q = new Quaternion(...parent.quat);
	const pos = new Vector3(...local.pos)
		.multiplyScalar(parent.uniformScale)
		.applyQuaternion(q)
		.add(new Vector3(...parent.pos));
	return {
		pos: pos.toArray(),
		quat: q
			.multiply(new Quaternion(...local.quat))
			.normalize()
			.toArray(),
		uniformScale: parent.uniformScale * local.uniformScale,
	};
}

export function slerp(a: Quat, b: Quat, t: number): Quat {
	return new Quaternion(...a).slerp(new Quaternion(...b), t).toArray();
}

function interpolate(a: Pose, b: Pose, t: number): Pose {
	if (t >= 1) return b;
	return {
		pos: new Vector3(...a.pos).lerp(new Vector3(...b.pos), t).toArray(),
		quat: slerp(a.quat, b.quat, t),
		uniformScale: a.uniformScale + t * (b.uniformScale - a.uniformScale),
	};
}

function clamp(value: number, bounds: Box | undefined, axis: number): number {
	return bounds ? Math.min(bounds.max[axis], Math.max(bounds.min[axis], value)) : value;
}

const equal = (a: readonly number[], b: readonly number[]) => a.every((value, i) => value === b[i]);

function sameEntity(a: StateEntity | undefined, b: StateEntity): boolean {
	return (
		!!a && equal(a.pos, b.pos) && equal(a.quat, b.quat) && a.uniformScale === b.uniformScale && a.flags === b.flags
	);
}

function sameCamera(a: StateCamera | undefined, b: StateCamera): boolean {
	return (
		!!a &&
		equal(a.pos, b.pos) &&
		equal(a.quat, b.quat) &&
		a.fovDeg === b.fovDeg &&
		a.near === b.near &&
		a.far === b.far &&
		a.flags === b.flags
	);
}

/** State-aware camera and entity pose controller shared by the renderer and future teleop UI. */
export class CameraController {
	readonly visibility = new Map<number, boolean>();
	readonly #definitions = new Map<number, Manifest["entities"][number]>();
	#targets = new Map<number, StateEntity>();
	#cameras = new Map<number, StateCamera>();
	#fromEntities = new Map<number, Pose>();
	#fromCameras = new Map<number, Pose>();
	#world = new Map<number, Pose>();
	#lastAt = 0;
	#timestamp?: bigint;
	#factor = 1;
	#director?: number;
	#manual?: string;
	#free?: CameraView;
	#ready = false;
	#moving = false;
	wasdCaptured = false;
	/**
	 * Called when the view or a pose changes. State that repeats the current scene does not count.
	 * @internal The renderer drawing this controller owns it.
	 */
	onChange?: () => void;

	constructor(readonly manifest: Manifest) {
		for (const entity of manifest.entities) this.#definitions.set(entity.id, entity);
	}
	get ready() {
		return this.#ready;
	}
	/** @internal Whether poses are still interpolating towards their latest state, so the next draw will differ. */
	get moving() {
		return this.#moving;
	}
	get activeCamera() {
		return (
			this.#manual ??
			(this.#director === undefined
				? this.manifest.cameraPolicy.defaultCamera
				: this.manifest.cameras[this.#director].id)
		);
	}
	get followingDirector() {
		return !this.#manual && !this.#free;
	}
	get freeCam() {
		return !!this.#free;
	}
	get view() {
		return this.#free ?? this.cameraView(this.activeCamera);
	}

	selectCamera(id?: string) {
		if (id !== undefined && !this.manifest.cameras.some((camera) => camera.id === id))
			throw new Error("Unknown camera");
		this.#manual = id;
		this.#free = undefined;
		this.onChange?.();
	}
	setFreeCam(enabled: boolean) {
		if (!enabled) {
			this.#free = undefined;
			this.onChange?.();
			return;
		}
		if (!this.manifest.cameraPolicy.allowFreeCam || this.#free) return;
		this.#free = { ...this.view };
		this.moveFreeCam([0, 0, 0]);
		this.onChange?.();
	}
	moveFreeCam(delta: Vec3, quat?: Quat) {
		if (!this.#free) return;
		const bounds = this.manifest.cameraPolicy.freeCamBounds;
		const pos = this.#free.pos.map((v, i) => clamp(v + delta[i], bounds, i)) as Vec3;
		const changed = !equal(pos, this.#free.pos) || (!!quat && !equal(quat, this.#free.quat));
		this.#free.pos = pos;
		if (quat) this.#free.quat = quat;
		if (changed) this.onChange?.();
	}
	/** Carry visitor-selected controls across an immutable manifest revision. */
	adoptInteraction(previous: CameraController) {
		if (previous.#manual && this.manifest.cameras.some((camera) => camera.id === previous.#manual)) {
			this.#manual = previous.#manual;
		}
		if (previous.#free && this.manifest.cameraPolicy.allowFreeCam) {
			const pose = previous.#free;
			this.#free = {
				pos: pose.pos.map((value, axis) => clamp(value, this.manifest.cameraPolicy.freeCamBounds, axis)) as Vec3,
				quat: [...pose.quat] as Quat,
				uniformScale: pose.uniformScale,
				fovDeg: pose.fovDeg,
				near: pose.near,
				far: pose.far,
			};
		}
	}
	invalidateGroup() {
		this.#ready = false;
	}

	/** Treat an entire invalid delta as a gap. No mutation until all references and flags agree. */
	apply(frame: StateFrame, at = nowMs()) {
		if (frame.manifestRevision !== this.manifest.revision || (!frame.keyframe && !this.#ready)) return false;
		if (this.#timestamp !== undefined && frame.timestampUs <= this.#timestamp) return false;
		const wasReady = this.#ready;
		this.#ready = false;
		const next = frame.keyframe ? new Map<number, StateEntity>() : this.#targets;
		for (const entity of frame.entities) {
			if (!this.#definitions.has(entity.entityId) || (!frame.keyframe && !next.has(entity.entityId)))
				throw new Error("Unexpected streamed entity");
			if (frame.keyframe) next.set(entity.entityId, entity);
		}
		if (frame.keyframe)
			for (const { id, kind } of this.manifest.entities) {
				if ((kind === "dynamic" || kind === "robot") && !next.has(id)) throw new Error("Incomplete keyframe");
			}
		const cameras = frame.keyframe ? new Map<number, StateCamera>() : new Map(this.#cameras);
		for (const camera of frame.cameras) {
			if (!this.manifest.cameras[camera.cameraIndex] || (!frame.keyframe && !cameras.has(camera.cameraIndex)))
				throw new Error("Unexpected streamed camera");
			cameras.set(camera.cameraIndex, camera);
		}
		let director: number | undefined;
		for (const c of cameras.values())
			if (c.flags) {
				if (director !== undefined) throw new Error("Conflicting director selection");
				director = c.cameraIndex;
			}

		// The first keyframe after a gap also lets video feeds start, even if nothing moved.
		const changed =
			!wasReady ||
			director !== this.#director ||
			next.size !== this.#targets.size ||
			cameras.size !== this.#cameras.size ||
			frame.entities.some((entity) => !sameEntity(this.#targets.get(entity.entityId), entity)) ||
			frame.cameras.some((camera) => !sameCamera(this.#cameras.get(camera.cameraIndex), camera));

		this.update(at);
		this.#fromEntities = wasReady
			? new Map([...this.#targets.keys()].map((id) => [id, this.worldTransform(id)]))
			: new Map();
		const previousCameras = new Map<number, Pose>();
		if (wasReady) for (const [index, camera] of this.#cameras) previousCameras.set(index, this.#cameraPose(camera));
		if (director !== this.#director && director !== undefined && this.followingDirector)
			previousCameras.delete(director);
		this.#fromCameras = previousCameras;
		if (frame.keyframe) this.visibility.clear();
		for (const entity of frame.entities) {
			next.set(entity.entityId, entity);
			this.visibility.set(entity.entityId, !!entity.flags);
		}
		this.#targets = next;
		this.#cameras = cameras;
		this.#director = director;
		this.#timestamp = frame.timestampUs;
		this.#lastAt = at;
		this.#ready = true;
		this.#moving ||= changed;
		this.update(at);
		if (changed) this.onChange?.();
		return true;
	}

	update(at = nowMs()): CameraView {
		this.#factor = Math.max(0, Math.min(1, ((at - this.#lastAt) * this.manifest.targetHz) / 1000));
		if (this.#factor === 1) this.#moving = false;
		this.#world.clear();
		return this.view;
	}
	#cameraPose(camera: StateCamera) {
		const target = { pos: camera.pos, quat: camera.quat, uniformScale: 1 };
		const from = this.#fromCameras.get(camera.cameraIndex);
		return from ? interpolate(from, target, this.#factor) : target;
	}
	cameraView(id: string): CameraView {
		const index = this.manifest.cameras.findIndex((c) => c.id === id);
		const definition = this.manifest.cameras[index];
		if (!definition) throw new Error("Unknown camera");
		const record = this.#cameras.get(index);
		const pose = record
			? this.#cameraPose(record)
			: compose(
					definition.entityId === undefined ? identity : this.worldTransform(definition.entityId),
					definition.localOffset ?? identity,
				);
		const { fovDeg, near, far } = record ?? definition;
		return { ...pose, fovDeg, near, far };
	}
	/** Cache composed poses for one draw. Even a 4096-deep hierarchy needs no recursion. */
	worldTransform(entityId: number): Pose {
		const chain = [];
		let id: number | undefined = entityId;
		let pose = identity;
		while (id !== undefined) {
			const cached = this.#world.get(id);
			if (cached) {
				pose = cached;
				break;
			}
			const target = this.#targets.get(id);
			if (target) {
				const from = this.#fromEntities.get(id);
				pose = from ? interpolate(from, target, this.#factor) : target;
				this.#world.set(id, pose);
				break;
			}
			const entity = this.#definitions.get(id);
			if (!entity) throw new Error("Unknown entity");
			chain.push(entity);
			id = entity.parentId;
		}
		for (let i = chain.length - 1; i >= 0; i--) {
			const entity = chain[i];
			pose = compose(pose, entity.initialTransform);
			this.#world.set(entity.id, pose);
		}
		return pose;
	}
}
