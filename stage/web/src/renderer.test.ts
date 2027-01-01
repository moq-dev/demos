import { expect, test } from "bun:test";
import { Duration, Instant } from "@moq/clock";
import { Manual } from "@moq/clock/test";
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

test("completion disarms the deadline and late decoder results are discarded exactly once", async () => {
	const clock = new Manual();
	const installed = clock.install();
	try {
		const open = new AbortController();
		expect(await decoded(Promise.resolve(1), open.signal, Duration.secs(1))).toBe(1);
		const late = Promise.withResolvers<number>();
		const discarded: number[] = [];
		const pending = decoded(late.promise, open.signal, Duration.secs(2), (value) => discarded.push(value));
		const rejected = pending.catch((error) => error);
		const fired = await clock.fire();
		expect(fired.since(Instant.ZERO).asMillis()).toBe(2000);
		expect((await rejected).message).toContain("timed out");
		late.resolve(2);
		await late.promise;
		expect(discarded).toEqual([2]);
	} finally {
		installed.close();
	}
});
