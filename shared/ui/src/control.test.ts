import { afterEach, beforeEach, expect, test } from "bun:test";
import { Duration, type Installed, yieldNow } from "@moq/clock";
import { Manual } from "@moq/clock/test";
import * as Json from "@moq/json";
import * as Moq from "@moq/net";
import { ControlPublisher, LeaseClient, type Stamp } from "./control.ts";

const PREFIX = Moq.Path.from("viewer/fleet/rover");
interface Command {
	type: string;
	seq: number;
	sent_ms: number;
}

let clock: Manual;
let installed: Installed;
let origin: Moq.Origin.Producer;
let client: LeaseClient<Command>;
let route: Moq.Origin.Route;

function required<T>(value: T | undefined): T {
	if (value === undefined) throw new Error("expected an active publication");
	return value;
}

function drive({ sequence, sentMs }: Stamp): Command {
	return { type: "control", seq: sequence, sent_ms: sentMs };
}

beforeEach(() => {
	clock = new Manual();
	installed = clock.install();
	origin = new Moq.Origin.Producer();
	client = new LeaseClient({
		origin: new Moq.Signals.Signal({
			route(path: Moq.Path.Valid, options?: Moq.Origin.RouteOptions) {
				route = origin.route(path, options);
				expect(route.announced).toBe(false);
				return route;
			},
		}),
		viewerPrefix: new Moq.Signals.Signal(PREFIX),
		snapshot: drive,
	});
});

afterEach(() => {
	client.close();
	origin.close();
	installed.close();
});

test("the initial snapshot, one-shot actions and heartbeats use separate groups", async () => {
	client.start();
	expect(route.announced).toBe(true);
	const id = required(client.viewer.peek());
	expect(id).toMatch(/^[0-9a-z]{6}$/);
	const broadcast = await origin.request(Moq.Path.from(PREFIX, id)).broadcast();
	const track = broadcast.track("control");
	const consumer = new Json.Snapshot.Consumer<Command>({ track, delay: Duration.millis(250) });
	try {
		expect((await track.info()).maxAge?.asMillis()).toBe(250);
		expect((await consumer.next())?.value).toEqual({ type: "control", seq: 1, sent_ms: 0 });
		await clock.advance(Duration.millis(248));
		client.send({ once: (stamp) => ({ ...drive(stamp), type: "respawn" }) });
		// Both groups arrive before the worker reads either.
		await clock.advance(Duration.millis(2));
		expect((await consumer.next())?.value).toEqual({ type: "respawn", seq: 2, sent_ms: 248 });
		expect((await consumer.next())?.value).toEqual({ type: "control", seq: 3, sent_ms: 250 });
	} finally {
		consumer.close();
	}
});

test("microsecond echoes preserve sub-millisecond timing even for same-tick sends", async () => {
	client.start();
	const id = required(client.viewer.peek());
	await clock.advance(Duration.micros(12_345));
	const first = required(client.send());
	expect(first.sentMs).toBe(12);
	expect(first.sentUs).toBe(12_345);
	const sameTick = required(client.send());
	expect(sameTick.sentUs).toBe(first.sentUs);
	expect(client.echo(id, sameTick.sequence, sameTick.sentUs)).toBe(0);

	await clock.advance(Duration.micros(1));
	const next = required(client.send());
	expect(next.sentUs).toBe(first.sentUs + 1);
	expect(next.sentMs).toBe(first.sentMs);
	await clock.advance(Duration.micros(1_250));
	expect(client.echo(id, next.sequence, first.sentUs)).toBeUndefined();
	expect(client.echo(id, next.sequence, next.sentUs)).toBe(1.25);
	expect(client.echo(id, next.sequence, next.sentMs)).toBeUndefined();
});

test("status echoes must match this session and supersede older samples", async () => {
	client.start();
	const id = required(client.viewer.peek());
	await yieldNow();
	await clock.advance(Duration.millis(20));
	const { sequence, sentMs } = required(client.send());
	await clock.advance(Duration.millis(15));
	expect(client.echo("other", sequence, sentMs)).toBeUndefined();
	expect(client.echo(id, sequence, sentMs + 1)).toBeUndefined();
	expect(client.echo(id, sequence, sentMs)).toBe(15);
	expect(client.echo(id, sequence)).toBeUndefined();
	expect(client.echo(id, 1)).toBeUndefined();
	const last = required(client.send());
	client.stop();
	client.start();
	expect(client.echo(required(client.viewer.peek()), last.sequence)).toBeUndefined();
});

