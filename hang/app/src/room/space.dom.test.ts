import { afterEach, beforeEach, expect, mock, spyOn, test } from "bun:test";
import * as Clock from "@moq/clock";
import { Manual } from "@moq/clock/test";
import * as Catalog from "@moq/hang/catalog";
import * as Json from "@moq/json";
import * as Moq from "@moq/net";
import { Metadata } from "@moq/room";
import { Signal } from "@moq/signals";
import Settings from "../settings";
import { Canvas, FADE } from "./canvas";
import { Bounds, Vector } from "./geometry";
import { GLContext } from "./gl/context";
import { Room } from "./index";
import { Local } from "./local";
import { LIVE_EXPIRY } from "./metadata";

Object.assign(navigator, { mediaDevices: Object.assign(new EventTarget(), { enumerateDevices: async () => [] }) });
// Tile avatars resolve relative to the room's page.
location.href = "https://hang.test/@room";

let clock: Manual;
let installed: Clock.Installed;
let origin: Moq.Origin.Producer;
let room: Room;
let participant: Local;
let canvas: Canvas;
const settle = () => clock.advance(Clock.Duration.ZERO);
const fade = Clock.Duration.millis(FADE);

beforeEach(async () => {
	clock = new Manual();
	installed = clock.install();
	origin = new Moq.Origin.Producer();
	const connection = Object.assign(new Moq.Connection(), { origin: new Signal(origin) });
	const element = document.createElement("canvas");
	element.getBoundingClientRect = () => new DOMRect(0, 0, 1000, 1000);
	canvas = new Canvas(element);
	canvas.viewport.set(Vector.create(1000, 1000));
	participant = new Local({ connection, identity: Moq.Path.from("me") });
	room = new Room({ connection, local: participant, canvas });
	await settle();
});

afterEach(() => {
	room.close();
	participant.close();
	room.connection.close();
	canvas.close();
	origin.close();
	installed.close();
});

function announce(path: string) {
	const publisher = origin.route(Moq.Path.from(path)).broadcast;
	const track = publisher.createTrack(Catalog.TRACK, { timescale: Moq.Time.Timescale.MILLI });
	if (!track) throw new Error("the catalog track was refused");
	return { publisher, track };
}

async function peer(path = "alice/camera") {
	const { publisher, track } = announce(path);
	await settle();
	const tile = room.space.lookup.get(path);
	if (tile?.source.role !== "watch") throw new Error("missing remote tile");
	tile.bounds.set(new Bounds(Vector.create(0, 0), Vector.create(200, 200)));
	tile.source.location.window.handle.set("alice");
	await settle();
	return { tile, source: tile.source, publisher, track };
}

function mouse(type: string, x = 100) {
	canvas.element.dispatchEvent(new MouseEvent(type, { clientX: x, clientY: 100 }));
}

// happy-dom's WheelEvent omits the mouse coordinates.
function wheel(deltaY: number) {
	canvas.element.dispatchEvent(Object.assign(new WheelEvent("wheel", { deltaY }), { clientX: 100, clientY: 100 }));
}

// Fingers down at each of `xs`, or lifting both when there are none.
function touch(type: string, xs: number[]) {
	const targetTouches = xs.map((clientX, identifier) => ({ identifier, clientX, clientY: 100 }));
	const changedTouches = xs.length ? targetTouches : [{ identifier: 0 }, { identifier: 1 }];
	canvas.element.dispatchEvent(Object.assign(new Event(type), { targetTouches, changedTouches }));
}

// Deliver names over the actual catalog and profile track, including on a replacement player.
function profile({ publisher, track }: Awaited<ReturnType<typeof peer>>) {
	const user = publisher.createTrack(Metadata.TRACK.user, { timescale: Moq.Time.Timescale.MILLI });
	if (!user) throw new Error("the profile track was refused");
	const names = new Json.Snapshot.Producer({ track: user, deltas: false });
	new Json.Snapshot.Producer({ track, deltas: false }).update(
		{ hang: { user: { track: user.name } } },
		Moq.Time.Timestamp.fromMillis(0),
	);
	let next = 0;
	return (name?: string) => names.update({ name }, Moq.Time.Timestamp.fromMillis(next++));
}

test("adding a duplicate broadcast leaves the tiles and debug overlays unchanged", async () => {
	const { tile, source } = await peer();
	const { space } = room;
	const ordered = [...space.ordered.peek()];
	const debug = Settings.debug.tracks.peek();
	try {
		Settings.debug.tracks.set(true);
		await settle();
		const overlays = () => document.querySelectorAll('button[aria-controls^="health-evidence-"]').length;
		const before = overlays();
		expect(before).toBeGreaterThan(0);
		expect(() => space.add(tile.path, source)).toThrow(`broadcast already exists: ${tile.path}`);
		await settle();
		expect(space.lookup.get(tile.path)).toBe(tile);
		expect(space.lookup.size).toBe(ordered.length);
		expect(space.ordered.peek()).toEqual(ordered);
		expect(overlays()).toBe(before);
	} finally {
		Settings.debug.tracks.set(debug);
	}
});

test("a participant keeps one camera name across alias changes, screen shares and other arrivals", async () => {
	const identity = "guest/0123456789abcdef";
	const screen = await peer(`${identity}/screen`);
	profile(screen)("Ada's Screen (screen)");
	await settle();
	expect(Object.fromEntries(room.names.peek())).toEqual({ [identity]: "guest/01234567" });

	const camera = await peer(`${identity}/camera`);
	const name = profile(camera);
	name("Ada");
	const { publisher: alias } = announce(`${identity}/camera.hang`);
	const bob = await peer("bob/camera");
	expect(Object.fromEntries(room.names.peek())).toEqual({ [identity]: "Ada", bob: "bob" });
	expect(room.space.lookup.get(`${identity}/camera`)).toBe(camera.tile);
	expect(room.space.lookup.has(`${identity}/camera.hang`)).toBe(false);

	bob.publisher.close();
	name();
	await settle();
	expect(Object.fromEntries(room.names.peek())).toEqual({ [identity]: "Ada" });
	camera.source.retry();
	await settle();
	name("Grace");
	await settle();
	expect(Object.fromEntries(room.names.peek())).toEqual({ [identity]: "Grace" });
	camera.publisher.close();
	await settle();
	expect(room.space.lookup.has(`${identity}/camera.hang`)).toBe(true);
	expect(room.space.lookup.get(`${identity}/screen`)).toBe(screen.tile);
	expect(Object.fromEntries(room.names.peek())).toEqual({ [identity]: "Grace" });
	alias.close();
	screen.publisher.close();
	await settle();
	expect(room.names.peek().size).toBe(0);
	await peer(`${identity}/camera`);
	expect(Object.fromEntries(room.names.peek())).toEqual({ [identity]: "guest/01234567" });
});

