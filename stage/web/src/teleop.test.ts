import { afterEach, beforeEach, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { Duration, type Installed, yieldNow } from "@moq/clock";
import { Manual } from "@moq/clock/test";
import * as Json from "@moq/json";
import * as Moq from "@moq/net";
import controls from "../../fixtures/control.json" with { type: "json" };
import manifest from "../../fixtures/manifest.json" with { type: "json" };
import statusFixture from "../../fixtures/status.json" with { type: "json" };
import { CameraController } from "./camera.ts";
import { clampTarget, type Pad, Teleop, viewerPrefix } from "./teleop.ts";
import { type Control, controlSchema, decodeState, manifestSchema, type Status, statusSchema } from "./wire.ts";

const BAY = Moq.Path.from("stage/bay");
let clock: Manual;
let installed: Installed;
let origin: Moq.Origin.Producer;
let broadcast: Moq.Signals.Signal<Moq.Path.Valid>;
let connected: Moq.Signals.Signal<Pick<Moq.Origin.Table, "route"> | undefined>;
let camera: CameraController;
let teleop: Teleop;
let route: Moq.Origin.Route | undefined;
let path: string;

function scene(change: (value: ReturnType<typeof manifestSchema.parse>) => void = () => {}) {
	const parsed = manifestSchema.parse(structuredClone(manifest));
	change(parsed);
	const controller = new CameraController(parsed);
	const keyframe = readFileSync(new URL("../../fixtures/state-keyframe.bin", import.meta.url));
	controller.apply({ ...decodeState(keyframe), manifestRevision: parsed.revision }, 0);
	return controller;
}

/** A status naming `pilotId` on one agent, echoing one of its commands. */
function piloted(agentId: string, pilotId: string, command?: Control, flags: Partial<Status["agents"][string]> = {}) {
	const { sequence, timestamps } = command ?? { sequence: 1, timestamps: [{ label: "sent", ts: 0 }] };
	return status({ [agentId]: { mode: "piloted", pilotId, sequence, timestamps, ...flags } });
}
function status(agents: Record<string, unknown> = {}): Status {
	const free = { arm: { mode: "autonomous" }, rover: { mode: "autonomous" }, spare: { mode: "autonomous" } };
	return statusSchema.parse({ ...statusFixture, agents: { ...free, ...agents } });
}

/** Read commands off the wire, one per finished group, as a producer does. */
async function reader() {
	const track = (await origin.request(Moq.Path.from(path)).broadcast()).track("control");
	const consumer = new Json.Snapshot.Consumer({ track, schema: controlSchema, delay: Duration.millis(250) });
	return {
		track,
		close: () => consumer.close(),
		async next(): Promise<Control> {
			const next = await consumer.next();
			if (!next) throw new Error("control ended");
			return next.value;
		},
	};
}
const pilot = () => {
	if (!teleop.pilotId) throw new Error("not holding a lease");
	return teleop.pilotId;
};
const pad = (...axes: number[]): Pad => ({ connected: true, axes });

beforeEach(() => {
	clock = new Manual();
	installed = clock.install();
	origin = new Moq.Origin.Producer();
	route = undefined;
	path = "";
	broadcast = new Moq.Signals.Signal(BAY);
	connected = new Moq.Signals.Signal<Pick<Moq.Origin.Table, "route"> | undefined>({
		route(at, options) {
			path = at;
			route = origin.route(at, options);
			return route;
		},
	});
	teleop = new Teleop({ origin: connected, broadcast });
	camera = scene();
	teleop.scene(camera);
	teleop.status(status());
});

afterEach(() => {
	teleop.close();
	origin.close();
	installed.close();
});

test("groups an agent's parts and derives its viewer path", () => {
	teleop.scene(
		scene((value) => {
			const arm = value.entities[2];
			value.entities.push({ ...arm, id: 9, name: "Hand", kind: "static", parentId: 3 });
			value.entities.push({ ...arm, id: 10, name: "Cup", kind: "static", parentId: 9, controllable: undefined });
		}),
	);
	expect([...teleop.robots.keys()]).toEqual(["arm", "rover", "spare"]);
	expect(teleop.robots.get("arm")).toMatchObject({ name: "Arm", kind: "ik_target", parts: [3, 9] });
	// Clicking a carried child selects the robot, and clicking scenery keeps the selection.
	expect(teleop.selectEntity(10)?.agentId).toBe("arm");
	expect(teleop.selectEntity(1)).toBeUndefined();
	expect(teleop.robot?.agentId).toBe("arm");
	expect(viewerPrefix(BAY, "arm")).toBe(Moq.Path.from("viewer/stage/bay/arm"));
	expect(viewerPrefix(Moq.Path.from("stage/bay/extra"), "arm")).toBeUndefined();
	expect(viewerPrefix(Moq.Path.from("other/bay"), "arm")).toBeUndefined();
});

test("every command matches the shape of its control.json fixture", async () => {
	const shape = (command: object) =>
		Object.fromEntries(Object.entries(command).map(([key, value]) => [key, key === "type" ? value : typeof value]));
	const seen = new Map<string, Control>();
	await clock.advance(Duration.micros(1_250_000));
	for (const agent of ["arm", "rover"]) {
		teleop.select(agent);
		expect(teleop.claim()).toBe(true);
		expect(path).toBe(`viewer/stage/bay/${agent}/${pilot()}`);
		const commands = await reader();
		expect((await commands.track.info()).maxAge?.asMillis()).toBe(250);
		const record = async () => {
			const command = await commands.next();
			seen.set(command.type, command);
			return command;
		};
		const first = await record();
		expect(first.timestamps).toEqual([{ label: "sent", ts: 1_250_000 }]);
		teleop.estop();
		await record();
		teleop.resume();
		await record();
		teleop.respawn();
		expect((await record()).sequence).toBe(first.sequence + 3);
		commands.close();
	}
	for (const fixture of controls) {
		const command = seen.get(fixture.type);
		if (!command) throw new Error(`never sent ${fixture.type}`);
		expect(shape(command)).toEqual(shape(fixture));
	}
});

test("repeats current input every 250 ms with a fresh sequence and timestamp", async () => {
	teleop.select("rover");
	teleop.claim();
	const commands = await reader();
	expect(await commands.next()).toMatchObject({ type: "drive", sequence: 1, linear: 0, angular: 0 });
	teleop.press("KeyW");
	expect(await commands.next()).toMatchObject({ sequence: 2, linear: 1 });
	for (const beat of [1, 2]) {
		await clock.advance(Duration.millis(250));
		expect(await commands.next()).toEqual({
			type: "drive",
			sequence: 2 + beat,
			timestamps: [{ label: "sent", ts: 250_000 * beat }],
			linear: 1,
			angular: 0,
		});
	}
	commands.close();
});

test("failed publication clears the stop request and allows a new claim", () => {
	teleop.select("rover");
	const initial = connected.peek();
	connected.set({
		route() {
			throw new Error("offline");
		},
	});
	expect(() => teleop.estop()).toThrow("offline");
	expect(teleop.stopping).toBe(false);
	connected.set(initial);
	expect(teleop.claim()).toBe(true);
});

test("lease state follows status through claim, takeover, spectating and handback", () => {
	expect(teleop.phase).toBe("unavailable");
	teleop.select("rover");
	expect(teleop.phase).toBe("available");
	teleop.status(piloted("rover", "bob"));
	expect(teleop.phase).toBe("spectating");
	expect(teleop.owner).toBe("bob");
	expect(teleop.claim()).toBe(false);
	teleop.estop();
	teleop.press("KeyW");
	expect(route).toBeUndefined();

	teleop.status(status());
	expect(teleop.claim()).toBe(true);
	expect(teleop.phase).toBe("claiming");
	// A status sent before the claim arrived does not cancel it.
	teleop.status(status());
	expect(teleop.phase).toBe("claiming");
	const mine = pilot();
	teleop.status(piloted("rover", mine));
	expect(teleop.phase).toBe("piloting");
	// Someone else flying another robot is irrelevant.
	teleop.status(status({ ...piloted("rover", mine).agents, arm: piloted("arm", "bob").agents.arm }));
	expect(teleop.phase).toBe("piloting");

	teleop.release();
	// Status still names the withdrawn route for a moment.
	expect(teleop.phase).toBe("available");
	expect(teleop.claim()).toBe(true);
	teleop.status(piloted("rover", "bob"));
	expect(teleop.phase).toBe("spectating");
	expect(route?.announced).toBe(false);

	teleop.status(status());
	teleop.claim();
	teleop.status(piloted("rover", pilot()));
	// The producer timed this viewer out.
	teleop.status(status());
	expect(teleop.phase).toBe("available");
	expect(route?.announced).toBe(false);
});

test("RTT uses only this viewer's own echoes and its own clock", async () => {
	teleop.select("rover");
	teleop.claim();
	const commands = await reader();
	const command = await commands.next();
	await clock.advance(Duration.micros(12_500));
	teleop.status(piloted("rover", pilot(), { ...command, timestamps: [{ label: "sent", ts: 7 }] }));
	expect(teleop.rttMs).toBeUndefined();
	teleop.status(piloted("rover", pilot(), command));
	expect(teleop.rttMs).toBe(12.5);
	await clock.advance(Duration.millis(5));
	teleop.status(piloted("rover", pilot(), command));
	expect(teleop.rttMs).toBe(12.5);
	teleop.release();
	expect(teleop.rttMs).toBeUndefined();
	commands.close();
});

test("clamps the IK target to its workspace and reports the limit", async () => {
	const bounds = { min: [0, 0.5, -1], max: [2, 2, 1] } as const;
	expect(clampTarget([3, 1, -4], { min: [...bounds.min], max: [...bounds.max] })).toEqual([2, 1, -1]);
	expect(clampTarget([3, 1, -4])).toEqual([3, 1, -4]);

	teleop.select("arm");
	const tool = clampTarget(camera.worldTransform(3).pos, camera.manifest.entities[2].controllable?.bounds);
	expect(teleop.target).toEqual(tool);
	teleop.claim();
	const commands = await reader();
	expect(await commands.next()).toMatchObject({ type: "ik_target", x: tool[0], y: tool[1], z: tool[2], gripper: 0 });
	expect(teleop.workspaceClamped).toBe(false);
	expect(teleop.moveTarget([3, 1, -4])).toEqual([2, 1, -1]);
	expect(await commands.next()).toMatchObject({ x: 2, y: 1, z: -1 });
	expect(teleop.workspaceClamped).toBe(true);
	teleop.moveTarget([1, 1, 0]);
	expect(await commands.next()).toMatchObject({ x: 1, y: 1, z: 0 });
	expect(teleop.workspaceClamped).toBe(false);
	teleop.setGripper(true);
	expect(await commands.next()).toMatchObject({ x: 1, gripper: 1 });
	// The producer's safe workspace may be tighter than the advertised box.
	teleop.status(piloted("arm", pilot(), undefined, { workspaceClamped: true }));
	expect(teleop.workspaceClamped).toBe(true);
	expect(teleop.moveTarget([Number.NaN, 1, 0])).toEqual([1, 1, 0]);
	commands.close();
});

test("dragging a free arm claims it, and a spectator's drag does nothing", () => {
	teleop.select("arm");
	teleop.status(piloted("arm", "alice"));
	const before = teleop.target;
	expect(teleop.moveTarget([1, 1, 0])).toEqual(before);
	expect(teleop.holding).toBe(false);
	teleop.status(status());
	expect(teleop.moveTarget([1, 1, 0])).toEqual([1, 1, 0]);
	expect(teleop.holding).toBe(true);
});

test("drive keys belong to the robot only while its lease is held", async () => {
	teleop.select("rover");
	expect(teleop.press("KeyW")).toBe(false);
	expect(camera.wasdCaptured).toBe(false);
	teleop.claim();
	expect(camera.wasdCaptured).toBe(true);
	const commands = await reader();
	await commands.next();
	expect(teleop.press("KeyQ")).toBe(false);
	expect(teleop.press("toString")).toBe(false);
	teleop.press("ArrowUp");
	expect(await commands.next()).toMatchObject({ linear: 1, angular: 0 });
	teleop.press("KeyA");
	expect(await commands.next()).toMatchObject({ linear: 1, angular: 1 });
	teleop.press("KeyD");
	expect(await commands.next()).toMatchObject({ linear: 1, angular: 0 });
	teleop.neutral();
	expect(await commands.next()).toMatchObject({ linear: 0, angular: 0 });
	commands.close();

	// Capture moves with the controller across a revision, and ends with the lease.
	camera.setFreeCam(true);
	const next = scene((value) => {
		value.revision = 2;
	});
	next.adoptInteraction(camera);
	teleop.scene(next);
	expect(teleop.holding).toBe(true);
	expect(next.wasdCaptured).toBe(true);
	expect(next.freeCam).toBe(true);
	teleop.release();
	expect(next.wasdCaptured).toBe(false);

	teleop.select("arm");
	teleop.claim();
	expect(next.wasdCaptured).toBe(false);
	expect(teleop.press("KeyW")).toBe(false);
});

test("a gamepad drives after resting at centre, and keys win over it", () => {
	teleop.select("rover");
	teleop.pollGamepads([pad(0, -1)]);
	teleop.claim();
	teleop.pollGamepads([null, pad(0, -1)]);
	expect(teleop.axes).toEqual([0, 0]);
	teleop.pollGamepads([null, pad(0.05, -0.1)]);
	teleop.pollGamepads([pad(0, 0), pad(0.575, -1)]);
	expect(teleop.axes).toEqual([1, -0.5]);
	teleop.pollGamepads([pad(0, 0, -1, 0)]);
	expect(teleop.axes).toEqual([0, 1]);
	teleop.press("KeyS");
	expect(teleop.axes).toEqual([-1, 0]);
	teleop.releaseKey("KeyS");
	teleop.pollGamepads([]);
	expect(teleop.axes).toEqual([0, 0]);
});

test("estop repeats until resumed, then motion waits for fresh input", async () => {
	teleop.select("rover");
	teleop.claim();
	const commands = await reader();
	await commands.next();
	teleop.press("KeyW");
	await commands.next();
	teleop.estop();
	const stop = await commands.next();
	expect(stop.type).toBe("estop");
	expect(teleop.stopping).toBe(true);
	expect(teleop.estopped).toBe(false);
	// Claimed keys stay away from the camera but cannot move a stopped robot.
	expect(teleop.press("KeyA")).toBe(true);
	teleop.status(piloted("rover", pilot(), stop, { estopped: true }));
	expect(teleop.estopped).toBe(true);
	for (let beat = 0; beat < 2; beat++) {
		await clock.advance(Duration.millis(250));
		expect((await commands.next()).type).toBe("estop");
	}
	teleop.resume();
	const reset = await commands.next();
	expect(reset.type).toBe("reset_estop");
	teleop.press("KeyW");
	teleop.pollGamepads([pad(0, 0)]);
	teleop.pollGamepads([pad(0, -1)]);
	expect(teleop.axes).toEqual([0, 0]);
	await clock.advance(Duration.millis(250));
	const beat = await commands.next();
	expect(beat).toMatchObject({ type: "drive", linear: 0, angular: 0 });
	// A lost reset leaves the producer stopped even as it echoes heartbeats.
	teleop.status(piloted("rover", pilot(), beat, { estopped: true }));
	teleop.press("KeyW");
	expect(teleop.axes).toEqual([0, 0]);
	teleop.resume();
	const retry = await commands.next();
	expect(retry.type).toBe("reset_estop");
	teleop.status(piloted("rover", pilot(), retry));
	expect(teleop.press("KeyW", true)).toBe(true);
	expect(teleop.axes).toEqual([0, 0]);
	teleop.press("KeyW");
	expect(await commands.next()).toMatchObject({ type: "drive", linear: 1 });
	commands.close();
});

test("claiming and resuming hold a multi-part arm at its tool centre, listed last", async () => {
	const finger = (id: number, x: number) => ({
		...manifestSchema.parse(structuredClone(manifest)).entities[2],
		id,
		name: `Part ${id}`,
		kind: "static" as const,
		parentId: undefined,
		initialTransform: {
			pos: [x, 1, 0] as [number, number, number],
			quat: [0, 0, 0, 1] as [0, 0, 0, 1],
			uniformScale: 1,
		},
	});
	teleop.scene(scene((value) => value.entities.push(finger(20, 0.9), finger(21, 1.1), finger(22, 1))));
	teleop.select("arm");
	teleop.claim();
	const commands = await reader();
	expect(await commands.next()).toMatchObject({ type: "ik_target", x: 1, y: 1, z: 0 });
	teleop.estop();
	await commands.next();
	teleop.resume();
	await commands.next();
	await clock.advance(Duration.millis(250));
	expect(await commands.next()).toMatchObject({ type: "ik_target", x: 1, y: 1, z: 0 });
	commands.close();
});

test("estop on a free robot is its first command", async () => {
	teleop.select("arm");
	teleop.estop();
	const commands = await reader();
	expect(await commands.next()).toMatchObject({ type: "estop", sequence: 1 });
	expect(teleop.moveTarget([1, 1, 0])).toEqual(teleop.target);
	commands.close();
});

test("respawn is sent once and clears the stop, aiming the arm at its initial pose", async () => {
	teleop.select("arm");
	teleop.respawn();
	expect(route).toBeUndefined();
	teleop.moveTarget([2, 2, 1]);
	teleop.setGripper(true);
	teleop.estop();
	teleop.respawn();
	expect(teleop.gripper).toBe(0);
	// Bench [1, 0, 0] plus arm [0.25, 0.5, 0].
	expect(teleop.target).toEqual([1.25, 0.5, 0]);
	const commands = await reader();
	await clock.advance(Duration.millis(250));
	const types: string[] = [];
	for (let last = 0; last < 6; ) {
		const command = await commands.next();
		types.push(command.type);
		if (command.type === "respawn") teleop.status(piloted("arm", pilot(), command));
		if (command.sequence === 6) expect(command).toMatchObject({ gripper: 0 });
		last = command.sequence;
	}
	expect(teleop.stopping).toBe(false);
	expect(types.slice(-2)).toEqual(["respawn", "ik_target"]);
	expect(types.filter((type) => type === "respawn")).toHaveLength(1);
	commands.close();
});

test("every way of leaving withdraws the control broadcast", async () => {
	const claim = async () => {
		if (!teleop.robots.size) teleop.scene(camera);
		teleop.status(status());
		teleop.select("rover");
		expect(teleop.claim()).toBe(true);
		teleop.estop();
		await yieldNow();
		expect(route?.announced).toBe(true);
	};
	const released = async () => {
		await yieldNow();
		expect(route?.announced).toBe(false);
		expect(teleop.holding).toBe(false);
		expect(teleop.stopping).toBe(false);
		expect(camera.wasdCaptured).toBe(false);
	};
	const origins = connected.peek();
	const leave: Record<string, () => unknown> = {
		release: () => teleop.release(),
		"other robot": () => teleop.select("spare"),
		"scene end": () => teleop.scene(undefined),
		"lost status": () => teleop.status(undefined),
		"robot removed": () =>
			teleop.scene(
				scene((value) => {
					value.entities[3].controllable = undefined;
				}),
			),
		disconnect: () => connected.set(undefined),
		idle: () => clock.advance(Duration.secs(30)),
		close: () => teleop.close(),
	};
	for (const act of Object.values(leave)) {
		connected.set(origins);
		teleop.scene(camera);
		await claim();
		await act();
		await released();
	}
	teleop.status(status());
	expect(teleop.claim()).toBe(false);
});

test("a free robot can be stopped before state arrives, but cannot be claimed for motion", async () => {
	teleop.scene(new CameraController(camera.manifest));
	teleop.select("arm");
	expect(teleop.claim()).toBe(false);
	teleop.moveTarget([1, 1, 0]);
	expect(route).toBeUndefined();
	teleop.estop();
	const commands = await reader();
	expect((await commands.next()).type).toBe("estop");
	teleop.resume();
	await clock.advance(Duration.millis(250));
	expect((await commands.next()).type).toBe("estop");
	commands.close();
});

test("a stale status cannot unlock IK or the gripper during reset", async () => {
	teleop.select("arm");
	teleop.claim();
	const commands = await reader();
	const initial = await commands.next();
	teleop.estop();
	await commands.next();
	teleop.resume();
	const reset = await commands.next();
	const held = teleop.target;
	teleop.status(piloted("arm", pilot(), initial));
	teleop.setGripper(true);
	teleop.moveTarget([2, 2, 1]);
	expect(teleop.target).toEqual(held);
	expect(teleop.gripper).toBe(0);
	await clock.advance(Duration.millis(250));
	const heartbeat = await commands.next();
	expect(heartbeat.sequence).toBe(reset.sequence + 1);
	teleop.status(piloted("arm", pilot(), heartbeat));
	teleop.setGripper(true);
	expect(teleop.gripper).toBe(1);
	commands.close();
});

test("holding a drive key unchanged does not renew an idle lease", async () => {
	teleop.select("rover");
	teleop.claim();
	teleop.press("KeyW");
	await clock.advance(Duration.secs(29));
	expect(teleop.holding).toBe(true);
	teleop.press("KeyW", true);
	await clock.advance(Duration.secs(1));
	expect(teleop.holding).toBe(false);
	expect(camera.wasdCaptured).toBe(false);
});
