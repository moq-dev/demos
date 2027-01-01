import { expect, test } from "bun:test";
import * as Json from "@moq/json";
import * as Moq from "@moq/net";
import { controlFromHeld, mapKeyboard } from "./controls.ts";
import { type FleetStatus, leaseState, parseFleetStatus } from "./schemas.ts";

const status = {
	version: 1,
	seq: 4,
	timestamp_us: 1000,
	parked: false,
	capacity: { hd_active: 1, hd_max: 2, sd_active: 2, sd_max: 16, degraded: false },
	agents: [
		{
			id: "car-1",
			kind: "car",
			cameras: [{ id: "front", video_state: "ok" }],
			pose: { x: 0, y: 1, z: 2, yaw: 0, pitch: 0, roll: 0, speed: 3 },
			lease: { mode: "piloted", driver_id: "alice", cmd_seq: 4, cmd_sent_ms: 990 },
		},
	],
} as const;
test("parses fleet/status and distinguishes pilot, spectator, autonomous", () => {
	const parsed = parseFleetStatus(status);
	expect(parsed.agents).toHaveLength(1);
	expect(leaseState(parsed.agents[0], "alice")).toBe("piloted");
	expect(leaseState(parsed.agents[0], "bob")).toBe("spectator");
	expect(
		leaseState(
			{ ...parsed.agents[0], lease: { ...parsed.agents[0].lease, mode: "autonomous", driver_id: null } },
			"bob",
		),
	).toBe("autonomous");
});
test("the viewer ignores the deployed worker's extra lease flag during rollout", () => {
	const [agent] = status.agents;
	for (const estopped of [false, true]) {
		const deployed = { ...agent, lease: { ...agent.lease, estopped } };
		expect(parseFleetStatus({ ...status, agents: [deployed] })).toEqual(parseFleetStatus(status));
	}
});
test("maps car, robot, and drone controls to their wire shapes", () => {
	const stamp = { sequence: 7, sentMs: 42, sentUs: 42000 };
	const held = mapKeyboard("car", new Set(["KeyW", "KeyA"]));
	expect(controlFromHeld("car", held, stamp)).toMatchObject({ kind: "car", throttle: 1, steer: 1 });
	expect(controlFromHeld("robot", held, stamp)).toMatchObject({ kind: "robot", linear: 1, angular: 1 });
	expect(
		controlFromHeld("drone", { forward: 1, lateral: -1, vertical: 0.5, yaw: 1, brake: false }, stamp),
	).toMatchObject({ kind: "drone", vx: -1, vy: 0.5, vz: -1, yaw_rate: -1 });
	expect(controlFromHeld("car", { ...held, brake: true }, stamp)).toMatchObject({ throttle: 0, steer: 1, brake: 1 });
});
test("reads a fleet/status snapshot from a mock MoQ broadcast", async () => {
	const origin = new Moq.Origin.Producer();
	const route = origin.route(Moq.Path.from("fleet/status"));
	const track = route.broadcast.createTrack("status");
	if (!track) throw new Error("status track was not created");
	const producer = new Json.Snapshot.Producer<FleetStatus>({ track, deltas: false });
	const consumer = new Json.Snapshot.Consumer<FleetStatus>({ track });
	producer.update(parseFleetStatus(status), Moq.Time.Timestamp.unscaled(0n));
	expect((await consumer.next())?.value.seq).toBe(4);
	consumer.close();
	producer.finish();
	route.close();
	origin.close();
});
