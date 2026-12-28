import { mat4, type ReadonlyMat4, type ReadonlyVec3, vec3 } from "gl-matrix";
import type { Box, Lod } from "./wire.ts";

/** Reject only when a whole box lies outside one clip plane, even if no corner is on screen. */
export function visible(box: Box, matrix: ReadonlyMat4, margin = 0): boolean {
	for (let axis = 0; axis < 3; axis++) {
		const w = axis === 2 ? 1 : 1 + margin;
		for (const side of [-1, 1]) {
			// w ± x, w ± y, w ± z. Pick the corner furthest along each inward normal.
			let distance = w * matrix[15] + side * matrix[12 + axis];
			for (let i = 0; i < 3; i++) {
				const n = w * matrix[4 * i + 3] + side * matrix[4 * i + axis];
				distance += n * (n < 0 ? box.min[i] : box.max[i]);
			}
			if (distance < 0) return false;
		}
	}
	return true;
}

/** Measure to the nearest point, so flying into a tile always requests its fine layer. */
export function detail({ min, max }: Box, eye: ReadonlyVec3, previous?: Lod): Lod {
	let squared = 0;
	for (let i = 0; i < 3; i++) squared += Math.max(0, min[i] - eye[i], eye[i] - max[i]) ** 2;
	const width = Math.max(max[0] - min[0], max[2] - min[2]);
	return Math.sqrt(squared) < width * (previous === "fine" ? 1.6 : 1.35) ? "fine" : "coarse";
}

export const FOV = Math.PI / 3;
const UP = vec3.fromValues(0, 1, 0);

/** Orbit around a movable target. Distances and speeds scale with the published scene. */
export class Camera {
	readonly matrix = mat4.create();
	readonly eye = vec3.create();
	readonly target = vec3.create();
	readonly span: number;
	auto = true;
	yaw = 0;
	pitch = 0;
	distance = 0;
	#bounds: Box;
	#view = mat4.create();
	#zoom = 0;

	constructor(bounds: Box) {
		this.#bounds = bounds;
		this.span = Math.max(...bounds.max.map((x, i) => x - bounds.min[i]));
		this.reset();
	}

	covers(bounds: Box) {
		return this.#bounds.min.every((x, i) => x === bounds.min[i] && this.#bounds.max[i] === bounds.max[i]);
	}

	reset() {
		const { min, max } = this.#bounds;
		vec3.lerp(this.target, min, max, 0.5);
		this.target[1] = min[1] + (max[1] - min[1]) * 0.23;
		this.target[2] -= (max[2] - min[2]) * 0.1;
		this.yaw = 0.5;
		this.pitch = 0.54;
		this.distance = this.#zoom = this.span * 0.49;
	}

	orbit(dx: number, dy: number) {
		this.auto = false;
		this.yaw -= dx;
		this.pitch = Math.max(0.025, Math.min(1.55, this.pitch + dy));
	}

	zoom(factor: number) {
		this.auto = false;
		this.#zoom = Math.min(this.span * 2.5, Math.max(this.span * 0.02, this.#zoom * factor));
	}

	move(right: number, forward: number, up = 0) {
		this.auto = false;
		const c = Math.cos(this.yaw);
		const s = Math.sin(this.yaw);
		this.target[0] += c * right - s * forward;
		this.target[2] -= s * right + c * forward;
		this.target[1] += up;
	}

	/** Pan by a fraction of the viewport height in the plane through the target. */
	pan(dx: number, dy: number) {
		const scale = 2 * this.distance * Math.tan(FOV / 2);
		this.move(-dx * scale, dy * scale * Math.sin(this.pitch), dy * scale * Math.cos(this.pitch));
	}

	update(aspect: number, seconds: number) {
		if (this.auto) this.yaw += seconds * 0.105;
		this.distance += (this.#zoom - this.distance) * (1 - Math.exp(-14 * seconds));
		const horizontal = this.distance * Math.cos(this.pitch);
		vec3.set(
			this.eye,
			Math.sin(this.yaw) * horizontal,
			Math.sin(this.pitch) * this.distance,
			Math.cos(this.yaw) * horizontal,
		);
		vec3.add(this.eye, this.eye, this.target);
		mat4.lookAt(this.#view, this.eye, this.target, UP);
		mat4.perspective(this.matrix, FOV, aspect, this.span * 0.001, this.span * 6);
		mat4.multiply(this.matrix, this.matrix, this.#view);
	}
}
