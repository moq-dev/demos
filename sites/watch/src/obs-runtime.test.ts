import { expect, test } from "bun:test";
import { canvasVisibility, mediaMessage, recoveryDelay } from "./obs-runtime";

test("canvas visibility follows the renderer timestamp", () => {
	expect(canvasVisibility(undefined)).toBe("hidden");
	expect(canvasVisibility(0)).toBe("visible");
});

test("recoverable offline states stay transparent while operator errors remain visible", () => {
	expect(mediaMessage({ status: "offline" })).toBeUndefined();
	expect(mediaMessage({ status: "connecting" })).toBeUndefined();
	expect(mediaMessage({ status: "unsupported" })).toContain("newer player");
	expect(mediaMessage({ sourceError: "NotSupportedError" })).toContain("decode");
	expect(mediaMessage({ audioError: true })).toContain("audio");
	expect(mediaMessage({ audioError: true, timestamp: 1 })).toBeUndefined();
	expect(mediaMessage({ fatal: "The OBS token expired." })).toBe("The OBS token expired.");
});

test("decoder recovery uses a bounded increasing delay", () => {
	expect(recoveryDelay("renderer", 1)).toBe(0);
	expect(recoveryDelay("decoder", 1)).toBe(100);
	expect(recoveryDelay("decoder", 2)).toBe(200);
	expect(recoveryDelay("decoder", 4)).toBe(800);
	expect(recoveryDelay("decoder", 8)).toBe(1000);
});
