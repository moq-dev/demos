import { expect, test } from "bun:test";
import { Duration } from "@moq/clock";
import { decoded } from "./renderer.ts";

test("a decode whose worker never starts ends at the deadline or when the renderer closes", async () => {
	const stuck = new Promise<never>(() => {});
	const open = new AbortController();
	await expect(decoded(stuck, open.signal, Duration.millis(1))).rejects.toThrow("timed out");
	const pending = decoded(stuck, open.signal);
	open.abort(new Error("closed"));
	await expect(pending).rejects.toThrow("closed");
	await expect(decoded(stuck, open.signal)).rejects.toThrow("closed");
	expect(await decoded(Promise.resolve(1), new AbortController().signal)).toBe(1);
});
