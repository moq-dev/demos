import { expect, test } from "bun:test";
import { Duration } from "@moq/clock";
import { Manual } from "@moq/clock/test";
import { Net } from "@moq/publish";
import { Effect, Signal } from "@moq/signals";
import { freezeEnabled, ReplyForwarder } from "./freeze";

const tick = async () => {
	for (let i = 0; i < 8; i++) await Promise.resolve();
};

function source() {
	const origin = new Net.Origin.Producer();
	const path = Net.Path.from("voice/test");
	const route = origin.route(path);
	const info = {
		maxAge: Duration.millis(9000),
		timescale: Net.Time.Timescale.MILLI,
		priority: 7,
		compression: "none" as const,
	};
	const catalog = route.broadcast.createTrack("catalog.json", info);
	const media = route.broadcast.createTrack("audio", info);
	const transcript = route.broadcast.createTrack("transcript.json.z", { ...info, compression: "deflate" as const });
	const timeline = route.broadcast.createTrack("voice.json", info);
	if (!catalog || !media || !transcript || !timeline) throw new Error("duplicate test track");
	return { origin, path, catalog, media, transcript, timeline };
}

test("the freeze gate requires speaking audio or a finished buffered reply", () => {
	expect(freezeEnabled(false, 10)).toBe(false);
	expect(freezeEnabled(true, 2.99)).toBe(false);
	expect(freezeEnabled(true, 3)).toBe(true);
	expect(freezeEnabled(false, 0.5, true)).toBe(true);
});

test("freeze countdown is deterministic and resumes at zero", async () => {
	const manual = new Manual();
	const installed = manual.install();
	try {
		const effect = new Effect();
		const forwarder = new ReplyForwarder(effect, { origin: new Signal(undefined) }, Net.Path.from("voice/test"));
		expect(forwarder.freeze(3000)).toBe(true);
		expect(forwarder.remaining.peek()).toBe(3);
		await manual.advance(Duration.secs(1));
		expect(forwarder.remaining.peek()).toBe(2);
		await manual.advance(Duration.secs(1));
		expect(forwarder.remaining.peek()).toBe(1);
		await manual.advance(Duration.secs(1));
		expect(forwarder.remaining.peek()).toBeUndefined();
		expect(forwarder.freeze()).toBe(true);
		forwarder.close();
		effect.close();
	} finally {
		installed.close();
	}
});

test("mirrors Info and pauses only media while controls keep flowing", async () => {
	using fixture = (() => {
		const value = source();
		return {
			...value,
			[Symbol.dispose]() {
				value.origin.close();
			},
		};
	})();
	const effect = new Effect();
	const forwarder = new ReplyForwarder(effect, { origin: new Signal(fixture.origin) }, fixture.path);
	const request = forwarder.origin.request(fixture.path);
	const mirrored = await request.broadcast();
	let info: Net.Track.Info | undefined;
	for (let i = 0; i < 30 && !info; i++) {
		try {
			info = await mirrored.track("audio").info();
		} catch {
			await tick();
		}
	}
	if (!info) throw new Error("audio mirror did not appear");
	expect(info.maxAge?.asMillis()).toBe(9000);
	expect(info.timescale).toBe(Net.Time.Timescale.MILLI);
	expect(info.priority).toBe(7);
	const mediaReader = mirrored.track("audio").subscribe({ ranges: [{ order: "ascending" }] });
	const mediaPending = mediaReader.recvGroup();
	forwarder.freeze(3000);
	fixture.catalog.writeFrame({
		payload: new TextEncoder().encode(
			JSON.stringify({
				audio: {
					renditions: { audio: { codec: "opus", container: { kind: "raw" }, sampleRate: 48000, numberOfChannels: 1 } },
				},
			}),
		),
		timestamp: Net.Time.Timestamp.fromMillis(0),
	});
	fixture.transcript.writeFrame({ payload: new Uint8Array([2]), timestamp: Net.Time.Timestamp.fromMillis(0) });
	fixture.media.writeFrame({ payload: new Uint8Array([3]), timestamp: Net.Time.Timestamp.fromMillis(0) });
	const controlReader = mirrored.track("transcript.json.z").subscribe({ ranges: [{ order: "ascending" }] });
	const controlGroup = await controlReader.recvGroup();
	expect(controlGroup).toBeDefined();
	controlGroup?.close();
	await tick();
	let mediaDelivered = false;
	void mediaPending.then(() => {
		mediaDelivered = true;
	});
	await tick();
	expect(mediaDelivered).toBe(false);
	forwarder.resume();
	const mediaGroup = await mediaPending;
	expect(mediaGroup).toBeDefined();
	mediaGroup?.close();
	mediaReader.close();
	controlReader.close();
	forwarder.close();
	effect.close();
});
