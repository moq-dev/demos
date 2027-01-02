import { expect, onTestFinished, spyOn, test } from "bun:test";
import { Duration } from "@moq/clock";
import { Manual } from "@moq/clock/test";
import * as Json from "@moq/json";
import * as Moq from "@moq/net";
import { z } from "zod/mini";
import wire from "../../wire.json";
import { Game, nativeDimensions } from "./game.ts";
import { GameStatusSchema } from "./schemas.ts";

const flush = () => new Promise<void>((resolve) => queueMicrotask(resolve));
async function settle(times = 5): Promise<void> {
	for (let i = 0; i < times; i++) await flush();
}

test("audio downloads only while the tile is active and audible", async () => {
	onTestFinished(new Manual().install().close);

	const connection = new Moq.Connection({ enabled: false });
	const origin = new Moq.Origin.Producer();
	const game = new Game({
		sessionId: "test",
		connection,
		origin,
		expanded: new Moq.Signals.Signal<string | undefined>(undefined),
		gamePrefix: "game",
		viewerPrefix: "viewer",
	});

	const audio = (enabled: boolean) => {
		expect(game.audioEmitter.in.muted.peek()).toBe(!enabled);
		expect(game.audioEmitter.out.enabled.peek()).toBe(enabled);
		expect(game.audioDecoder.in.enabled.peek()).toBe(enabled);
	};
	try {
		await settle();
		audio(false);

		game.hovered.set(true);
		game.volume.set(0.75);
		await settle();
		audio(true);
		expect(game.audioEmitter.in.volume.peek()).toBe(0.75);

		// Expanding a different tile wins even before the pointer leaves this one.
		game.expanded.set("other");
		await settle();
		audio(false);

		game.hovered.set(false);
		game.expanded.set(game.sessionId);
		await settle();
		audio(true);

		game.userMuted.set(true);
		await settle();
		audio(false);

		game.expanded.set(undefined);
		game.userMuted.set(false);
		await settle();
		audio(false);
	} finally {
		game.close();
		origin.close();
		connection.close();
	}
});

// The publisher broke its contract or a read failed. Either way the last good status stays up while
// the reader backs off, then follows the same broadcast again.
test.each(["fails the schema", "rejects"] as const)("status recovers after a read %s", async (failure) => {
	const clock = new Manual();
	onTestFinished(clock.install().close);
	// Wrapped rather than replaced, so every read still reaches the track.
	const read = Json.Snapshot.Consumer.prototype.latest;
	let failing = false;
	using latest = spyOn(Json.Snapshot.Consumer.prototype, "latest").mockImplementation(async function (
		this: Json.Snapshot.Consumer<unknown>,
	) {
		const next = await read.call(this);
		if (failing) throw new Error("transient");
		return next;
	} as typeof read);
	const error = spyOn(console, "error").mockImplementation(() => {});

	const connection = new Moq.Connection({ enabled: false });
	const origin = new Moq.Origin.Producer();
	const publication = origin.route(Moq.Path.from("game", "test"));
	publication.broadcast.createTrack("catalog.json");
	const track = publication.broadcast.createTrack("status");
	if (!track) throw new Error("the track already exists");

	// One finished group per status, so between statuses the loop waits on the next group.
	const publish = (value: unknown) => {
		track
			.appendGroup({
				payload: new TextEncoder().encode(JSON.stringify(value)),
				timestamp: Moq.Time.Timestamp.unscaled((track.largest()?.group ?? -1n) + 1n),
			})
			.finish();
	};

	const game = new Game({
		sessionId: "test",
		connection,
		origin,
		expanded: new Moq.Signals.Signal<string | undefined>(undefined),
		gamePrefix: "game",
		viewerPrefix: "viewer",
	});

	try {
		const valid = wire.status;
		publish(valid);
		await settle(30);
		expect(game.status.peek()).toEqual(valid);

		using warning = spyOn(console, "warn").mockImplementation(() => {});
		const warned = () => warning.mock.calls.filter(([msg]) => msg === "boy: status read failed, retrying").length;
		failing = failure === "rejects";
		publish(failing ? { ...valid, location: "lost" } : { buttons: "a" });
		await settle(30);
		expect(game.status.peek()).toEqual(valid);

		expect(warned()).toBe(1);

		// Each failure doubles the wait: a second, then two.
		for (const wait of [1000, 2000]) {
			latest.mockClear();
			await clock.advance(Duration.millis(wait - 1));
			await settle(30);
			expect(latest).not.toHaveBeenCalled();
			await clock.advance(Duration.millis(1));
			await settle(30);
			expect(latest).toHaveBeenCalledTimes(1);
		}
		failing = false;
		const recovered = { ...valid, location: "recovered" };
		publish(recovered);
		await clock.advance(Duration.secs(4));
		await settle(30);
		expect(game.status.peek()).toEqual(recovered);

		// A good read resets the wait.
		latest.mockClear();
		publish({ buttons: "a" });
		await settle(30);
		const again = { ...valid, location: "again" };
		publish(again);
		await clock.advance(Duration.secs(1));
		await settle(30);
		expect(game.status.peek()).toEqual(again);

		// Going away mid-backoff stops the retries.
		publish({ buttons: "a" });
		await settle(30);
		publication.close();
		await settle(30);
		expect(game.status.peek()).toBeUndefined();
		latest.mockClear();
		await clock.advance(Duration.secs(60));
		await settle(30);
		expect(latest).not.toHaveBeenCalled();
		expect(error).not.toHaveBeenCalled();
	} finally {
		game.close();
		origin.close();
		connection.close();
		error.mockRestore();
	}
});

