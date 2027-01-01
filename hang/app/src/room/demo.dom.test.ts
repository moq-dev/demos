import { afterEach, beforeEach, expect, test } from "bun:test";
import * as Clock from "@moq/clock";
import { Manual } from "@moq/clock/test";
import * as Catalog from "@moq/hang/catalog";
import * as Json from "@moq/json";
import * as Moq from "@moq/net";
import { Effect, Signal } from "@moq/signals";
import type * as Watch from "@moq/watch";
import Settings from "../settings";
import { Canvas } from "./canvas";
import * as Demo from "./demo";
import { Bounds, Vector } from "./geometry";
import { Room } from "./index";
import { Local } from "./local";

Object.assign(navigator, { mediaDevices: Object.assign(new EventTarget(), { enumerateDevices: async () => [] }) });
// Tile avatars resolve relative to the room's page.
location.href = "https://hang.test/@room";

let clock: Manual;
let installed: Clock.Installed;
let canvas: Canvas;
let room: Room;
let participant: Local;
let origin: Moq.Origin.Producer;
let status: Signal<Moq.Connection.Status>;
let demoOrigin: Moq.Origin.Producer;
let demoError: Signal<Error | undefined>;
// Each connection the demo dialed, and whether it was closed.
let dialed: { closed: boolean }[];
const settle = (millis = 0) => clock.advance(Clock.Duration.millis(millis));

beforeEach(async () => {
	clock = new Manual();
	installed = clock.install();
	origin = new Moq.Origin.Producer();
	status = new Signal<Moq.Connection.Status>("connecting");
	demoOrigin = new Moq.Origin.Producer();
	demoError = new Signal<Error | undefined>(undefined);
	dialed = [];

	const connection = Object.assign(new Moq.Connection(), { origin: new Signal(origin), status });
	const element = document.createElement("canvas");
	element.getBoundingClientRect = () => new DOMRect(0, 0, 1000, 1000);
	canvas = new Canvas(element);
	canvas.viewport.set(Vector.create(1000, 1000));
	const dialDemo = () => {
		const demo = Object.assign(new Moq.Connection(), { origin: new Signal(demoOrigin), error: demoError });
		const dial = { closed: false };
		dialed.push(dial);
		const close = demo.close.bind(demo);
		demo.close = () => {
			dial.closed = true;
			close();
		};
		return demo;
	};
	participant = new Local({ connection, identity: Moq.Path.from("me") });
	room = new Room({ connection, local: participant, canvas, dialDemo });
	await settle();
});

afterEach(() => {
	room.close();
	participant.close();
	room.connection.close();
	canvas.close();
	origin.close();
	demoOrigin.close();
	installed.close();
});

function serve(origin: Moq.Origin.Producer, path: string) {
	const publisher = origin.route(Moq.Path.from(path)).broadcast;
	const track = publisher.createTrack(Catalog.TRACK, { timescale: Moq.Time.Timescale.MILLI });
	if (!track) throw new Error("the catalog track was refused");
	new Json.Snapshot.Producer<Catalog.Root>({ track, deltas: false }).update({}, Moq.Time.Timestamp.now());
	return publisher;
}

async function add() {
	serve(demoOrigin, Demo.PATH);
	room.demo.enabled.set(true);
	await settle();
	const tile = room.space.lookup.get(Demo.PATH);
	if (tile?.source.role !== "watch") throw new Error("missing demo tile");
	return { tile, source: tile.source };
}

function mouse(type: string, x: number) {
	canvas.element.dispatchEvent(new MouseEvent(type, { clientX: x, clientY: 100 }));
}

test("a visitor alone in a connected room is offered the demo, which dials nothing until they take it", async () => {
	await settle(5000);
	expect(room.demo.alone.peek()).toBe(false);

	status.set("connected");
	await settle();
	expect(room.demo.alone.peek()).toBe(false);
	await settle(500);
	expect(room.demo.alone.peek()).toBe(true);
	expect(dialed).toEqual([]);
	expect(room.space.lookup.has(Demo.PATH)).toBe(false);

	const peer = serve(origin, "alice/camera");
	await settle(5000);
	expect(room.demo.alone.peek()).toBe(false);
	peer.close();
	await settle(500);
	expect(room.demo.alone.peek()).toBe(true);
});