test("heartbeats cannot keep an idle lease alive", async () => {
	client.start();
	await yieldNow();
	await clock.advance(Duration.secs(29));
	expect(route.announced).toBe(true);
	await clock.advance(Duration.secs(1));
	expect(route.announced).toBe(false);
	expect(client.viewer.peek()).toBeUndefined();
});

test("spectator downgrade and close withdraw only the borrowed control route", async () => {
	client.start();
	expect(client.status(undefined)).toBe("autonomous");
	expect(client.status(client.viewer.peek())).toBe("piloted");
	expect(client.status("bob")).toBe("spectator");
	expect(route.announced).toBe(false);
	client.start();
	await yieldNow();
	route.close();
	await yieldNow();
	expect(client.viewer.peek()).toBeUndefined();
	client.start();
	client.close();
	client.start();
	expect(client.viewer.peek()).toBeUndefined();
	expect(origin.closed.peek()).toBeUndefined();
});

test("a server handback ends heartbeats after ownership was confirmed", () => {
	client.start();
	expect(client.status(client.viewer.peek())).toBe("piloted");
	expect(client.status(undefined)).toBe("autonomous");
	expect(route.announced).toBe(false);
});

test("out-of-order status across rapid restarts cannot demote or cancel a new claim", () => {
	const retired: string[] = [];
	for (let i = 0; i < 17; i++) {
		client.start();
		const id = required(client.viewer.peek());
		retired.push(id);
		expect(client.status(id)).toBe("piloted");
		client.stop();
		expect(client.status(id)).toBe("autonomous");
	}
	expect(client.status(retired[0])).toBe("spectator");
	client.start();
	const current = required(client.viewer.peek());
	for (const previous of retired.slice(1).reverse()) expect(client.status(previous)).toBe("autonomous");
	expect(client.status(current)).toBe("piloted");
	for (const previous of retired.slice(1)) expect(client.status(previous)).toBe("piloted");
	expect(client.viewer.peek()).toBe(current);
	expect(client.status(undefined)).toBe("autonomous");
	expect(client.viewer.peek()).toBeUndefined();
});

test("held input suspends idle expiry until release, then onStop runs exactly once", async () => {
	let stops = 0;
	const publisher = new ControlPublisher({
		origin: new Moq.Signals.Signal(origin),
		viewerPrefix: new Moq.Signals.Signal(PREFIX),
		snapshot: drive,
		onStop: () => stops++,
	});
	try {
		publisher.start();
		const id = required(publisher.viewer.peek());
		publisher.send({ held: true });
		await clock.advance(Duration.secs(60));
		expect(publisher.viewer.peek()).toBe(id);
		expect(required(publisher.send()).sequence).toBe(3);
		await clock.advance(Duration.secs(29));
		expect(stops).toBe(0);
		await clock.advance(Duration.secs(1));
		expect(stops).toBe(1);
		expect(publisher.send()).toBeUndefined();
		publisher.stop();
	} finally {
		publisher.close();
	}
	expect(stops).toBe(1);
});

test("prefix and origin changes withdraw the old route before another send or on the next effect", async () => {
	const connected = new Moq.Signals.Signal<Moq.Origin.Producer | undefined>(origin);
	const prefix = new Moq.Signals.Signal(PREFIX);
	let stops = 0;
	const publisher = new ControlPublisher({
		origin: connected,
		viewerPrefix: prefix,
		snapshot: drive,
		onStop: () => stops++,
	});
	try {
		publisher.start();
		await yieldNow();
		prefix.set(Moq.Path.from("viewer/other"));
		expect(publisher.send()).toBeUndefined();
		expect(stops).toBe(1);
		publisher.start();
		await yieldNow();
		connected.set(undefined);
		await yieldNow();
		expect(publisher.viewer.peek()).toBeUndefined();
		publisher.start();
		expect(publisher.viewer.peek()).toBeUndefined();
		expect(stops).toBe(2);
	} finally {
		publisher.close();
	}
});

test("only the newest 256 unacknowledged sends can match an echo", () => {
	const publisher = new ControlPublisher({
		origin: new Moq.Signals.Signal(origin),
		viewerPrefix: new Moq.Signals.Signal(PREFIX),
		snapshot: drive,
	});
	try {
		publisher.start();
		const id = required(publisher.viewer.peek());
		for (let i = 0; i < 256; i++) publisher.send();
		expect(publisher.echo(id, 1)).toBeUndefined();
		expect(publisher.echo(id, 2)).toBe(0);
		expect(publisher.echo(id, 257)).toBe(0);
	} finally {
		publisher.close();
	}
});

