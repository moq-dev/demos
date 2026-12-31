import { expect, test } from "bun:test";
import { mapTouch } from "./touch.ts";

test("maps simultaneous car touch steering and throttle", () => {
	expect(mapTouch("car", new Set(["left", "forward"]))).toMatchObject({ lateral: -1, forward: 1, brake: false });
});

test("maps drone planar, altitude, and yaw touches", () => {
	expect(mapTouch("drone", new Set(["forward", "right", "up", "yaw-left"]))).toEqual({
		forward: 1,
		lateral: 1,
		vertical: 1,
		yaw: -1,
		brake: false,
	});
});