test("the member's headless player follows the canvas, tile position and room speakers", async () => {
	const { enabled, volume } = Settings.audio;
	const initial = { enabled: enabled.peek(), volume: volume.peek() };
	try {
		enabled.set(false);
		canvas.visible.set(false);
		const { source, tile } = await peer();
		const { player } = source;
		expect(player.emitter.out.enabled.peek()).toBe(false);
		expect(player.in.video.visible.peek()).toBe("never");
		enabled.set(true);
		volume.set(1.5);
		canvas.visible.set(true);
		tile.step();
		await settle();
		expect(player.in.video.visible.peek()).toBe("always");
		expect(player.emitter.out.enabled.peek()).toBe(true);
		expect(player.emitter.in.volume.peek()).toBe(1.5);
		expect(source.audio.pan.peek()).toBeLessThan(0);
		source.retry();
		await settle();
		const replacement = source.player;
		expect(replacement).not.toBe(player);
		expect(replacement.in.video.visible.peek()).toBe("always");
		expect(source.audio.pan.peek()).toBeLessThan(0);
		expect(replacement.emitter.in.volume.peek()).toBe(1.5);
		tile.bounds.set(new Bounds(Vector.create(800, 0), Vector.create(200, 200)));
		tile.step();
		volume.set(0.25);
		await settle();
		expect(source.audio.pan.peek()).toBeGreaterThan(0);
		expect(replacement.emitter.in.volume.peek()).toBe(0.25);
		enabled.set(false);
		await settle();
		expect(replacement.emitter.out.enabled.peek()).toBe(false);
	} finally {
		enabled.set(initial.enabled);
		volume.set(initial.volume);
	}
});

test("camera mute and screen gain are restored independently on rejoin, including under an alias", async () => {
	const camera = await peer();
	const screen = await peer("alice/screen.hang");
	const bob = await peer("bob/camera");
	camera.source.muted.set(true);
	screen.source.volume.set(0.3);
	camera.publisher.close();
	screen.publisher.close();
	await settle();
	expect(room.space.lookup.has("alice/camera")).toBe(false);
	expect(room.space.lookup.has("alice/screen.hang")).toBe(false);
	const again = await peer("alice/camera.hang");
	expect(again.source.player.emitter.out.enabled.peek()).toBe(false);
	expect(again.source.muted.peek()).toBe(true);
	expect(bob.source.muted.peek()).toBe(false);
	const shared = await peer("alice/screen.hang");
	expect(shared.source.muted.peek()).toBe(false);
	expect(shared.source.member.volume.peek()).toBeCloseTo(0.3 * Settings.audio.volume.peek());
});

test("the volume button follows the mouse after a release and across the canvas edge", async () => {
	await peer();
	const control = document.querySelector('input[type="range"]')?.parentElement?.parentElement;
	if (!control) throw new Error("missing peer volume control");
	mouse("mousemove");
	mouse("mousedown");
	mouse("mouseup");
	await settle();
	expect(control.style.pointerEvents).toBe("auto");

	control.dispatchEvent(new PointerEvent("pointerenter", { pointerType: "mouse" }));
	mouse("mouseleave");
	await settle();
	expect(control.style.pointerEvents).toBe("auto");
	control.dispatchEvent(new PointerEvent("pointerleave", { pointerType: "mouse" }));
	await settle();
	expect(control.style.pointerEvents).toBe("none");

	mouse("mousemove");
	await settle();
	expect(control.style.pointerEvents).toBe("auto");
	mouse("mouseleave");
	await settle();
	expect(control.style.pointerEvents).toBe("none");
});

test("a local drag overrides a pending return and mid-drag updates, then follows the next peer drag", async () => {
	const { tile, source } = await peer();
	const live = source.location.live.window;
	live.set({ x: 0.2 });
	await settle();
	expect(tile.position.peek().x).toBe(0.2);
	live.set(undefined);
	await settle();

	mouse("mousedown");
	await settle();
	mouse("mousemove", 750);
	live.set({ x: -0.1 });
	await settle();
	expect(tile.position.peek().x).toBe(0.25);
	mouse("mouseup");
	live.set(undefined);
	await clock.advance(LIVE_EXPIRY);
	expect(tile.position.peek().x).toBe(0.25);

	live.set({ x: 0.3 });
	await settle();
	expect(tile.position.peek().x).toBe(0.3);
	live.set(undefined);
	await clock.advance(LIVE_EXPIRY);
	expect(tile.position.peek().x).toBe(0.25);
});

test("a wheel zooms a peer's tile only for us, without cancelling a pending return", async () => {
	const { tile, source } = await peer();
	const home = tile.position.peek().x;
	source.location.live.window.set({ x: 0.2, s: 2 });
	await settle();
	expect(tile.position.peek()).toMatchObject({ x: 0.2, s: 1 });
	source.location.live.window.set(undefined);
	await settle();
	wheel(-100);
	expect(tile.position.peek().s).toBeCloseTo(1.1);
	await clock.advance(LIVE_EXPIRY);
	expect(tile.position.peek().x).toBe(home);
	expect(tile.position.peek().s).toBeCloseTo(1.1);
});

test("a peer's snapshots move its tile but never resize it for us", async () => {
	const { tile, source } = await peer();
	wheel(-500);
	source.location.window.position.set({ x: 0.1, y: 0.2, s: 3 });
	await settle();
	expect(tile.position.peek()).toMatchObject({ x: 0.1, y: 0.2, s: 1.5 });

	// Nor does the snapshot a peer's drag returns to.
	source.location.live.window.set({ x: -0.3, s: 4 });
	await settle();
	expect(tile.position.peek()).toMatchObject({ x: -0.3, s: 1.5 });
	source.location.live.window.set(undefined);
	await settle();
	await clock.advance(LIVE_EXPIRY);
	expect(tile.position.peek()).toMatchObject({ x: 0.1, y: 0.2, s: 1.5 });
});

