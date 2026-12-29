import { describe, expect, test } from "bun:test";
import { Effect } from "@moq/signals";
import { freezeEnabled, ReplyForwarder } from "./freeze";

describe("network freeze gate", () => {
	test("requires a speaking reply with three seconds buffered", () => {
		expect(freezeEnabled(false, 10)).toBe(false);
		expect(freezeEnabled(true, 2.99)).toBe(false);
		expect(freezeEnabled(true, 3)).toBe(true);
		expect(freezeEnabled(true, 8)).toBe(true);
		expect(freezeEnabled(false, 0.5, true)).toBe(true);
	});

	test("rejects invalid or repeated durations", () => {
		const effect = new Effect();
		const forwarder = new ReplyForwarder(effect, { origin: { peek: () => undefined } as never }, "voice/test" as never);
		expect(forwarder.freeze(0)).toBe(false);
		expect(forwarder.freeze(Number.NaN)).toBe(false);
		expect(forwarder.freeze(3000)).toBe(true);
		expect(forwarder.freeze(3000)).toBe(false);
		forwarder.resume();
		expect(forwarder.remaining.peek()).toBeUndefined();
		forwarder.close();
		effect.close();
	});
});

import { Duration } from "@moq/clock";
import { Net } from "@moq/publish";
import { Signal } from "@moq/signals";

test("copies track Info and holds groups during a freeze", async () => {
	const source = new Net.Origin.Producer();
	const path = Net.Path.from("voice/test");
	const route = source.route(path);
	const sourceTrack = route.broadcast.createTrack("catalog.json", {
		maxAge: Duration.millis(9000),
		timescale: Net.Time.Timescale.MILLI,
		priority: 7,
	});
	if (!sourceTrack) throw new Error("source track was not created");
	const effect = new Effect();
	const forwarder = new ReplyForwarder(effect, { origin: new Signal(source) }, path);
	const request = forwarder.origin.request(path);
	const mirrored = await request.broadcast();
	const info = await mirrored.track("catalog.json").info();
	expect(info.maxAge?.asMillis()).toBe(9000);
	expect(info.timescale).toBe(Net.Time.Timescale.MILLI);
	expect(info.priority).toBe(7);

	forwarder.freeze(3000);
	sourceTrack.writeFrame({ payload: new Uint8Array([1]), timestamp: Net.Time.Timestamp.fromMillis(0) });
	await new Promise((resolve) => setTimeout(resolve, 5));
	expect(mirrored.track("catalog.json").subscribe().floor()).toBeUndefined();
	forwarder.resume();
	const group = await mirrored
		.track("catalog.json")
		.subscribe({ ranges: [{}] })
		.recvGroup();
	expect(group).toBeDefined();
	group?.close();
	forwarder.close();
	effect.close();
	mirrored.close();
	source.close();
});