test("status clears stale state and recovers with backoff after clean track EOF", async () => {
	const clock = new Manual();
	onTestFinished(clock.install().close);
	using latest = spyOn(Json.Snapshot.Consumer.prototype, "latest");
	using warning = spyOn(console, "warn").mockImplementation(() => {});
	using error = spyOn(console, "error").mockImplementation(() => {});

	const connection = new Moq.Connection({ enabled: false });
	Object.defineProperty(connection, "status", { value: new Moq.Signals.Signal("connected") });
	const origin = new Moq.Origin.Producer();
	const publication = origin.route(Moq.Path.from("game", "test"));
	publication.broadcast.createTrack("catalog.json");

	const makeTrack = () => {
		const track = publication.broadcast.createTrack("status");
		if (!track) throw new Error("the track already exists");
		const publish = (value: unknown) => {
			track
				.appendGroup({
					payload: new TextEncoder().encode(JSON.stringify(value)),
					timestamp: Moq.Time.Timestamp.unscaled((track.largest()?.group ?? -1n) + 1n),
				})
				.finish();
		};
		return { track, publish };
	};

	const first = makeTrack();
	const game = new Game({
		sessionId: "test",
		connection,
		origin,
		expanded: new Moq.Signals.Signal<string | undefined>("test"),
		gamePrefix: "game",
		viewerPrefix: "viewer",
	});

	try {
		await clock.advance(Duration.millis(17));
		game.hold("key", "a");
		await settle();
		const viewer = game.viewerId.peek();
		if (!viewer) throw new Error("no viewer");
		await clock.advance(Duration.millis(32));

		const valid = { ...wire.status, echoes: { [viewer]: wire.echo } };
		first.publish(valid);
		await settle(30);
		expect(game.status.peek()).toEqual(valid);
		expect(game.controlMs.peek()).toBe(32);

		// Ending the status track cleanly while the broadcast stays active clears stale status
		// and RTT immediately, then backs off and retries instead of exiting the loop forever.
		first.track.finish();
		first.track.close();
		publication.broadcast.removeTrack("status");
		const empty = publication.broadcast.createTrack("status");
		if (!empty) throw new Error("duplicate status track");
		empty.finish();
		empty.close();
		await settle(30);
		expect(game.status.peek()).toBeUndefined();
		expect(game.controlMs.peek()).toBeUndefined();

		for (const wait of [1000, 2000]) {
			latest.mockClear();
			await clock.advance(Duration.millis(wait - 1));
			await settle(30);
			expect(latest).not.toHaveBeenCalled();
			await clock.advance(Duration.millis(1));
			await settle(30);
			expect(latest).toHaveBeenCalledTimes(1);
			expect(game.status.peek()).toBeUndefined();
		}

		// A fresh status track on the same active broadcast recovers after the 4 s backoff.
		publication.broadcast.removeTrack("status");
		const second = makeTrack();
		const recovered = { ...wire.status, location: "recovered" };
		second.publish(recovered);
		await clock.advance(Duration.secs(4));
		await settle(30);
		expect(game.status.peek()).toEqual(recovered);

		// A good read resets the retry backoff back to 1 s.
		second.track.finish();
		second.track.close();
		publication.broadcast.removeTrack("status");
		await settle(30);
		expect(game.status.peek()).toBeUndefined();
		const third = makeTrack();
		const again = { ...wire.status, location: "again" };
		third.publish(again);
		await clock.advance(Duration.secs(1));
		await settle(30);
		expect(game.status.peek()).toEqual(again);

		// Closing the broadcast mid-backoff stops all retries.
		third.track.finish();
		third.track.close();
		publication.broadcast.removeTrack("status");
		await settle(30);
		publication.close();
		await settle(30);
		latest.mockClear();
		await clock.advance(Duration.secs(60));
		await settle(30);
		expect(latest).not.toHaveBeenCalled();
		expect(warning).not.toHaveBeenCalled();
		expect(error).not.toHaveBeenCalled();
	} finally {
		game.close();
		origin.close();
		connection.close();
	}
});