test("a wheel over a locked tile zooms it and shows the zoom cursor", async () => {
	const { tile, source } = await peer();
	source.location.window.handle.set(undefined);
	await settle();
	wheel(-100);
	expect(document.body.style.cursor).toBe("zoom-in");
	expect(tile.position.peek().s).toBeCloseTo(1.1);
	wheel(100);
	expect(document.body.style.cursor).toBe("zoom-out");
	mouse("mouseleave");
	expect(document.body.style.cursor).toBe("default");
	expect(tile.position.peek().s).toBeCloseTo(1);
});

test("dragging a peer's tile streams where it is but not our zoom, and pinching it streams nothing", async () => {
	const { tile, source } = await peer();
	const live = participant.camera.location.live.peer;
	const frame = () => canvas.scene.peek()?.(0);

	touch("touchstart", [50, 150]);
	touch("touchmove", [0, 200]);
	frame();
	expect(tile.position.peek().s).toBeCloseTo(2);
	expect(live.peek()).toBeUndefined();
	touch("touchend", []);

	mouse("mousedown");
	mouse("mousemove", 750);
	frame();
	expect(live.peek()).toEqual({ handle: "alice", position: { x: 0.25, y: -0.4 } });
	mouse("mouseup");
	frame();
	expect(live.peek()).toBeUndefined();
	const moves = participant.camera.location.peers.positions;
	const move = moves.peek()?.alice;
	if (!move) throw new Error("missing move for alice");
	expect(move).toEqual({ x: 0.25, y: -0.4, id: expect.any(String) });

	// The same position can predate the request. Only the echo confirms it.
	source.location.window.position.set({ x: move.x, y: move.y });
	await settle();
	expect(moves.peek()?.alice).toEqual(move);
	source.location.window.applied.set([move.id]);
	await settle();
	expect(moves.peek()).toBeUndefined();
});

test("the simulcast target follows the zoom a tile is headed for, not each step of the animation", async () => {
	const { tile, source, track } = await peer();
	const catalog = new Json.Snapshot.Producer<Catalog.Root>({ track, deltas: false });
	const display = (width: number) => ({
		video: { display: { width: Catalog.u53(width), height: Catalog.u53(100) }, renditions: {} },
	});
	catalog.update(display(100), Moq.Time.Timestamp.fromMillis(0));
	await settle();
	const targets: (number | undefined)[] = [];
	const dispose = source.video.target.subscribe((target) => targets.push(target?.pixels));
	const before = source.video.target.peek()?.pixels ?? 0;
	expect(before).toBeGreaterThan(0);

	wheel(-1000);
	await settle();
	expect(targets).toHaveLength(1);
	expect(targets[0]).toBeCloseTo(before * 4);

	for (let i = 0; i < 100; i++) {
		tile.step();
		await settle();
	}
	expect(tile.zoom.peek()).toBeCloseTo(2, 1);
	mouse("mousedown");
	mouse("mousemove", 750);
	mouse("mouseup");
	await settle();
	expect(targets).toHaveLength(1);
	dispose();

	// The replacement player follows the same zoom and supplies the HUD's catalog.
	source.retry();
	await settle();
	catalog.update(display(200), Moq.Time.Timestamp.fromMillis(1));
	await settle();
	expect(source.video.catalog.peek()?.display?.width).toBe(Catalog.u53(200));
	expect(source.video.target.peek()?.pixels).toBeCloseTo(before * 8);
	expect(source.player.in.video.target.peek()?.pixels).toBeCloseTo(before * 8);
	catalog.finish();
});

test("moving or zooming a tile never re-sorts the room, but raising one does", async () => {
	const { tile: a, source } = await peer("alice/camera");
	const { tile: b } = await peer("bob/camera");
	// Side by side, with bob, the newest, on top.
	b.bounds.set(new Bounds(Vector.create(400, 0), Vector.create(200, 200)));
	await settle();
	expect(room.space.ordered.peek().slice(-2)).toEqual([a, b]);

	const sorted = mock();
	const dispose = room.space.ordered.subscribe(sorted);
	const wheel = (x: number) =>
		canvas.element.dispatchEvent(
			Object.assign(new WheelEvent("wheel", { deltaY: -100 }), { clientX: x, clientY: 100 }),
		);

	// Bob is already on top, so a drag, a zoom, and another peer's drag of alice all leave the order alone.
	mouse("mousedown", 500);
	await settle();
	for (const x of [600, 700, 750]) {
		mouse("mousemove", x);
		await settle();
	}
	expect(b.position.peek().x).toBe(0.25);
	mouse("mouseup", 750);
	wheel(500);
	await settle();
	expect(b.position.peek().s).toBeCloseTo(1.1);
	source.location.live.window.set({ x: -0.1 });
	await settle();
	expect(a.position.peek().x).toBe(-0.1);
	expect(sorted).not.toHaveBeenCalled();

	// Grabbing alice raises it above bob, once, however far the drag goes.
	mouse("mousedown", 100);
	await settle();
	expect(sorted).toHaveBeenCalledTimes(1);
	expect(room.space.ordered.peek().slice(-2)).toEqual([b, a]);
	mouse("mousemove", 300);
	await settle();
	expect(sorted).toHaveBeenCalledTimes(1);
	mouse("mouseup", 300);
	dispose();
});