test("the demo tile drags, pans, and zooms on this page alone", async () => {
	const { tile, source } = await add();
	expect(dialed).toEqual([{ closed: false }]);
	expect(source.user.name.peek()).toBe(Demo.NAME);
	// It is no participant.
	expect(room.names.peek().size).toBe(0);

	tile.bounds.set(new Bounds(Vector.create(0, 0), Vector.create(200, 200)));
	mouse("mousedown", 100);
	mouse("mousemove", 900);
	mouse("mouseup", 900);
	expect(tile.position.peek().x).toBeCloseTo(0.4);
	expect(source.audio.pan.peek()).toBe(0);
	for (let i = 0; i < 500; i++) tile.step();
	expect(source.audio.pan.peek()).toBeCloseTo(0.4, 1);

	const at = tile.bounds.peek().middle();
	const wheel = Object.assign(new WheelEvent("wheel", { deltaY: -100 }), { clientX: at.x, clientY: at.y });
	canvas.element.dispatchEvent(wheel);
	expect(tile.position.peek().s).toBeGreaterThan(1);

	// Nothing about it is asked of peers.
	expect(participant.camera.location.peers.positions.peek()).toBeUndefined();
	expect(participant.camera.location.live.peer.peek()).toBeUndefined();
});

test("removing the demo closes its connection and leaves ours publishing", async () => {
	const { broadcast } = participant.camera;
	const published = broadcast.out.active.peek();
	expect(published).toBeDefined();
	await add();
	room.demo.enabled.set(false);
	await settle();
	expect(dialed).toEqual([{ closed: true }]);
	expect(room.space.lookup.has(Demo.PATH)).toBe(false);
	expect(broadcast.out.active.peek()).toBe(published);
	expect(participant.core.enabled.peek()).toBe(true);
	await settle(1000);

	// Adding it again dials afresh, and leaving the room closes that too.
	await add();
	expect(dialed).toEqual([{ closed: true }, { closed: false }]);
	room.close();
	expect(dialed).toEqual([{ closed: true }, { closed: true }]);
});

test("someone joining offers to remove the demo until answered, and again for the next arrival", async () => {
	await add();
	expect(room.demo.crowded.peek()).toBe(false);
	const alice = serve(origin, "alice/camera");
	await settle();
	expect(room.demo.crowded.peek()).toBe(true);
	expect(dialed).toEqual([{ closed: false }]);

	// Keeping it settles the question while anyone is still here.
	room.demo.crowded.set(false);
	const bob = serve(origin, "bob/camera");
	await settle();
	expect(room.demo.crowded.peek()).toBe(false);

	alice.close();
	bob.close();
	await settle();
	serve(origin, "carol/camera");
	await settle();
	expect(room.demo.crowded.peek()).toBe(true);
	room.demo.enabled.set(false);
	await settle();
	expect(room.demo.crowded.peek()).toBe(false);
});

test("a demo that can't be played says why until it recovers or is removed", async () => {
	await add();
	expect(room.demo.problem.peek()).toBeUndefined();
	demoError.set(new Error("refused"));
	await settle();
	expect(room.demo.problem.peek()).toBe("Couldn't reach the demo stream");
	room.demo.enabled.set(false);
	await settle();
	expect(room.demo.problem.peek()).toBeUndefined();

	const effect = new Effect();
	const source = { status: new Signal<Watch.Status | undefined>("connecting") };
	room.demo.watch(effect, { error: new Signal<Error | undefined>(undefined) }, source);
	for (const [next, problem] of [
		["offline", "The demo stream is offline"],
		["live", undefined],
	] as const) {
		source.status.set(next);
		await settle();
		expect(room.demo.problem.peek()).toBe(problem);
	}
	effect.close();
});

test("a solo demo takes the stage without redialing or moving the spatial tile", async () => {
	const { tile, source } = await add();
	const { player } = source;
	const position = tile.position.peek();
	try {
		for (const mode of ["grid", "speaker", "spatial"] as const) {
			Settings.layout.set(mode);
			await settle();
			expect(source.player).toBe(player);
			expect(dialed).toHaveLength(1);
			expect(tile.position.peek()).toEqual(position);
			if (mode === "speaker") {
				expect(tile.slot.peek()?.strip).toBe(false);
				const local = room.space.lookup.get(participant.camera.name.peek());
				expect(local?.slot.peek()?.strip).toBe(true);
			}
		}
	} finally {
		Settings.layout.set("spatial");
	}
});