// The viewer's command broadcast at {viewerPrefix}/{game}/{viewerId}, read as the emulator does.
async function commandTrack(origin: Moq.Origin.Producer, viewerId: string) {
	const request = origin.consume().request(Moq.Path.from("viewer", "test", viewerId));
	await settle();
	const broadcast = request.active.peek();
	if (!broadcast) throw new Error("no command broadcast");
	return broadcast.track("command");
}

async function commands(origin: Moq.Origin.Producer, viewerId: string) {
	return new Json.Snapshot.Consumer<Record<string, unknown>>({ track: await commandTrack(origin, viewerId) });
}

test("input publishes a command broadcast until the idle timer or deactivation closes it", async () => {
	const clock = new Manual();
	onTestFinished(clock.install().close);

	const connection = new Moq.Connection({ enabled: false });
	// The broadcast waits for a live connection; the emulator reads the same origin instead of a relay.
	Object.defineProperty(connection, "status", { value: new Moq.Signals.Signal("connected") });
	const origin = new Moq.Origin.Producer();
	const game = new Game({
		sessionId: "test",
		connection,
		origin,
		expanded: new Moq.Signals.Signal<string | undefined>(undefined),
		gamePrefix: "game",
		viewerPrefix: "viewer",
	});

	try {
		game.hovered.set(true);
		game.heldButtons.add("a");
		game.sendButtons();
		await settle();

		const first = game.viewerId.peek();
		expect(game.localButtons.peek()).toEqual(["a"]);
		expect(first).toHaveLength(6);
		const reader = await commands(origin, first as string);
		expect((await reader.next())?.value).toEqual({
			type: "buttons",
			buttons: ["a"],
			timestamps: [],
			seq: 1,
			sent_ms: 0,
		});

		// A later command is a delta on the same track.
		game.heldButtons.delete("a");
		game.sendButtons();
		expect(game.localButtons.peek()).toEqual([]);
		expect((await reader.next())?.value).toEqual({ type: "buttons", buttons: [], timestamps: [], seq: 2, sent_ms: 0 });

		// A minute without input withdraws the broadcast, so the emulator counts this viewer gone.
		await clock.advance(Duration.secs(60));
		expect(game.viewerId.peek()).toBeUndefined();
		expect(await reader.next()).toBeUndefined();

		// The next input publishes under a new id, and leaving the tile withdraws it.
		game.sendCommand({ type: "reset" });
		await settle();
		const second = game.viewerId.peek();
		expect(second).toBeDefined();
		expect(second).not.toBe(first);
		const again = await commands(origin, second as string);
		expect((await again.next())?.value).toEqual(wire.commands.reset);

		// A repeated reset is its own command, not an unchanged value the producer skips.
		game.sendCommand({ type: "reset" });
		expect((await again.next())?.value).toEqual({ type: "reset", timestamps: [], seq: 4 });

		game.hovered.set(false);
		await settle();
		expect(game.viewerId.peek()).toBeUndefined();
		expect(await again.next()).toBeUndefined();
	} finally {
		game.close();
		origin.close();
		connection.close();
	}
});

