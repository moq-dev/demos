import { expect, test } from "bun:test";
import pkg from "../package.json";

test("the two public entry points include a controller that needs no DOM", async () => {
	expect(Object.keys(pkg.exports)).toEqual(["./element", "./embed"]);
	expect(typeof HTMLElement).toBe("undefined");
	const { Camera, PointCloud, Renderer, DEFAULT_BROADCAST } = await import("@moq/demo-pointcloud/embed");
	expect(typeof PointCloud).toBe("function");
	expect(typeof Renderer).toBe("function");
	expect(typeof Camera).toBe("function");
	expect(DEFAULT_BROADCAST).toBe("pointcloud/warehouse");
});
