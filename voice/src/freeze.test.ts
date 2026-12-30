import { expect, spyOn, test } from "bun:test";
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
	return { origin, path, route, catalog, media, transcript, timeline };
}

async function mirroredBroadcast(forwarder: ReplyForwarder, path: Net.Path.Valid) {
	const request = forwarder.origin.request(path);
	return request.broadcast();
}

async function waitForInfo(broadcast: Net.Broadcast.Consumer, name: string): Promise<Net.Track.Info> {
	for (let i = 0; i < 80; i++) {
		try {
			return await broadcast.track(name).info();
		} catch {
			await tick();
		}
	}
	throw new Error(`${name} mirror did not appear`);
}

test("the freeze gate requires speaking audio or a finished buffered reply", () => {
	expect(freezeEnabled(false, 10)).toBe(false);
	expect(freezeEnabled(true, 2.99)).toBe(false);
	expect(freezeEnabled(true, 3)).toBe(true);
	expect(freezeEnabled(true, 0.5, true)).toBe(true);
	expect(freezeEnabled(false, 0.5, true)).toBe(false);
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
	const mirrored = await mirroredBroadcast(forwarder, fixture.path);
	const info = await waitForInfo(mirrored, "audio");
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
	fixture.timeline.writeFrame({ payload: new Uint8Array([4]), timestamp: Net.Time.Timestamp.fromMillis(0) });
	fixture.media.writeFrame({ payload: new Uint8Array([3]), timestamp: Net.Time.Timestamp.fromMillis(0) });
	fixture.media.writeFrame({ payload: new Uint8Array([5]), timestamp: Net.Time.Timestamp.fromMillis(20) });
	const catalogReader = mirrored.track("catalog.json").subscribe({ ranges: [{ order: "ascending" }] });
	const controlReader = mirrored.track("transcript.json.z").subscribe({ ranges: [{ order: "ascending" }] });
	const timelineReader = mirrored.track("voice.json").subscribe({ ranges: [{ order: "ascending" }] });
	const catalogGroup = await catalogReader.recvGroup();
	const controlGroup = await controlReader.recvGroup();
	const timelineGroup = await timelineReader.recvGroup();
	expect(catalogGroup).toBeDefined();
	expect(controlGroup).toBeDefined();
	expect(timelineGroup).toBeDefined();
	catalogGroup?.close();
	controlGroup?.close();
	timelineGroup?.close();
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
	const secondMediaGroup = await mediaReader.recvGroup();
	expect(secondMediaGroup).toBeDefined();
	secondMediaGroup?.close();
	mediaReader.close();
	catalogReader.close();
	controlReader.close();
	timelineReader.close();
	forwarder.close();
	effect.close();
});

test("re-adds a finished track and recovers after a source close", async () => {
	const fixture = source();
	const effect = new Effect();
	const forwarder = new ReplyForwarder(effect, { origin: new Signal(fixture.origin) }, fixture.path);
	const mirrored = await mirroredBroadcast(forwarder, fixture.path);
	await waitForInfo(mirrored, "audio");

	fixture.media.finish();
	fixture.route.broadcast.removeTrack("audio");
	for (let i = 0; i < 20; i++) await tick();
	const replacement = fixture.route.broadcast.createTrack("audio", {
		maxAge: Duration.millis(9000),
		timescale: Net.Time.Timescale.MILLI,
		priority: 7,
	});
	expect(replacement).toBeDefined();
	const replacementMirror = await mirroredBroadcast(forwarder, fixture.path);
	await waitForInfo(replacementMirror, "audio");
	const openGroup = replacement?.appendGroup({
		payload: new Uint8Array([9]),
		timestamp: Net.Time.Timestamp.fromMillis(20),
	});
	await tick();
	replacement?.close();
	openGroup?.abort();

	// Closing an unfinished source must tear down its local producer, allowing the same name again.
	replacement?.close();
	fixture.route.broadcast.removeTrack("audio");
	for (let i = 0; i < 20; i++) await tick();
	const recovered = fixture.route.broadcast.createTrack("audio", {
		maxAge: Duration.millis(9000),
		timescale: Net.Time.Timescale.MILLI,
		priority: 7,
	});
	expect(recovered).toBeDefined();
	const recoveredMirror = await mirroredBroadcast(forwarder, fixture.path);
	await waitForInfo(recoveredMirror, "audio");
	const recoveredReader = recoveredMirror.track("audio").subscribe({ ranges: [{ order: "ascending" }] });
	recovered?.writeFrame({ payload: new Uint8Array([10]), timestamp: Net.Time.Timestamp.fromMillis(40) });
	const recoveredGroup = await recoveredReader.recvGroup();
	expect(recoveredGroup).toBeDefined();
	expect((await recoveredGroup?.readFrame())?.payload[0]).toBe(10);
	recoveredGroup?.close();
	recoveredReader.close();
	forwarder.close();
	effect.close();
	fixture.origin.close();
});