test("source-counted holds keep a command route alive until every source releases", async () => {
	const clock = new Manual();
	onTestFinished(clock.install().close);
	const connection = new Moq.Connection({ enabled: false });
	Object.defineProperty(connection, "status", { value: new Moq.Signals.Signal("connected") });
	const origin = new Moq.Origin.Producer();
	const game = new Game({
		sessionId: "test",
		connection,
		origin,
		expanded: new Moq.Signals.Signal("test"),
		gamePrefix: "game",
		viewerPrefix: "viewer",
	});
	try {
		game.hold("keyboard:KeyX", "a");
		game.hold("pointer:7", "a");
		await settle();
		const viewer = game.viewerId.peek();
		expect(viewer).toBeDefined();
		game.release("pointer:7");
		await clock.advance(Duration.secs(60));
		expect(game.viewerId.peek()).toBe(viewer);
		game.release("keyboard:KeyX");
		await clock.advance(Duration.secs(60));
		expect(game.viewerId.peek()).toBeUndefined();
	} finally {
		game.close();
		origin.close();
		connection.close();
	}
});

test("same-millisecond commands roll over after 256 frames and reconnect with a fresh clock", async () => {
	onTestFinished(new Manual().install().close);

	const connection = new Moq.Connection({ enabled: false });
	const status = new Moq.Signals.Signal<string>("connected");
	Object.defineProperty(connection, "status", { value: status });
	const origin = new Moq.Origin.Producer();
	const game = new Game({
		sessionId: "test",
		connection,
		origin,
		expanded: new Moq.Signals.Signal<string | undefined>(undefined),
		gamePrefix: "game",
		viewerPrefix: "viewer",
	});

	try {
		game.hovered.set(true);
		game.sendCommand({ type: "reset" });
		await settle();

		const first = game.viewerId.peek() as string;
		const track = await commandTrack(origin, first);
		const groups = track.subscribe();
		const reader = new Json.Snapshot.Consumer<Record<string, unknown>>({ track });
		const start = Moq.Time.Timestamp.now().asMillis();
		expect((await groups.largest())?.group).toBe(BigInt(start));
		expect((await reader.next())?.at.asMillis()).toBe(start);

		// Reading each edit yields to the signal effect so commands cannot coalesce.
		for (let seq = 2; seq <= 257; seq++) {
			game.sendCommand({ type: "reset" });
			const command = await reader.next();
			expect(command?.value.seq).toBe(seq);
			expect(command?.at.asMillis()).toBe(start + seq - 1);
		}
		expect((await groups.largest())?.group).toBe(BigInt(start + 256));
		groups.close();
		reader.close();

		status.set("connecting");
		await settle();
		status.set("connected");
		await settle();
		game.sendCommand({ type: "reset" });
		await settle();
		const second = game.viewerId.peek() as string;
		expect(second).not.toBe(first);
		const again = await commands(origin, second);
		expect((await again.next())?.at.asMillis()).toBe(start);
		again.close();
	} finally {
		game.close();
		origin.close();
		connection.close();
	}
});

