import { expect, test } from "bun:test";
import { formatBitrate, formatFps, formatHz, formatMillis } from "./format.ts";

test("bitrate changes units at decimal thresholds", () => {
	expect([0, 998.9, 1_000, 1_500, 1_000_000, 2_360_000].map(formatBitrate)).toEqual([
		"0 bps",
		"999 bps",
		"1 kbps",
		"2 kbps",
		"1.0 Mbps",
		"2.4 Mbps",
	]);
});

test("duration, sample rate and frame rate use the displayed precision", () => {
	expect([5.5, 999, 1_000, 1_234].map(formatMillis)).toEqual(["6 ms", "999 ms", "1.00 s", "1.23 s"]);
	expect(formatHz(44_100)).toBe("44.1 kHz");
	expect(formatFps(59.94)).toBe("59.9 fps");
});