test("retry preserves pending moves and never reapplies a move the owner overrode", async () => {
	const { source, publisher, track } = await peer();
	const target = participant.camera.location.window;
	target.handle.set("camera");
	target.movable.set(true);
	const location = publisher.createTrack("hang/location.json", { timescale: Moq.Time.Timescale.MILLI });
	if (!location) throw new Error("the location track was refused");
	const positions = new Json.Snapshot.Producer({ track: location, deltas: false });
	const catalog = new Json.Snapshot.Producer({ track, deltas: false });
	const start = Moq.Time.Timestamp.fromMillis(0);
	positions.update(
		{ window: { handle: "alice", applied: [] }, peers: { positions: { camera: { x: 0.25, id: "first" } } } },
		start,
	);
	catalog.update({ hang: { location: { track: location.name } } }, start);
	await settle();
	expect(target.applied.peek()).toEqual(["first"]);
	expect(target.position.peek()?.x).toBe(0.25);

	target.position.set({ x: 0.1 });
	const pending = participant.camera.location.peers.positions;
	pending.set({ alice: { x: 0.4, id: "second" } });
	source.retry();
	await settle();
	expect(target.position.peek()?.x).toBe(0.1);
	expect(target.applied.peek()).toEqual(["first"]);
	expect(pending.peek()?.alice?.id).toBe("second");

	// A real withdrawal still clears both.
	positions.update({}, Moq.Time.Timestamp.fromMillis(1));
	await settle();
	expect(target.applied.peek()).toEqual([]);
	expect(pending.peek()).toBeUndefined();
	positions.finish();
	catalog.finish();
});

test("a departing tile ignores both a pending return and new peer positions", async () => {
	const { source, publisher, tile } = await peer();
	source.location.live.window.set({ x: 0.25, y: 0 });
	await settle();
	source.location.live.window.set(undefined);
	await clock.advance(LIVE_EXPIRY.div(2));
	publisher.close();
	await settle();
	expect(tile.position.peek()).toMatchObject({ x: 2, y: 0 });
	await clock.advance(LIVE_EXPIRY.div(2));
	expect(tile.position.peek()).toMatchObject({ x: 2, y: 0 });
	source.location.live.window.set({ x: 0.1 });
	await settle();
	expect(tile.position.peek()).toMatchObject({ x: 2, y: 0 });
	for (let i = 0; i < 60; i++) tile.step();
	expect(tile.bounds.peek().position.x).toBeGreaterThan(canvas.viewport.peek().x);
});

test("an alias change detaches the old inbox and volume meter immediately and keeps the watch open until the fade ends", async () => {
	const { tile, source, publisher } = await peer();
	const close = spyOn(source, "close");
	const meter = spyOn(tile.audio, "close");
	const target = participant.camera.location.window;
	target.handle.set("camera");
	target.movable.set(true);
	source.location.peers.positions.set({ camera: { x: 0.25, id: "first" } });
	await settle();
	expect(target.applied.peek()).toEqual(["first"]);
	expect(target.position.peek()?.x).toBe(0.25);

	announce("alice/camera.hang");
	await settle();
	publisher.close();
	await settle();
	expect(tile.visible.peek()).toBe(false);
	expect(meter).toHaveBeenCalled();
	expect(room.space.lookup.has("alice/camera.hang")).toBe(true);
	expect(target.applied.peek()).toEqual([]);
	source.location.peers.positions.set({ camera: { x: -0.25, id: "late" } });
	await clock.advance(fade.div(2));
	expect(target.position.peek()?.x).toBe(0.25);
	expect(target.applied.peek()).toEqual([]);
	expect(close).not.toHaveBeenCalled();
	await clock.advance(fade.div(2));
	expect(close).toHaveBeenCalledTimes(1);
});

test("a visible peer keeps the room awake until it hides, goes idle or closes", async () => {
	const release = mock(async () => {});
	const request = mock(async () => ({ release }));
	Object.defineProperty(navigator, "wakeLock", { configurable: true, value: { request } });
	try {
		canvas.visible.set(true);
		await settle();
		expect(request).not.toHaveBeenCalled();
		const { publisher } = await peer();
		expect(request).toHaveBeenCalledWith("screen");
		expect(request).toHaveBeenCalledTimes(1);
		expect(release).not.toHaveBeenCalled();

		canvas.visible.set(false);
		await settle();
		expect(release).toHaveBeenCalledTimes(1);
		canvas.visible.set(true);
		await settle();
		expect(request).toHaveBeenCalledTimes(2);
		publisher.close();
		await settle();
		expect(release).toHaveBeenCalledTimes(2);

		await peer("bob/camera");
		expect(request).toHaveBeenCalledTimes(3);
		room.close();
		expect(release).toHaveBeenCalledTimes(3);
	} finally {
		Reflect.deleteProperty(navigator, "wakeLock");
	}
});

test("removing a held tile drops its hover, freeing the next tile before mouseup", async () => {
	const { tile, publisher } = await peer();
	const { tile: next } = await peer("bob/camera");
	next.bounds.set(new Bounds(Vector.create(500, 0), Vector.create(200, 200)));
	const hover = spyOn(tile.name, "setHovering");
	mouse("mousemove");
	mouse("mousedown");
	expect(document.body.style.cursor).toBe("grabbing");
	expect(hover).toHaveBeenCalledWith(true);
	publisher.close();
	await settle();
	expect(document.body.style.cursor).toBe("default");
	expect(hover).toHaveBeenLastCalledWith(false);
	const over = spyOn(next.name, "setHovering");
	mouse("mousemove", 600);
	expect(over).toHaveBeenCalledWith(true);
});

test("closing the room ends both pending and newly started fades without advancing time", async () => {
	const alice = await peer();
	const bob = await peer("bob/camera");
	const closes = [alice, bob].map(({ source }) => spyOn(source, "close"));
	alice.publisher.close();
	await settle();
	for (const close of closes) expect(close).not.toHaveBeenCalled();
	room.close();
	await settle();
	for (const close of closes) expect(close).toHaveBeenCalledTimes(1);
});

test("closing a space resolves a removal even when the fade clock never advances", async () => {
	const { source } = await peer();
	const leaving = room.space.remove("alice/camera");
	room.space.close();
	const before = clock.now();
	expect(await clock.drive(leaving)).toBe(source);
	expect(clock.now()).toEqual(before);
});

