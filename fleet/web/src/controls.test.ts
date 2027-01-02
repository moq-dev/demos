import { afterEach, beforeEach, expect, test } from "bun:test";
import { Duration, type Installed, yieldNow } from "@moq/clock";
import { Manual } from "@moq/clock/test";
import * as Moq from "@moq/net";
import { FleetControl } from "./controls.ts";

let clock: Manual;
let installed: Installed;
let origin: Moq.Origin.Producer;
let control: FleetControl;
beforeEach(() => {
	clock = new Manual();
	installed = clock.install();
	origin = new Moq.Origin.Producer();
	control = new FleetControl({
		origin: new Moq.Signals.Signal(origin),
		viewerPrefix: new Moq.Signals.Signal(Moq.Path.from("viewer/fleet/car-1")),
		kind: new Moq.Signals.Signal("car" as const),
	});
});
afterEach(() => {
	control.close();
	origin.close();
	installed.close();
});

const pad = (forward: number, index = 0) => ({ index, axes: [0, -forward], buttons: [] }) as unknown as Gamepad;

test("an idle gamepad neither claims the agent nor overrides held keys", () => {
	control.setGamepads([pad(0)]);
	expect(control.viewer.peek()).toBeUndefined();
	control.setKey("KeyW", true);
	control.setGamepads([pad(0.05)]);
	expect(control.current().forward).toBe(1);
});

for (const [name, released] of [
	["centered", [pad(0)]],
	["disconnected", [null]],
] as const) {
	test(`a ${name} stick stops the agent and resumes the idle timer`, async () => {
		control.setGamepads([pad(0)]);
		control.setGamepads([pad(0.5)]);
		expect(control.current().forward).toBe(0.5);
		await yieldNow();
		await clock.advance(Duration.secs(31));
		expect(control.viewer.peek()).toBeDefined();

		control.setGamepads(released);
		expect(control.isNeutral()).toBe(true);
		await yieldNow();
		await clock.advance(Duration.secs(31));
		expect(control.viewer.peek()).toBeUndefined();
	});
}

test("only a pad seen at rest drives, whichever slot it holds", () => {
	control.setGamepads([pad(-1), null, pad(0, 2)]);
	expect(control.viewer.peek()).toBeUndefined();
	control.setGamepads([pad(-1), null, pad(0.5, 2)]);
	expect(control.viewer.peek()).toBeDefined();
	expect(control.current().forward).toBe(0.5);
});

test("input held through a handback does not claim the agent again", () => {
	control.setKey("KeyW", true);
	control.setGamepads([pad(0)]);
	control.setGamepads([pad(1)]);
	control.publisher.status(control.viewer.peek());
	control.publisher.status(undefined);
	expect(control.viewer.peek()).toBeUndefined();
	control.setKey("KeyW", true);
	control.setGamepads([pad(1)]);
	expect(control.viewer.peek()).toBeUndefined();

	control.setGamepads([pad(0)]);
	control.setGamepads([pad(1)]);
	expect(control.viewer.peek()).toBeDefined();
});

test("a steady stick sends nothing, leaving repeats to the heartbeat", () => {
	control.setGamepads([pad(0)]);
	control.setGamepads([pad(1)]);
	const before = control.publisher.send()?.sequence ?? 0;
	control.setGamepads([pad(1)]);
	expect(control.publisher.send()?.sequence).toBe(before + 1);
});

test("centering the stick keeps the lease while a key is held", async () => {
	control.setKey("KeyW", true);
	control.setGamepads([pad(0)]);
	control.setGamepads([pad(-1)]);
	expect(control.current().forward).toBe(-1);
	control.setGamepads([pad(0)]);
	expect(control.current().forward).toBe(1);
	await yieldNow();
	await clock.advance(Duration.secs(31));
	expect(control.viewer.peek()).toBeDefined();
});

test("spectating releases held input and ignores new presses, never releases", () => {
	control.setKey("KeyW", true);
	control.setSpectator(true);
	expect(control.viewer.peek()).toBeUndefined();
	expect(control.isNeutral()).toBe(true);
	expect(control.setKey("KeyW", true)).toBe(false);
	expect(control.setKey("KeyW", false)).toBe(true);

	control.setSpectator(false);
	control.setKey("KeyA", true);
	expect(control.current()).toMatchObject({ forward: 0, lateral: -1 });
});

test("respawn clears held input and lets the pilot go idle", async () => {
	control.setKey("KeyW", true);
	const viewer = control.viewer.peek();
	expect(viewer).toBeDefined();
	control.respawn();
	expect(control.viewer.peek()).toBe(viewer);
	expect(control.isNeutral()).toBe(true);
	await yieldNow();
	await clock.advance(Duration.secs(31));
	expect(control.viewer.peek()).toBeUndefined();
});

test("control RTT survives repeated echoes until the lease changes", async () => {
	control.start();
	const first = control.publisher.send();
	if (!first) throw new Error("the control track did not start");
	expect(control.rtt(first.sequence + 1, 0)).toBeUndefined();
	await clock.advance(Duration.millis(15));
	expect(control.rtt(first.sequence, first.sentMs)).toBe(15);
	await clock.advance(Duration.millis(40));
	expect(control.rtt(first.sequence, first.sentMs)).toBe(15);

	control.publisher.stop();
	expect(control.rtt(first.sequence, first.sentMs)).toBeUndefined();
	control.start();
	expect(control.rtt(first.sequence, first.sentMs)).toBeUndefined();
});

test("replugging a deflected pad into a previously centered slot does not claim until seen at rest", () => {
	control.setGamepads([pad(0)]);
	control.setGamepads([null]);
	control.setGamepads([pad(1)]);
	expect(control.viewer.peek()).toBeUndefined();
	expect(control.isNeutral()).toBe(true);

	control.setGamepads([pad(0)]);
	control.setGamepads([pad(0.5)]);
	expect(control.viewer.peek()).toBeDefined();
	expect(control.current().forward).toBe(0.5);
});

test("temporary !canDrive stops driving without pruning connected pads, while disconnect still prunes", () => {
	control.setGamepads([pad(0)]);
	control.setGamepads([pad(0.5)]);
	expect(control.current().forward).toBe(0.5);

	// Brief stall while pad stays connected: stop driving, keep pad centered-verified.
	control.setGamepads([pad(0.5)], false);
	expect(control.isNeutral()).toBe(true);
	control.setGamepads([pad(0.5)], true);
	expect(control.current().forward).toBe(0.5);

	// Disconnecting while !canDrive prunes the slot, so a deflected replug cannot drive.
	control.setGamepads([null], false);
	expect(control.isNeutral()).toBe(true);
	control.setGamepads([pad(1)], true);
	expect(control.isNeutral()).toBe(true);
});
