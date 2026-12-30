import { expect, test } from "bun:test";
import { Duration, Wall } from "@moq/clock";
import {
	canvasVisibility,
	connectionRetryDelay,
	MAX_RECOVERY_ATTEMPTS,
	mediaMessage,
	recoveryAllowed,
	recoveryDelay,
	renewalDelay,
} from "./obs-runtime";

test("canvas visibility follows the renderer timestamp", () => {
	expect(canvasVisibility(undefined)).toBe("hidden");
	expect(canvasVisibility(0)).toBe("visible");
});

test("recoverable offline states stay transparent while operator errors remain visible", () => {
	expect(mediaMessage({ status: "offline" })).toBeUndefined();
	expect(mediaMessage({ status: "connecting" })).toBeUndefined();
	expect(mediaMessage({ status: "unsupported" })).toContain("newer player");
	expect(mediaMessage({ status: "error" })).toContain("relay refused");
	expect(mediaMessage({ sourceError: "NotSupportedError" })).toContain("decode");
	expect(mediaMessage({ audioError: true })).toContain("audio");
	expect(mediaMessage({ audioError: true, timestamp: 1 })).toBeUndefined();
	expect(mediaMessage({ fatal: "The OBS token expired." })).toBe("The OBS token expired.");
	expect(mediaMessage({ operator: "A transient dial failed.", timestamp: 1 })).toBeUndefined();
	expect(mediaMessage({ fatal: "The token expired.", timestamp: 1 })).toBe("The token expired.");
});

test("decoder recovery uses a bounded increasing delay", () => {
	expect(recoveryDelay("renderer", 1)).toBe(0);
	expect(recoveryDelay("decoder", 1)).toBe(100);
	expect(recoveryDelay("decoder", 2)).toBe(200);
	expect(recoveryDelay("decoder", 4)).toBe(800);
	expect(recoveryDelay("decoder", 8)).toBe(1000);
});

test("connection and renderer recovery budgets are bounded", () => {
	expect(MAX_RECOVERY_ATTEMPTS).toBe(3);
	expect(recoveryAllowed(1)).toBe(true);
	expect(recoveryAllowed(3)).toBe(true);
	expect(recoveryAllowed(4)).toBe(false);
	expect(connectionRetryDelay(0)).toBe(200);
	expect(connectionRetryDelay(1)).toBe(400);
	expect(connectionRetryDelay(5)).toBe(5000);
});

test("try renewal waits for half the remaining lifetime with a floor", () => {
	expect(renewalDelay(Wall.unixMillis(10_000), Wall.UNIX_EPOCH)).toEqual(Duration.millis(5000));
	expect(renewalDelay(Wall.unixMillis(50), Wall.UNIX_EPOCH)).toEqual(Duration.millis(100));
});