for (const failure of ["snapshot", "announce"]) {
	test(`a failed ${failure} closes only the provisional route, never retiring a viewer`, () => {
		let closes = 0;
		let stops = 0;
		let failedId = "";
		let fail = true;
		const lease = new LeaseClient({
			origin: new Moq.Signals.Signal({
				route(path: Moq.Path.Valid, options?: Moq.Origin.RouteOptions) {
					const opened = origin.route(path, options);
					if (fail) {
						failedId = required(path.split("/").pop());
						const close = opened.close.bind(opened);
						opened.close = () => {
							closes++;
							close();
						};
						if (failure === "announce")
							opened.announce = () => {
								throw new Error(failure);
							};
					}
					return opened;
				},
			}),
			viewerPrefix: new Moq.Signals.Signal(PREFIX),
			snapshot: (stamp) => {
				if (fail && failure === "snapshot") throw new Error(failure);
				return drive(stamp);
			},
			onStop: () => stops++,
		});
		try {
			expect(() => lease.start()).toThrow(failure);
			expect(lease.viewer.peek()).toBeUndefined();
			expect(lease.status(failedId)).toBe("spectator");
			expect([closes, stops]).toEqual([1, 0]);
			fail = false;
			lease.start();
			const id = required(lease.viewer.peek());
			expect(lease.echo(id, 1)).toBeUndefined();
			expect(lease.echo(id, 2)).toBe(0);
		} finally {
			lease.close();
		}
		expect([closes, stops]).toEqual([1, 1]);
	});
}

test("rapid send() calls reuse one idle timer per window and expire accurately after the last send", async () => {
	let timers = 0;
	const original = Moq.Signals.Effect.prototype.timer;
	Moq.Signals.Effect.prototype.timer = function (fn, duration) {
		timers++;
		return original.call(this, fn, duration);
	};
	const publisher = new ControlPublisher({
		origin: new Moq.Signals.Signal(origin),
		viewerPrefix: new Moq.Signals.Signal(PREFIX),
		snapshot: drive,
	});
	try {
		publisher.start();
		await yieldNow();
		expect(timers).toBe(1);
		// 1,800 sends across 28.8 s (~62.5 Hz) must not recreate the idle timer.
		for (let i = 0; i < 1800; i++) {
			await clock.advance(Duration.millis(16));
			publisher.send();
		}
		expect(timers).toBe(1);
		expect(publisher.viewer.peek()).toBeDefined();
		// At 30 s the single timer wakes and reschedules once for the remaining 28.8 s.
		await clock.advance(Duration.millis(1200));
		expect(timers).toBe(2);
		expect(publisher.viewer.peek()).toBeDefined();
		// Still alive 1 ms before the rescheduled deadline, stopped at the exact deadline.
		await clock.advance(Duration.millis(28_799));
		expect(publisher.viewer.peek()).toBeDefined();
		await clock.advance(Duration.millis(1));
		expect(publisher.viewer.peek()).toBeUndefined();
		expect(timers).toBe(2);
	} finally {
		publisher.close();
		Moq.Signals.Effect.prototype.timer = original;
	}
});

test("start({ held: true }) suspends idle expiry with zero timers until an unheld send", async () => {
	let timers = 0;
	const original = Moq.Signals.Effect.prototype.timer;
	Moq.Signals.Effect.prototype.timer = function (fn, duration) {
		timers++;
		return original.call(this, fn, duration);
	};
	const publisher = new ControlPublisher({
		origin: new Moq.Signals.Signal(origin),
		viewerPrefix: new Moq.Signals.Signal(PREFIX),
		snapshot: drive,
	});
	try {
		publisher.start({ held: true });
		await clock.advance(Duration.secs(60));
		expect(timers).toBe(0);
		expect(publisher.viewer.peek()).toBeDefined();
		publisher.send();
		await yieldNow();
		expect(timers).toBe(1);
		await clock.advance(Duration.secs(29));
		expect(publisher.viewer.peek()).toBeDefined();
		await clock.advance(Duration.secs(1));
		expect(publisher.viewer.peek()).toBeUndefined();
	} finally {
		publisher.close();
		Moq.Signals.Effect.prototype.timer = original;
	}
});