// Input given while offline would land late, out of context; a reset pressed then must not fire on reconnect.
test("a command sent while disconnected is dropped, not replayed on reconnect", async () => {
	onTestFinished(new Manual().install().close);

	const connection = new Moq.Connection({ enabled: false });
	const status = new Moq.Signals.Signal<string>("connecting");
	Object.defineProperty(connection, "status", { value: status });
	const origin = new Moq.Origin.Producer();
	const game = new Game({
		sessionId: "test",
		connection,
		origin,
		expanded: new Moq.Signals.Signal<string | undefined>(undefined),
		gamePrefix: "game",
		viewerPrefix: "viewer",
	});

	try {
		game.hovered.set(true);
		game.sendCommand({ type: "reset" });
		await settle();

		status.set("connected");
		await settle(50);
		expect(game.viewerId.peek()).toBeUndefined();

		game.heldButtons.add("a");
		game.sendButtons();
		await settle();
		const reader = await commands(origin, game.viewerId.peek() as string);
		expect((await reader.next())?.value).toEqual({
			type: "buttons",
			buttons: ["a"],
			timestamps: [],
			seq: 1,
			sent_ms: 0,
		});
	} finally {
		game.close();
		origin.close();
		connection.close();
	}
});

test("commands are dropped while inactive and held buttons clear on disconnect", async () => {
	onTestFinished(new Manual().install().close);

	const connection = new Moq.Connection({ enabled: false });
	const status = new Moq.Signals.Signal<string>("connected");
	Object.defineProperty(connection, "status", { value: status });
	const origin = new Moq.Origin.Producer();
	const game = new Game({
		sessionId: "test",
		connection,
		origin,
		expanded: new Moq.Signals.Signal<string | undefined>(undefined),
		gamePrefix: "game",
		viewerPrefix: "viewer",
	});

	try {
		// While inactive, commands and button holds are dropped and never replay on activation.
		game.sendCommand({ type: "reset" });
		game.hold("keyboard:KeyX", "a");
		await settle();
		expect(game.heldButtons.size).toBe(0);
		expect(game.localButtons.peek()).toEqual([]);
		expect(game.viewerId.peek()).toBeUndefined();

		game.hovered.set(true);
		await settle(50);
		expect(game.viewerId.peek()).toBeUndefined();

		// Active + connected holds publish normally.
		game.hold("keyboard:KeyX", "a");
		await settle();
		expect(game.heldButtons.has("a")).toBe(true);
		expect(game.localButtons.peek()).toEqual(["a"]);
		expect(game.viewerId.peek()).toBeDefined();

		// Losing the connection withdraws the route and clears local/held button state.
		status.set("connecting");
		await settle();
		expect(game.viewerId.peek()).toBeUndefined();
		expect(game.heldButtons.size).toBe(0);
		expect(game.localButtons.peek()).toEqual([]);

		// Presses while disconnected cannot repopulate held or local button state.
		game.hold("keyboard:KeyZ", "b");
		game.heldButtons.add("start");
		game.sendButtons();
		await settle();
		expect(game.heldButtons.size).toBe(0);
		expect(game.localButtons.peek()).toEqual([]);

		// Reconnecting sends nothing stale; only a fresh press goes out.
		status.set("connected");
		await settle(50);
		expect(game.viewerId.peek()).toBeUndefined();

		game.hold("keyboard:KeyZ", "b");
		await settle();
		const reader = await commands(origin, game.viewerId.peek() as string);
		expect((await reader.next())?.value).toEqual({
			type: "buttons",
			buttons: ["b"],
			timestamps: [],
			seq: 2,
			sent_ms: 0,
		});
		reader.close();
	} finally {
		game.close();
		origin.close();
		connection.close();
	}
});