test("mirrors a catalog-named on-demand track when listing fails", async () => {
	const fixture = source();
	fixture.route.broadcast.removeTrack("audio");
	const remote = fixture.origin.request(fixture.path);
	const remoteBroadcast = await remote.broadcast();
	const prototype = Object.getPrototypeOf(remoteBroadcast) as { tracks: () => Net.Broadcast.Tracks };
	const originalTracks = prototype.tracks;
	prototype.tracks = () => {
		throw new Error("listing unavailable");
	};
	try {
		const effect = new Effect();
		const forwarder = new ReplyForwarder(effect, { origin: new Signal(fixture.origin) }, fixture.path);
		const mirrored = await mirroredBroadcast(forwarder, fixture.path);
		const onDemand = fixture.route.broadcast.createTrack("on-demand", {
			maxAge: Duration.millis(9000),
			timescale: Net.Time.Timescale.MILLI,
			priority: 7,
		});
		expect(onDemand).toBeDefined();
		fixture.catalog.writeFrame({
			payload: new TextEncoder().encode(
				JSON.stringify({
					audio: {
						renditions: {
							voice: {
								track: "on-demand",
								codec: "opus",
								container: { kind: "raw" },
								sampleRate: 48000,
								numberOfChannels: 1,
							},
						},
					},
				}),
			),
			timestamp: Net.Time.Timestamp.fromMillis(0),
		});
		const info = await waitForInfo(mirrored, "on-demand");
		expect(info.maxAge?.asMillis()).toBe(9000);
		const reader = mirrored.track("on-demand").subscribe({ ranges: [{ order: "ascending" }] });
		onDemand?.writeFrame({ payload: new Uint8Array([11]), timestamp: Net.Time.Timestamp.fromMillis(0) });
		const group = await reader.recvGroup();
		expect(group).toBeDefined();
		group?.close();
		reader.close();
		forwarder.close();
		effect.close();
	} finally {
		prototype.tracks = originalTracks;
		fixture.origin.close();
	}
});

test("drops media queued during a freeze when resumed for barge-in", async () => {
	const fixture = source();
	const effect = new Effect();
	const forwarder = new ReplyForwarder(effect, { origin: new Signal(fixture.origin) }, fixture.path);
	const mirrored = await mirroredBroadcast(forwarder, fixture.path);
	await waitForInfo(mirrored, "audio");
	const reader = mirrored.track("audio").subscribe({ ranges: [{ order: "ascending" }] });
	const pending = reader.recvGroup();
	forwarder.freeze(3000);
	fixture.media.writeFrame({ payload: new Uint8Array([21]), timestamp: Net.Time.Timestamp.fromMillis(0) });
	await tick();
	forwarder.resume(true);
	for (let i = 0; i < 4; i++)
		fixture.media.writeFrame({
			payload: new Uint8Array([22 + i]),
			timestamp: Net.Time.Timestamp.fromMillis(20 + i * 20),
		});
	const group = await pending;
	expect(group).toBeDefined();
	expect((await group?.readFrame())?.payload[0]).toBe(22);
	group?.close();
	for (let expected = 23; expected < 26; expected++) {
		const next = await reader.recvGroup();
		expect(next).toBeDefined();
		expect((await next?.readFrame())?.payload[0]).toBe(expected);
		next?.close();
	}
	reader.close();
	forwarder.close();
	effect.close();
	fixture.origin.close();
});

