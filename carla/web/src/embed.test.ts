import { expect, test } from "bun:test";
import pkg from "../package.json";

test("the embed entry is headless: it loads without a DOM and registers nothing", async () => {
	expect(Object.keys(pkg.exports)).toEqual(["./element", "./embed"]);
	expect(typeof HTMLElement).toBe("undefined");
	const embed = await import("@moq/demo-carla/embed");
	expect(Object.keys(embed).sort()).toEqual([
		"CAMERAS",
		"Interaction",
		"REST",
		"Truck",
		"TruckStatusSchema",
		"applyKeys",
		"parseCamera",
		"partition",
	]);
});
