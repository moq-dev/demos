import { afterEach, beforeEach, expect, test } from "bun:test";
import { Duration, type Installed, yieldNow } from "@moq/clock";
import { Manual } from "@moq/clock/test";
import * as Json from "@moq/json";
import * as Moq from "@moq/net";
import { LeaseClient, type Stamp } from "./control.ts";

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

test("a late status for the previous route cannot cancel a fresh claim", () => {
	client.start();
	const previous = required(client.viewer.peek());
	expect(client.status(previous)).toBe("piloted");
	client.stop();
	expect(client.status(previous)).toBe("spectator");
	client.start();
	const current = required(client.viewer.peek());
	expect(client.status(previous)).toBe("autonomous");
	expect(client.viewer.peek()).toBe(current);
	expect(client.status(current)).toBe("piloted");
	expect(client.status(previous)).toBe("spectator");
	expect(client.viewer.peek()).toBeUndefined();
});