test("does not drop the first media group when barge-in finds an idle loop", async () => {
	const fixture = source();
	const effect = new Effect();
	const forwarder = new ReplyForwarder(effect, { origin: new Signal(fixture.origin) }, fixture.path);
	const mirrored = await mirroredBroadcast(forwarder, fixture.path);
	await waitForInfo(mirrored, "audio");
	forwarder.freeze(3000);
	forwarder.resume(true);
	const reader = mirrored.track("audio").subscribe({ ranges: [{ order: "ascending" }] });
	fixture.media.writeFrame({ payload: new Uint8Array([31]), timestamp: Net.Time.Timestamp.fromMillis(0) });
	const group = await reader.recvGroup();
	expect((await group?.readFrame())?.payload[0]).toBe(31);
	group?.close();
	reader.close();
	forwarder.close();
	effect.close();
	fixture.origin.close();
});

/** Let host work settle until `read` is truthy, without moving a manual clock. */
async function until<T>(read: () => T | undefined | null | false): Promise<T> {
	for (let i = 0; i < 200; i++) {
		const value = read();
		if (value) return value;
		await new Promise((resolve) => setTimeout(resolve, 0));
	}
	throw new Error("never happened");
}

test("a missing control track delays the mirror briefly instead of hiding it", async () => {
	const manual = new Manual();
	const installed = manual.install();
	const fixture = source();
	fixture.route.broadcast.removeTrack("voice.json");
	const effect = new Effect();
	try {
		const forwarder = new ReplyForwarder(effect, { origin: new Signal(fixture.origin) }, fixture.path);
		const following = forwarder.origin.follow(fixture.path);
		effect.cleanup(() => following.close());
		for (let i = 0; i < 20; i++) await new Promise((resolve) => setTimeout(resolve, 0));
		expect(following.active.peek()).toBeUndefined();
		await manual.advance(Duration.secs(1));
		await until(() => following.active.peek());
	} finally {
		effect.close();
		fixture.origin.close();
		installed.close();
	}
});

test("a control track that appears late is retried without a listing", async () => {
	const manual = new Manual();
	const installed = manual.install();
	const fixture = source();
	fixture.route.broadcast.removeTrack("voice.json");
	const remote = await fixture.origin.request(fixture.path).broadcast();
	const listing = spyOn(Object.getPrototypeOf(remote), "tracks").mockImplementation(() => {
		throw new Error("listing unavailable");
	});
	const effect = new Effect();
	try {
		const forwarder = new ReplyForwarder(effect, { origin: new Signal(fixture.origin) }, fixture.path);
		const following = forwarder.origin.follow(fixture.path);
		effect.cleanup(() => following.close());
		for (let i = 0; i < 20; i++) await new Promise((resolve) => setTimeout(resolve, 0));
		expect(following.active.peek()).toBeUndefined();
		fixture.route.broadcast.createTrack("voice.json", { maxAge: Duration.millis(9000) });
		await manual.advance(Duration.millis(500));
		const active = await until(() => following.active.peek());
		expect((await active.track("voice.json").info()).maxAge?.asMillis()).toBe(9000);
	} finally {
		listing.mockRestore();
		effect.close();
		fixture.origin.close();
		installed.close();
	}
});

test("only the newest reply track ending finishes the reply", async () => {
	const fixture = source();
	const effect = new Effect();
	try {
		const forwarder = new ReplyForwarder(effect, { origin: new Signal(fixture.origin) }, fixture.path);
		const mirrored = await mirroredBroadcast(forwarder, fixture.path);
		await waitForInfo(mirrored, "audio");
		const newer = fixture.route.broadcast.createTrack("audio-2", { maxAge: Duration.millis(9000) });
		await waitForInfo(mirrored, "audio-2");
		fixture.media.finish();
		for (let i = 0; i < 20; i++) await new Promise((resolve) => setTimeout(resolve, 0));
		expect(forwarder.finished.peek()).toBe(false);
		newer?.finish();
		await until(() => forwarder.finished.peek());
	} finally {
		effect.close();
		fixture.origin.close();
	}
});