test("speaker follows sustained audio, prioritizes a share, then restores the speaker and spatial zoom", async () => {
	const alice = await peer();
	const bob = await peer("bob/camera");
	const { player } = bob.source;
	bob.tile.position.set({ x: -0.3, y: 0.25, s: 2 });
	const frame = () => canvas.scene.peek()?.(0);
	const focus = () => room.space.ordered.peek().find((tile) => tile.slot.peek()?.strip === false);
	try {
		Settings.layout.set("speaker");
		await settle();
		expect(focus()).toBe(alice.tile);
		expect(bob.source.video.target.peek()?.pixels).toBeLessThanOrEqual(640 * 360);
		// Speaking locally must not demote the person we're watching.
		const self = room.space.lookup.get(participant.camera.name.peek());
		if (!self) throw new Error("missing local camera");
		self.audio.volume = 1;
		bob.tile.audio.volume = 0.03;
		frame();
		await settle();
		expect(focus()).toBe(alice.tile);
		await clock.advance(Clock.Duration.millis(400));
		frame();
		await settle();
		expect(focus()).toBe(bob.tile);
		const large = bob.source.video.target.peek()?.pixels ?? 0;
		expect(large).toBeGreaterThan(640 * 360);

		const screen = announce("alice/screen.hang");
		await settle();
		expect(focus()?.path).toBe("alice/screen.hang");
		expect(bob.source.video.target.peek()?.pixels).toBeLessThan(large);
		screen.publisher.close();
		await settle();
		expect(focus()).toBe(bob.tile);
		expect(bob.source.video.target.peek()?.pixels).toBe(large);

		Settings.layout.set("grid");
		await settle();
		const before = bob.tile.bounds.peek();
		const beforeSlot = bob.tile.slot.peek();
		const boundsChanged = mock();
		const slotChanged = mock();
		const stopBounds = bob.tile.bounds.subscribe(boundsChanged);
		const stopSlot = bob.tile.slot.subscribe(slotChanged);
		bob.tile.z.set(100);
		await settle();
		stopBounds();
		stopSlot();
		expect(boundsChanged).not.toHaveBeenCalled();
		expect(slotChanged).not.toHaveBeenCalled();
		expect(bob.tile.bounds.peek()).toBe(before);
		expect(bob.tile.slot.peek()).toBe(beforeSlot);
		expect(bob.tile.bounds.peek().intersects(alice.tile.bounds.peek())).toBeUndefined();
		expect(bob.source.player).toBe(player);
		expect(bob.source.audio.pan.peek()).toBe(0);
		expect(sessionStorage.getItem("settings.layout")).toBe("grid");
		expect(localStorage.getItem("settings.layout")).toBeNull();
	} finally {
		Settings.layout.set("spatial");
		await settle();
	}
	expect(bob.tile.slot.peek()).toBeUndefined();
	expect(bob.tile.position.peek()).toEqual({ x: -0.3, y: 0.25, s: 2 });
});

test("only a local zoom survives both live and durable peer drags", async () => {
	const { source } = await peer();
	const camera = participant.camera;
	const target = camera.location.window;
	target.movable.set(true);
	target.handle.set("me");
	target.position.set({ x: 0.1, y: 0.2, s: 1.5 });
	await settle();
	const self = room.space.lookup.get(camera.name.peek());
	source.location.live.peer.set({ handle: "me", position: { x: 0.3, s: 4 } });
	await settle();
	expect(self?.position.peek()).toEqual({ x: 0.3, y: 0.2, s: 1.5 });
	source.location.live.peer.set(undefined);
	source.location.peers.positions.set({ me: { id: "move", y: 0.4, s: 0.25 } });
	await clock.advance(LIVE_EXPIRY);
	expect(target.position.peek()).toEqual({ x: 0.1, y: 0.4, s: 1.5 });
	expect(self?.position.peek()).toEqual({ x: 0.1, y: 0.4, s: 1.5 });
});

test("a huge display cannot collapse neighboring tiles before or after the first resize", async () => {
	const { tile, track } = await peer();
	canvas.viewport.set(new Vector(0, 0));
	const catalog = new Json.Snapshot.Producer<Catalog.Root>({ track, deltas: false });
	catalog.update(
		{ video: { display: { width: Catalog.u53(1e6), height: Catalog.u53(1e6) }, renditions: {} } },
		Moq.Time.Timestamp.fromMillis(0),
	);
	await settle();
	expect(tile.scale.peek()).toBeGreaterThan(0);
	canvas.viewport.set(new Vector(1000, 1000));
	await settle();
	expect(tile.video.targetSize.peek()).toEqual(new Vector(1920, 1920));
	expect(tile.scale.peek() * 128).toBeGreaterThan(30);
	catalog.finish();
});

test("all live layers write depth before departures blend, and even a failed draw restores writes", async () => {
	const { publisher, tile } = await peer();
	const calls: (number | boolean)[] = [];
	let depth = 0;
	let writing = true;
	let fail = false;
	const colors: number[][] = [];
	const alpha: number[] = [];
	const gl = new Proxy(
		{
			getUniformLocation: (_: unknown, name: string) => name,
			getAttribLocation: () => 0,
			uniform1f: (name: string, value: number) => {
				if (name === "u_depth") depth = value;
				if (name === "u_finalAlpha") alpha.push(value);
			},
			uniform3f: (name: string, ...values: number[]) => {
				if (name === "u_color") colors.push(values);
			},
			depthMask: (value: boolean) => {
				writing = value;
				calls.push(value);
			},
			drawElements: () => {
				if (!writing && fail) throw new Error("draw failed");
				calls.push(depth);
			},
		},
		{ get: (target, key) => Reflect.get(target, key) ?? (() => ({})) },
	) as unknown as WebGL2RenderingContext;
	canvas.element.getContext = (() => gl) as unknown as typeof canvas.element.getContext;
	const context = GLContext.create(canvas.element, canvas.viewport);
	canvas.context.set(context);
	await settle();
	try {
		publisher.close();
		await settle();
		const live = room.space.ordered.peek()[0];
		live.audio.volume = 1;
		tile.audio.volume = 0.125;
		const frame = () => canvas.scene.peek()?.(150);
		frame();
		const layers = (z: number) => [-0.04, -0.02, 0].map((offset) => canvas.camera.zToDepth(z, tile.z.peek()) + offset);
		expect(calls).toEqual([...layers(live.z.peek()), false, ...layers(tile.z.peek()), true]);
		expect(alpha).toEqual([0.7, 0.5]);
		expect(colors).toHaveLength(2);
		for (const channel of colors.flat()) {
			expect(channel).toBeGreaterThanOrEqual(0);
			expect(channel).toBeLessThanOrEqual(1);
		}
		fail = true;
		expect(frame).toThrow("draw failed");
		expect(writing).toBe(true);
	} finally {
		canvas.context.set(undefined);
		context?.close();
	}
});

