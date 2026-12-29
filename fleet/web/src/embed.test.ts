import { expect, test } from "bun:test";
import pkg from "../package.json";

test("embed exports are headless and limited to the controller surface", async () => {
	expect(Object.keys(pkg.exports)).toEqual(["./element", "./embed"]);
	expect(typeof HTMLElement).toBe("undefined");
	const embed = await import("@moq/demo-fleet/embed");
	expect(Object.keys(embed).sort()).toEqual([
		"DEFAULT_STATUS",
		"DEFAULT_VIEWER_PREFIX",
		"FleetControl",
		"FleetController",
		"FleetStatusSchema",
		"controlFromHeld",
		"controlRtt",
		"leaseState",
		"mapGamepad",
		"mapKeyboard",
		"neutralControls",
		"parseFleetStatus",
	]);
});