test("a command names the picked controller only where there is a choice", async () => {
	onTestFinished(new Manual().install().close);

	const connection = new Moq.Connection({ enabled: false });
	Object.defineProperty(connection, "status", { value: new Moq.Signals.Signal("connected") });
	const origin = new Moq.Origin.Producer();
	const game = new Game({
		sessionId: "test",
		connection,
		origin,
		expanded: new Moq.Signals.Signal<string | undefined>(undefined),
		gamePrefix: "game",
		viewerPrefix: "viewer",
	});

	try {
		game.hovered.set(true);
		game.status.set({ buttons: [], latency: {}, controllers: 2 });
		await settle();
		expect(game.controllers.peek()).toBe(2);

		// Picking a controller joins it, taking a held button along.
		game.heldButtons.add("a");
		game.selectController(1);
		await settle();
		const reader = await commands(origin, game.viewerId.peek() as string);
		expect((await reader.next())?.value).toEqual({ ...wire.commands.multi, sent_ms: 0 });

		// The game restarts with a single controller.
		game.status.set({ buttons: [], latency: {} });
		await settle();
		expect(game.controller.peek()).toBe(0);
		game.sendButtons();
		expect((await reader.next())?.value).toEqual({ ...wire.commands.single, sent_ms: 0 });

		game.status.set({ buttons: [], latency: {}, controllers: 1e9 });
		await settle();
		expect(game.controllers.peek()).toBe(4);
	} finally {
		game.close();
		origin.close();
		connection.close();
	}
});

test("button RTT needs our own echo and works across old and new emulator snapshots", async () => {
	const clock = new Manual();
	onTestFinished(clock.install().close);
	const connection = new Moq.Connection({ enabled: false });
	Object.defineProperty(connection, "status", { value: new Moq.Signals.Signal("connected") });
	const origin = new Moq.Origin.Producer();
	const { broadcast } = origin.route(Moq.Path.from("game/test"));
	broadcast.createTrack("catalog.json");
	const track = broadcast.createTrack("status");
	if (!track) throw new Error("duplicate status");
	const producer = new Json.Snapshot.Producer({ track });
	const game = new Game({
		sessionId: "test",
		connection,
		origin,
		expanded: new Moq.Signals.Signal<string | undefined>("test"),
		gamePrefix: "game",
		viewerPrefix: "viewer",
	});
	try {
		await clock.advance(Duration.millis(17));
		game.hold("key", "a");
		await settle();
		const viewer = game.viewerId.peek();
		if (!viewer) throw new Error("no viewer");
		const reader = await commands(origin, viewer);
		expect((await reader.next())?.value).toEqual(wire.stamped);
		producer.update(wire.status, Moq.Time.Timestamp.unscaled(1n));
		await settle(30);
		expect(game.status.peek()).toEqual(wire.status);
		expect(game.controlMs.peek()).toBeUndefined();
		await clock.advance(Duration.millis(32));
		const stamped = { ...wire.status, echoes: { [viewer]: wire.echo } };
		// The published viewer validates only the original fields and strips additions.
		const legacy = z.omit(GameStatusSchema, { echoes: true });
		expect(legacy.parse(stamped)).toEqual(wire.status);
		producer.update(stamped, Moq.Time.Timestamp.unscaled(2n));
		await settle(30);
		expect(game.controlMs.peek()).toBe(32);
		await clock.advance(Duration.millis(99));
		producer.update(
			{ ...wire.status, location: "elsewhere", echoes: { [viewer]: wire.echo } },
			Moq.Time.Timestamp.unscaled(3n),
		);
		await settle(30);
		expect(game.controlMs.peek()).toBe(32);
		game.expanded.set(undefined);
		await settle();
		expect(game.controlMs.peek()).toBeUndefined();
	} finally {
		game.close();
		origin.close();
		connection.close();
	}
});

test("native dimensions come from the catalog", () => {
	expect(nativeDimensions(undefined)).toBeUndefined();
	expect(nativeDimensions({ renditions: {} })).toBeUndefined();
	expect(nativeDimensions({ renditions: { video: {} } })).toBeUndefined();
	const renditions = {
		low: { codedWidth: 128, codedHeight: 120 },
		high: { codedWidth: 256, codedHeight: 240 },
	};
	expect(nativeDimensions({ renditions })).toEqual({ width: 256, height: 240 });
	expect(nativeDimensions({ renditions, display: { width: 320, height: 240 } })).toEqual({ width: 320, height: 240 });
});