test("post-step overlay batching flushes dirty tiles once per frame with zero getBoundingClientRect calls", async () => {
	const { tile: a, source: aSource } = await peer("alice/camera");
	const { tile: b } = await peer("bob/camera");
	// Settle both tiles completely before starting the frame check.
	a.position.set({ x: -0.25, y: 0, s: 1 });
	b.position.set({ x: 0.25, y: 0, s: 1 });
	for (let i = 0; i < 400; i++) {
		a.step();
		b.step();
	}
	await settle();

	const placedA = mock();
	const placedB = mock();
	a.overlay(a.signals, document.createElement("div"), placedA);
	b.overlay(b.signals, document.createElement("div"), placedB);
	placedA.mockClear();
	placedB.mockClear();

	let gbcrCalls = 0;
	const origGBCR = canvas.element.getBoundingClientRect;
	canvas.element.getBoundingClientRect = () => {
		gbcrCalls++;
		return origGBCR.call(canvas.element);
	};

	const frame = canvas.scene.peek();
	if (!frame) throw new Error("missing frame loop");
	// Initialize stepper baseline.
	frame(0);
	// Move only Alice and advance enough time for 3 physics sub-steps in a single frame.
	a.position.set({ x: -0.1, y: 0.1, s: 1 });
	aSource.location.live.cursor.set({ x: 0.1, y: -0.2 });
	clock.jump(Clock.Duration.millis(50));
	frame(50);
	await settle();

	expect(gbcrCalls).toBe(0);
	// Alice moved across 3 sub-steps, but its overlay was flushed only once post-step.
	expect(placedA).toHaveBeenCalledTimes(1);
	// Bob stayed stationary and did not flush.
	expect(placedB).not.toHaveBeenCalled();

	// Remote cursor positioned via translate3d without reading getBoundingClientRect.
	const cursorEl = [...document.body.children].find((el) => el.className.includes("z-[1000]")) as
		| HTMLElement
		| undefined;
	expect(cursorEl?.style.transform).toMatch(/^translate3d\(\d+px, \d+px, 0\)$/);
});

test("overlays keep updating while rAF is parked in static grid and speaker layouts", async () => {
	const { tile: alice } = await peer("alice/camera");
	const { tile: bob } = await peer("bob/camera");
	const initialLayout = Settings.layout.peek();
	const initialDebug = Settings.debug.tracks.peek();
	const realRaf = globalThis.requestAnimationFrame;
	let rafCalls = 0;
	// Never fire rAF callbacks: every overlay update below must succeed while rAF is parked.
	globalThis.requestAnimationFrame = () => ++rafCalls;
	try {
		const placed: DOMRect[] = [];
		alice.overlay(alice.signals, document.createElement("div"), (tile) => placed.push(tile));
		placed.length = 0;

		// 1. Switching to grid lays out tiles and flushes overlays via microtask with 0 rAF ticks.
		Settings.layout.set("grid");
		await settle();
		expect(placed.length).toBeGreaterThanOrEqual(1);
		const gridRect = placed.at(-1);
		expect(gridRect?.width).toBeGreaterThan(0);

		// 2. Switching to speaker repositions tiles and flushes overlays without rAF.
		placed.length = 0;
		Settings.layout.set("speaker");
		await settle();
		expect(placed.length).toBeGreaterThanOrEqual(1);
		expect(placed.at(-1)).not.toEqual(gridRect);

		// 3. Updating cached canvas rect (scroll/resize) flushes overlays without rAF.
		placed.length = 0;
		canvas.element.getBoundingClientRect = () => new DOMRect(40, 25, 1000, 1000);
		window.dispatchEvent(new Event("scroll"));
		await settle();
		expect(placed.length).toBeGreaterThanOrEqual(1);
		expect(placed.at(-1)?.left).toBeCloseTo(alice.bounds.peek().position.x + 40);

		// 4. Updating usable room area flushes overlays without rAF.
		placed.length = 0;
		room.space.area.set(new Bounds(Vector.create(0, 60), Vector.create(1000, 880)));
		await settle();
		expect(placed.length).toBeGreaterThanOrEqual(1);

		// 5. External bounds change flushes already-mounted overlays without rAF.
		const bobPlaced: DOMRect[] = [];
		bob.overlay(bob.signals, document.createElement("div"), (tile) => bobPlaced.push(tile));
		bobPlaced.length = 0;
		bob.bounds.set(new Bounds(Vector.create(100, 120), Vector.create(300, 200)));
		await settle();
		expect(bobPlaced).toHaveLength(1);
		expect(bobPlaced[0].left).toBeCloseTo(140);
		expect(bobPlaced[0].top).toBeCloseTo(145);

		// 6. Toggling Inspect MoQ ON while parked places the debug overlay immediately without rAF.
		Settings.debug.tracks.set(true);
		await settle();
		const debugRoot = document.querySelector(".\\@container") as HTMLElement | null;
		expect(debugRoot?.style.transform).toMatch(/^translate3d\(-?\d+px, -?\d+px, 0\)$/);
	} finally {
		Settings.debug.tracks.set(initialDebug);
		Settings.layout.set(initialLayout);
		globalThis.requestAnimationFrame = realRaf;
		await settle();
	}
});

test("the locator fades at 7 seconds and closes itself at 8 seconds", async () => {
	const locator = () =>
		Array.from(document.body.children).find((el) => el.textContent === "YOU") as HTMLElement | undefined;
	expect(locator()).toBeDefined();
	expect(locator()?.style.opacity).toBe("1");

	await clock.advance(Clock.Duration.secs(7));
	expect(locator()?.style.opacity).toBe("0");

	await clock.advance(Clock.Duration.secs(1));
	expect(locator()).toBeUndefined();
});