test("follows a replacement broadcast while the old one stays open", async () => {
	const fixture = source();
	const effect = new Effect();
	try {
		const forwarder = new ReplyForwarder(effect, { origin: new Signal(fixture.origin) }, fixture.path);
		const following = forwarder.origin.follow(fixture.path);
		effect.cleanup(() => following.close());
		const first = await until(() => following.active.peek());
		// The old broadcast's tracks are never finished, as when its worker crashed.
		const replacement = fixture.origin.route(fixture.path);
		for (const name of ["catalog.json", "transcript.json.z", "voice.json"]) replacement.broadcast.createTrack(name);
		await until(() => {
			const active = following.active.peek();
			return active && active !== first;
		});
	} finally {
		effect.close();
		fixture.origin.close();
	}
});

test("a reply that finished before the player subscribed still plays, and only once", async () => {
	const fixture = source();
	const effect = new Effect();
	const frame = (value: number) => ({
		payload: new Uint8Array([value]),
		timestamp: Net.Time.Timestamp.fromMillis(value * 20),
	});
	const settle = async () => {
		for (let i = 0; i < 20; i++) await new Promise((resolve) => setTimeout(resolve, 0));
	};
	try {
		const forwarder = new ReplyForwarder(effect, { origin: new Signal(fixture.origin) }, fixture.path);
		const mirrored = await mirroredBroadcast(forwarder, fixture.path);
		await waitForInfo(mirrored, "audio");
		fixture.media.writeFrame(frame(1));
		fixture.media.finish();
		fixture.media.close();
		await until(() => forwarder.finished.peek());

		const reader = mirrored.track("audio").subscribe({ ranges: [{ order: "ascending" }] });
		const group = await reader.recvGroup();
		expect((await group?.readFrame())?.payload[0]).toBe(1);
		group?.close();
		reader.close();

		// A catalog that still names the old reply must not restart it over the new one.
		fixture.route.broadcast.createTrack("audio-2", { maxAge: Duration.millis(9000) });
		await waitForInfo(mirrored, "audio-2");
		expect(forwarder.finished.peek()).toBe(false);
		fixture.catalog.writeFrame({
			payload: new TextEncoder().encode(JSON.stringify({ audio: { renditions: { audio: {}, "audio-2": {} } } })),
			timestamp: Net.Time.Timestamp.fromMillis(0),
		});
		await settle();
		expect(forwarder.finished.peek()).toBe(false);
	} finally {
		effect.close();
		fixture.origin.close();
	}
});

test("a group that fails mid-read does not stall the next group on the same track", async () => {
	const fixture = source();
	const effect = new Effect();
	const frame = (value: number) => ({
		payload: new Uint8Array([value]),
		timestamp: Net.Time.Timestamp.fromMillis(value * 20),
	});
	try {
		const forwarder = new ReplyForwarder(effect, { origin: new Signal(fixture.origin) }, fixture.path);
		const mirrored = await mirroredBroadcast(forwarder, fixture.path);
		await waitForInfo(mirrored, "audio");
		const reader = mirrored
			.track("audio")
			.subscribe({ ranges: [{ order: "ascending" }] })
			.ordered();
		const broken = fixture.media.appendGroup(frame(1));
		const first = await reader.nextGroup();
		expect((await first?.readFrame())?.payload[0]).toBe(1);
		broken.abort();
		await expect(first?.readFrame()).rejects.toThrow();
		first?.close();
		fixture.media.writeFrame(frame(2));
		const next = await reader.nextGroup();
		expect((await next?.readFrame())?.payload[0]).toBe(2);
		next?.close();
		reader.close();
	} finally {
		effect.close();
		fixture.origin.close();
	}
});
