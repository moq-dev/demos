import { expect, test } from "bun:test";
import { mat4 } from "gl-matrix";
import { Camera, detail, visible } from "./camera.ts";
import type { Box } from "./wire.ts";

const box: Box = { min: [-1, -1, -1], max: [1, 1, 1] };

test("the frustum rejects each outside plane, keeping crossings and the exit margin", () => {
	const matrix = mat4.create();
	for (let i = 0; i < 3; i++) {
		for (const sign of [1, -1]) {
			mat4.identity(matrix);
			matrix[12 + i] = 2.05 * sign;
			expect(visible(box, matrix)).toBe(false);
			expect(visible(box, matrix, 0.08)).toBe(i !== 2);
			matrix[12 + i] = 1.99 * sign;
			expect(visible(box, matrix)).toBe(true);
		}
	}
	// No corner in view, but the frustum runs through the box.
	expect(visible({ min: [-3, -3, -3], max: [3, 3, 3] }, mat4.create())).toBe(true);
});

test("the actual perspective camera culls behind the eye and hands off on drag", () => {
	const camera = new Camera(box);
	camera.update(16 / 9, 0.1);
	expect(visible(box, camera.matrix)).toBe(true);
	camera.orbit(camera.yaw, 0);
	camera.update(16 / 9, 0.1);
	expect(camera.yaw).toBe(0);
	expect(visible({ min: [-1, 0, 2], max: [1, 1, 3] }, camera.matrix)).toBe(false);
	camera.move(10, 0);
	camera.update(16 / 9, 0.1);
	expect(visible(box, camera.matrix)).toBe(false);
});

test("LOD uses distance to the box with separate enter and leave thresholds", () => {
	expect(detail(box, [0, 0, 0])).toBe("fine");
	expect(detail(box, [3.6, 0, 0], "coarse")).toBe("fine");
	expect(detail(box, [4, 0, 0], "fine")).toBe("fine");
	expect(detail(box, [4, 0, 0], "coarse")).toBe("coarse");
	expect(detail(box, [4.3, 0, 0], "fine")).toBe("coarse");
});