test("silent tiles skip AudioRenderer draws, programs bind once per layer, and u_projection uploads only on resize", async () => {
	await peer("alice/camera");
	await peer("bob/camera");
	let draws = 0;
	let programBinds = 0;
	let projectionUploads = 0;
	const gl = new Proxy(
		{
			getUniformLocation: (_: unknown, name: string) => name,
			getAttribLocation: () => 0,
			useProgram: () => {
				programBinds++;
			},
			uniformMatrix4fv: (loc: unknown) => {
				if (loc === "u_projection") projectionUploads++;
			},
			drawElements: () => {
				draws++;
			},
		},
		{ get: (target, key) => Reflect.get(target, key) ?? (() => ({})) },
	) as unknown as WebGL2RenderingContext;
	canvas.element.getContext = (() => gl) as unknown as typeof canvas.element.getContext;
	const context = GLContext.create(canvas.element, canvas.viewport);
	canvas.context.set(context);
	await settle();
	try {
		const frame = () => canvas.scene.peek()?.(1000);
		// 3 tiles (self + alice + bob), all silent: only border + broadcast layers (2 * 3 = 6 draws, 2 useProgram).
		programBinds = draws = projectionUploads = 0;
		frame();
		expect(draws).toBe(6);
		expect(programBinds).toBe(2);
		expect(projectionUploads).toBe(2);

		// Steady-state frame: 0 u_projection uploads; still 2 useProgram across 3 tiles.
		programBinds = draws = projectionUploads = 0;
		frame();
		expect(draws).toBe(6);
		expect(programBinds).toBe(2);
		expect(projectionUploads).toBe(0);

		// Resize increments camera version, re-uploading u_projection once per active shader.
		canvas.camera.updateOrtho(Vector.create(800, 600));
		programBinds = draws = projectionUploads = 0;
		frame();
		expect(projectionUploads).toBe(2);
	} finally {
		canvas.context.set(undefined);
		context?.close();
	}
});

test("decoupled audio polling updates active speaker and mic meter while rAF is parked and stays idle on silence", async () => {
	class FakeContext {
		sample = 128;
	}
	class FakeNode {
		readonly context: FakeContext;
		constructor(context: FakeContext) {
			this.context = context;
		}
		connect() {}
		disconnect() {}
		getByteTimeDomainData(data: Uint8Array) {
			data.fill(this.context.sample);
		}
	}
	const prevAnalyser = globalThis.AnalyserNode;
	Object.assign(globalThis, { AnalyserNode: FakeNode });

	const alice = await peer("alice/camera");
	const bob = await peer("bob/camera");
	const initialLayout = Settings.layout.peek();
	try {
		Settings.layout.set("speaker");
		canvas.visible.set(true);
		await settle();

		const focus = () => room.space.ordered.peek().find((tile) => tile.slot.peek()?.strip === false);
		expect(focus()).toBe(alice.tile);

		// Attach a silent AnalyserNode to bob: polling runs without waking the canvas.
		const bobCtx = new FakeContext();
		const bobRoot = bob.source.player.audio.out.root as Signal<AudioNode | undefined>;
		bobRoot.set(new FakeNode(bobCtx) as unknown as AudioNode);
		await settle();
		using invalidate = spyOn(canvas, "invalidate");
		await clock.advance(Clock.Duration.millis(200));
		expect(invalidate).not.toHaveBeenCalled();
		expect(focus()).toBe(alice.tile);

		// Sustained speech from bob wakes the canvas and promotes bob to stage focus without any rAF tick.
		bobCtx.sample = 255;
		await clock.advance(Clock.Duration.millis(450));
		expect(invalidate).toHaveBeenCalled();
		expect(focus()).toBe(bob.tile);

		// Silence snaps volume to exact 0 and stops waking the canvas.
		bobCtx.sample = 128;
		await clock.advance(Clock.Duration.secs(1));
		expect(bob.tile.audio.volume).toBe(0);
		invalidate.mockClear();
		await clock.advance(Clock.Duration.millis(300));
		expect(invalidate).not.toHaveBeenCalled();

		// Detaching mid-speech lets #runAudio's hasDecaying() snap volume to exact 0, clear the ring, and stop polling.
		bobCtx.sample = 255;
		await clock.advance(Clock.Duration.millis(50));
		expect(bob.tile.audio.volume).toBeGreaterThan(0.1);
		bobRoot.set(undefined);
		await settle();
		expect(bob.tile.audio.active.peek()).toBe(false);
		const tick = spyOn(bob.tile.audio, "tick");
		invalidate.mockClear();
		await clock.advance(Clock.Duration.millis(500));
		expect(bob.tile.audio.volume).toBe(0);
		expect(invalidate).toHaveBeenCalled();
		tick.mockClear();
		invalidate.mockClear();
		await clock.advance(Clock.Duration.millis(200));
		expect(tick).not.toHaveBeenCalled();
		expect(invalidate).not.toHaveBeenCalled();
	} finally {
		Settings.layout.set(initialLayout);
		globalThis.AnalyserNode = prevAnalyser;
	}
});

test("spatial stalled catch-up frames never double-sample analysers driven by the 60 Hz audio timer", async () => {
	class FakeContext {
		sample = 140;
	}
	class FakeNode {
		readonly context: FakeContext;
		constructor(context: FakeContext) {
			this.context = context;
		}
		connect() {}
		disconnect() {}
		getByteTimeDomainData(data: Uint8Array) {
			data.fill(this.context.sample);
		}
	}
	const prevAnalyser = globalThis.AnalyserNode;
	Object.assign(globalThis, { AnalyserNode: FakeNode });
	try {
		const alice = await peer("alice/camera");
		canvas.visible.set(true);
		const aliceRoot = alice.source.player.audio.out.root as Signal<AudioNode | undefined>;
		aliceRoot.set(new FakeNode(new FakeContext()) as unknown as AudioNode);
		await settle();

		const frame = () => canvas.scene.peek()?.(0);
		frame();
		const tick = spyOn(alice.tile.audio, "tick");

		// Calling #frame() directly while #runAudio is active adds 0 ticks even on a 4-step stalled catch-up.
		await clock.advance(Clock.Duration.millis(101));
		const timerTicks = tick.mock.calls.length;
		expect(timerTicks).toBe(6);
		frame();
		expect(tick).toHaveBeenCalledTimes(timerTicks);
	} finally {
		globalThis.AnalyserNode = prevAnalyser;
	}
});

