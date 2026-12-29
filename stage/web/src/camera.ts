import type { Box, Manifest, StateCamera, StateEntity, StateFrame, Transform } from "./wire.ts";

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

function pose(value: Transform | StateEntity | StateCamera): Pose {
	return {
		pos: [...value.pos] as Vec3,
		quat: [...value.quat] as Quat,
		uniformScale: "uniformScale" in value ? value.uniformScale : 1,
	};
}

function normalize(q: readonly number[]): Quat {
	const length = Math.hypot(...q);
	if (!length) return [0, 0, 0, 1];
	return [q[0] / length, q[1] / length, q[2] / length, q[3] / length];
}

function multiply(a: Quat, b: Quat): Quat {
	return normalize([
		a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1],
		a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0],
		a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3],
		a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2],
	]);
}

function rotate(q: Quat, v: Vec3): Vec3 {
	const t: Vec3 = [2 * (q[1] * v[2] - q[2] * v[1]), 2 * (q[2] * v[0] - q[0] * v[2]), 2 * (q[0] * v[1] - q[1] * v[0])];
	return [
		v[0] + q[3] * t[0] + q[1] * t[2] - q[2] * t[1],
		v[1] + q[3] * t[1] + q[2] * t[0] - q[0] * t[2],
		v[2] + q[3] * t[2] + q[0] * t[1] - q[1] * t[0],
	];
}

/** Compose a parent world transform with a local transform exactly once. */
export function compose(parent: Pose, local: Pose): Pose {
	const rotated = rotate(parent.quat, [
		local.pos[0] * parent.uniformScale,
		local.pos[1] * parent.uniformScale,
		local.pos[2] * parent.uniformScale,
	]);
	return {
		pos: [parent.pos[0] + rotated[0], parent.pos[1] + rotated[1], parent.pos[2] + rotated[2]],
		quat: multiply(parent.quat, local.quat),
		uniformScale: parent.uniformScale * local.uniformScale,
	};
}

export function lerp(a: Vec3, b: Vec3, factor: number): Vec3 {
	return [a[0] + (b[0] - a[0]) * factor, a[1] + (b[1] - a[1]) * factor, a[2] + (b[2] - a[2]) * factor];
}

export function slerp(a: Quat, b: Quat, factor: number): Quat {
	let dot = a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3];
	const target: Quat = [...b];
	if (dot < 0) {
		dot = -dot;
		target[0] = -target[0];
		target[1] = -target[1];
		target[2] = -target[2];
		target[3] = -target[3];
	}
	if (dot > 0.9995)
		return normalize([
			a[0] + (target[0] - a[0]) * factor,
			a[1] + (target[1] - a[1]) * factor,
			a[2] + (target[2] - a[2]) * factor,
			a[3] + (target[3] - a[3]) * factor,
		]);
	const angle = Math.acos(Math.min(1, dot));
	const denominator = Math.sin(angle);
	const left = Math.sin((1 - factor) * angle) / denominator;
	const right = Math.sin(factor * angle) / denominator;
	return normalize([
		a[0] * left + target[0] * right,
		a[1] * left + target[1] * right,
		a[2] * left + target[2] * right,
		a[3] * left + target[3] * right,
	]);
}

function interpolate(a: Pose, b: Pose, factor: number): Pose {
	return {
		pos: lerp(a.pos, b.pos, factor),
		quat: slerp(a.quat, b.quat, factor),
		uniformScale: a.uniformScale + (b.uniformScale - a.uniformScale) * factor,
	};
}

function clamp(value: number, bounds: Box | undefined): number {
	return bounds ? Math.min(bounds.max[0], Math.max(bounds.min[0], value)) : value;
}

/** State-aware camera and entity pose controller shared by the renderer and future teleop UI. */
export class CameraController {
	manifest: Manifest;
	readonly entities = new Map<number, Pose>();
	readonly cameras = new Map<number, StateCamera>();
	readonly streamedEntities = new Set<number>();
	readonly streamedCameras = new Set<number>();
	#previous = new Map<number, Pose>();
	#targetEntities = new Map<number, Pose>();
	#previousCameras = new Map<number, StateCamera>();
	#targetCameras = new Map<number, StateCamera>();
	#lastTimestamp?: bigint;
	#lastAt = 0;
	#revision = 0;
	#ready = false;
	#waitingKeyframe = true;
	#activeCamera: string;
	#view?: CameraView;
	#freeCam = false;
	#freePose: Pose = { ...identity, pos: [0, 1, 3] };
	#wasd = false;

	constructor(manifest: Manifest) {
		this.manifest = manifest;
		this.#revision = manifest.revision;
		this.#activeCamera = manifest.cameraPolicy.defaultCamera;
	}

	setManifest(manifest: Manifest): void {
		if (manifest.revision === this.manifest.revision) {
			this.manifest = manifest;
			return;
		}
		this.manifest = manifest;
		this.#revision = manifest.revision;
		this.#ready = false;
		this.#waitingKeyframe = true;
		this.#activeCamera = manifest.cameraPolicy.defaultCamera;
		this.entities.clear();
		this.cameras.clear();
	}