test("border stays filled while dragging or wobbling and hollow when settled, and clipped rings never sustain rAF", async () => {
	const { tile } = await peer("alice/camera");
	const filled: number[] = [];
	const gl = new Proxy(
		{
			getUniformLocation: (_: unknown, name: string) => name,
			getAttribLocation: () => 0,
			uniform1i: (loc: unknown, value: number) => {
				if (loc === "u_filled") filled.push(value);
			},
		},
		{ get: (target, key) => Reflect.get(target, key) ?? (() => ({})) },
	) as unknown as WebGL2RenderingContext;
	canvas.element.getContext = (() => gl) as unknown as typeof canvas.element.getContext;
	const context = GLContext.create(canvas.element, canvas.viewport);
	canvas.context.set(context);
	await settle();
	const initialLayout = Settings.layout.peek();
	try {
		const frame = () => canvas.scene.peek()?.(1000);
		// Settled tiles use the hollow border.
		filled.length = 0;
		frame();
		expect(filled).toEqual([0, 0]);

		// Dragged tile keeps the filled black interior so 0.7 video opacity dims evenly toward black.
		mouse("mousedown");
		filled.length = 0;
		frame();
		expect(filled).toEqual([0, 1]);
		mouse("mouseup");

		// Wobbling tile (deform.active) keeps the filled interior so border/video edges cannot split.
		tile.deform.zoom = 1;
		filled.length = 0;
		frame();
		expect(filled).toEqual([0, 1]);
		tile.deform.zoom = 0;

		// A tiny speaker thumbnail (border <= 3px) with quiet noise is clipped by audio.frag and must not sustain rAF.
		Settings.layout.set("grid");
		await settle();
		tile.slot.set({ bounds: new Bounds(Vector.create(0, 0), Vector.create(36, 36)), strip: true });
		tile.audio.volume = 0.01;
		expect(frame()).toBe(false);
	} finally {
		Settings.layout.set(initialLayout);
		canvas.context.set(undefined);
		context?.close();
	}
});

test("switching through grid clears an unfinished speaker candidate", async () => {
	const alice = await peer("alice/camera");
	const bob = await peer("bob/camera");
	const frame = () => canvas.scene.peek()?.(1000);
	const focus = () => room.space.ordered.peek().find((tile) => tile.slot.peek()?.strip === false);
	const initialLayout = Settings.layout.peek();
	try {
		Settings.layout.set("speaker");
		await settle();
		expect(focus()).toBe(alice.tile);

		// Bob starts speaking, but we switch to grid before 350 ms elapse.
		bob.tile.audio.volume = 0.5;
		frame();
		await clock.advance(Clock.Duration.millis(200));
		Settings.layout.set("grid");
		await settle();
		await clock.advance(Clock.Duration.secs(5));

		// Returning to speaker with a brief sound from Bob must start a fresh 350 ms window.
		Settings.layout.set("speaker");
		await settle();
		bob.tile.audio.volume = 0.5;
		frame();
		await settle();
		expect(focus()).toBe(alice.tile);
	} finally {
		Settings.layout.set(initialLayout);
		await settle();
	}
});

test("spectator mode disables drag cursors and tile dragging while keeping hover and wheel zoom", async () => {
	const watchOrigin = new Moq.Origin.Producer();
	const watchConnection = Object.assign(new Moq.Connection(), { origin: new Signal(watchOrigin) });
	const element = document.createElement("canvas");
	element.getBoundingClientRect = () => new DOMRect(0, 0, 1000, 1000);
	const watchCanvas = new Canvas(element);
	watchCanvas.viewport.set(Vector.create(1000, 1000));
	const watchRoom = new Room({ connection: watchConnection, canvas: watchCanvas });
	try {
		const publisher = watchOrigin.route(Moq.Path.from("alice/camera")).broadcast;
		publisher.createTrack(Catalog.TRACK, { timescale: Moq.Time.Timescale.MILLI });
		await settle();
		const tile = watchRoom.space.lookup.get("alice/camera");
		if (tile?.source.role !== "watch") throw new Error("missing remote tile");
		tile.bounds.set(new Bounds(Vector.create(0, 0), Vector.create(200, 200)));
		tile.source.location.window.handle.set("alice");
		await settle();

		const hover = spyOn(tile.name, "setHovering");
		const dispatch = (type: string, x = 100) =>
			element.dispatchEvent(new MouseEvent(type, { clientX: x, clientY: 100 }));
		const start = { ...tile.position.peek() };

		// Unlocked remote tile: hover works, cursor stays default, drag does nothing.
		dispatch("mousemove");
		expect(hover).toHaveBeenCalledWith(true);
		expect(document.body.style.cursor).toBe("default");
		dispatch("mousedown");
		expect(document.body.style.cursor).toBe("default");
		dispatch("mousemove", 600);
		dispatch("mouseup", 600);
		expect(tile.position.peek()).toEqual(start);

		// Locked remote tile: never shows not-allowed.
		tile.source.location.window.handle.set(undefined);
		await settle();
		dispatch("mousemove");
		expect(document.body.style.cursor).toBe("default");
		dispatch("mousedown");
		expect(document.body.style.cursor).toBe("default");

		// Wheel zoom still works for spectators.
		element.dispatchEvent(Object.assign(new WheelEvent("wheel", { deltaY: -100 }), { clientX: 100, clientY: 100 }));
		expect(document.body.style.cursor).toBe("zoom-in");
		expect(tile.position.peek().s).toBeCloseTo(1.1);
	} finally {
		watchRoom.close();
		watchConnection.close();
		watchCanvas.close();
		watchOrigin.close();
	}
});

test("Room.resumeAudio resumes suspended remote AudioContexts even while muted", async () => {
	class FakeAudioContext extends EventTarget {
		state: AudioContextState = "suspended";
		resumes = 0;
		resume() {
			this.resumes++;
			this.state = "running";
			this.dispatchEvent(new Event("statechange"));
			return Promise.resolve();
		}
	}
	const prev = globalThis.AudioContext;
	const prevEnabled = Settings.audio.enabled.peek();
	Object.assign(globalThis, { AudioContext: FakeAudioContext });
	try {
		Settings.audio.enabled.set(false);
		const { source } = await peer();
		const context = new FakeAudioContext();
		// Expose the suspended context through the watched tile while muted so room.suspended is still empty.
		Object.assign(source.audio, { root: new Signal({ context }) });
		expect(room.suspended.peek().size).toBe(0);

		room.resumeAudio();
		expect(context.resumes).toBe(1);
		expect(context.state).toBe("running");
	} finally {
		Settings.audio.enabled.set(prevEnabled);
		Object.assign(globalThis, { AudioContext: prev });
	}
});