	/** Apply a frame only after a matching keyframe has established the streamed sets. */
	apply(frame: StateFrame, at = performance.now()): boolean {
		if (frame.manifestRevision !== this.#revision) return false;
		const knownEntities = new Set(this.manifest.entities.map((entity) => entity.id));
		const knownCameras = new Set(this.manifest.cameras.map((_camera, index) => index));
		if (
			frame.entities.some((record) => !knownEntities.has(record.entityId)) ||
			frame.cameras.some((record) => !knownCameras.has(record.cameraIndex))
		)
			throw new Error("state references an unknown record");
		if (!frame.keyframe && (!this.#ready || this.#waitingKeyframe)) return false;
		if (this.#lastTimestamp !== undefined && frame.timestampUs <= this.#lastTimestamp) return false;
		if (frame.keyframe) {
			this.streamedEntities.clear();
			this.streamedCameras.clear();
			for (const record of frame.entities) this.streamedEntities.add(record.entityId);
			for (const record of frame.cameras) this.streamedCameras.add(record.cameraIndex);
			this.#ready = true;
			this.#waitingKeyframe = false;
		}
		this.#previous = new Map(this.entities);
		this.#previousCameras = new Map(this.cameras);
		for (const record of frame.entities) this.entities.set(record.entityId, pose(record));
		for (const record of frame.cameras) this.cameras.set(record.cameraIndex, record);
		this.#targetEntities = new Map(this.entities);
		this.#targetCameras = new Map(this.cameras);
		this.#lastTimestamp = frame.timestampUs;
		this.#lastAt = at;
		const directors = [...this.cameras.entries()].filter(([, record]) => (record.flags & 1) !== 0);
		if (directors.length > 1) throw new Error("more than one director camera is active");
		if (directors.length && !this.#freeCam) {
			const camera = this.manifest.cameras[directors[0][0]];
			if (camera) this.#setActive(camera.id, true);
		}
		return true;
	}

	/** Advance smooth interpolation. A director cut always snaps by setting factor to one. */
	update(at = performance.now()): CameraView | undefined {
		const hz = this.manifest.targetHz;
		const factor = this.#lastAt ? Math.min(1, Math.max(0, ((at - this.#lastAt) / 1000) * hz)) : 1;
		for (const [id, target] of this.#targetEntities)
			this.entities.set(id, interpolate(this.#previous.get(id) ?? target, target, factor));
		for (const [id, target] of this.#targetCameras) {
			const previous = this.#previousCameras.get(id) ?? target;
			this.cameras.set(id, {
				...target,
				pos: lerp(previous.pos, target.pos, factor),
				quat: slerp(previous.quat, target.quat, factor),
			});
		}
		if (this.#freeCam) return { ...this.#freePose, fovDeg: 60, near: 0.125, far: 100 };
		const index = this.manifest.cameras.findIndex((camera) => camera.id === this.#activeCamera);
		if (index < 0) return undefined;
		const definition = this.manifest.cameras[index];
		const record = this.cameras.get(index);
		const world = record ? pose(record) : this.attachedCamera(definition);
		this.#view = {
			...world,
			fovDeg: record?.fovDeg ?? definition.fovDeg,
			near: record?.near ?? definition.near,
			far: record?.far ?? definition.far,
		};
		return this.#view;
	}

	get activeCamera(): string {
		return this.#activeCamera;
	}
	get freeCam(): boolean {
		return this.#freeCam;
	}
	get ready(): boolean {
		return this.#ready;
	}
	get view(): CameraView | undefined {
		return this.#view;
	}
	get wasdCaptured(): boolean {
		return this.#wasd;
	}
	set wasdCaptured(value: boolean) {
		this.#wasd = value;
	}
	/** Discard the active group after a malformed or lost frame. */
	invalidateGroup(): void {
		this.#waitingKeyframe = true;
	}

	selectCamera(id: string): void {
		this.#setActive(id, true);
	}

	setFreeCam(enabled: boolean): void {
		if (enabled && !this.manifest.cameraPolicy.allowFreeCam) return;
		this.#freeCam = enabled;
	}

	moveFreeCam(delta: Vec3): void {
		if (!this.#freeCam) return;
		this.#freePose.pos = [
			clamp(this.#freePose.pos[0] + delta[0], this.manifest.cameraPolicy.freeCamBounds),
			clamp(this.#freePose.pos[1] + delta[1], this.manifest.cameraPolicy.freeCamBounds),
			clamp(this.#freePose.pos[2] + delta[2], this.manifest.cameraPolicy.freeCamBounds),
		];
	}

	worldTransform(entityId: number): Pose {
		const entity = this.manifest.entities.find((item) => item.id === entityId);
		if (!entity) return { ...identity, pos: [...identity.pos] };
		const streamed = this.entities.get(entityId);
		if (streamed) return streamed;
		const parent = entity.parentId === undefined ? identity : this.worldTransform(entity.parentId);
		return compose(parent, pose(entity.initialTransform));
	}

	private attachedCamera(definition: Manifest["cameras"][number]): Pose {
		if (definition.entityId === undefined) return { ...identity, pos: [...identity.pos] };
		return compose(
			this.worldTransform(definition.entityId),
			definition.localOffset ? pose(definition.localOffset) : identity,
		);
	}

	#setActive(id: string, snap: boolean): void {
		if (!this.manifest.cameras.some((camera) => camera.id === id)) return;
		this.#activeCamera = id;
		if (snap) {
			const index = this.manifest.cameras.findIndex((camera) => camera.id === id);
			const target = this.#targetCameras.get(index) ?? this.cameras.get(index);
			if (target) this.#previousCameras.set(index, target);
			this.#lastAt = performance.now();
		}
	}
}

export class StageCamera extends CameraController {}

export function cameraPolicyLocked(manifest: Manifest): boolean {
	return !manifest.cameraPolicy.allowFreeCam;
}
