/** The web app consumes lease status. Model the producer deadlines independently here,
 * then replay the stopped pilot's handback against the actual browser client. */
import { deepStrictEqual, equal } from "node:assert/strict";
import { readFileSync } from "node:fs";
import * as Json from "@moq/json";
import * as Moq from "@moq/net";
import * as fc from "fast-check";
import manifest from "../fixtures/manifest.json";
import status from "../fixtures/status.json";
import { CameraController } from "./src/camera.ts";
import { clampTarget, Teleop } from "./src/teleop.ts";
import {
	type Control,
	controlSchema,
	decodeState,
	type Entity,
	manifestSchema,
	type Status,
	statusSchema,
} from "./src/wire.ts";

type Spec = NonNullable<Entity["controllable"]>;
type Step = { ms: number; who: number; payload?: string; close?: boolean };
export type LeaseCase = { op: "lease"; spec: Spec; steps: Step[] };
const rover: Spec = { agentId: "rover", kind: "drive" };
const arm: Spec = { agentId: "arm", kind: "ik_target" };
const bounded: Spec = { ...arm, bounds: { min: [-0.23, 0.833, -0.38], max: [0.21, 1.25, 0.38] } };
const stop = { type: "estop" };
const drive = (linear: number) => ({ type: "drive", linear, angular: 0 });
const target = (gripper: number) => ({ type: "ik_target", x: 2, y: 1, z: -0.5, gripper });
const raw = (command: object, sequence: number) =>
	JSON.stringify({ sequence, timestamps: [{ label: "sent", ts: sequence }], ...command });
const send = (sequence: number, command: object, ms = (sequence - 1) * 250, who = 0): Step => ({
	ms,
	who,
	payload: raw(command, sequence),
});

export const stopped: LeaseCase = {
	op: "lease",
	spec: rover,
	steps: [
		send(1, stop),
		...Array.from({ length: 119 }, (_, i) => send(i + 2, drive(i % 2 ? -1 : 1))),
		send(121, stop),
		send(122, drive(1)),
		send(123, drive(-1)),
	],
};

const valid = raw(drive(1), 1);
export const pinned: LeaseCase[] = [
	stopped,
	{
		op: "lease",
		spec: rover,
		steps: [
			...[
				valid.replace('"sequence":1', '"sequence":2,"sequence":1'),
				valid.replace('"ts":1', '"ts":0,"\\u0074s":1'),
				valid.replace('"sent"', '"received"'),
				raw({ ...stop, timestamps: [["sent", 1]] }, 1),
				valid.replace('"ts":1', '"ts":0.5'),
				valid.replace('"linear":1', '"linear":1e400'),
				valid.padEnd(1025),
				valid.replace('"sequence":1', '"sequence":1.5'),
				raw({ ...stop, extra: 1 }, 1),
				raw(drive(0), Number.MAX_SAFE_INTEGER + 1),
				valid.replace('"sequence":1', '"sequence":1.0').replace('"ts":1', '"ts":1e0'),
				valid,
			].map((payload) => ({ ms: 0, who: 0, payload })),
			send(2, drive(-1), 500, 1),
			send(3, drive(1), 1000, 1),
			{ ms: 1000, who: 0, close: true },
			{ ms: 2000, who: 1 },
		],
	},
	...[arm, bounded].map(
		(spec): LeaseCase => ({
			op: "lease",
			spec,
			steps: [send(1, target(-1)), send(2, target(2)), send(3, drive(1)), send(3, stop)],
		}),
	),
];

const axis = fc.constantFrom(-2, -1, -0.5, 0, 0.125, 0.5, 1, 2);
const operation = fc.record({
	delay: fc.constantFrom(0, 125, 250, 500, 875, 1000, 30000),
	who: fc.nat(2),
	kind: fc.nat(11),
	axis,
	replay: fc.boolean(),
});
export const leases = fc
	.tuple(fc.constantFrom(rover, arm, bounded), fc.array(operation, { minLength: 2, maxLength: 16 }))
	.map(([spec, ops]): LeaseCase => {
		let ms = 0;
		const steps = ops.map(({ delay, who, kind, axis, replay }, i) => {
			ms += delay;
			if (kind === 0) return { ms, who, close: true };
			if (kind === 1) return { ms, who };
			const command =
				[stop, { type: "reset_estop" }, { type: "respawn" }, drive(axis), target(axis), { ...stop, extra: true }][
					kind - 2
				] ?? (spec.kind === "drive" ? drive(axis) : target(axis));
			return send(replay ? 1 : i + 1, command, ms, who);
		});
		return { op: "lease", spec, steps };
	});

type Agent = Status["agents"][string];
type Applied = [string, Record<string, number>];
type Result = [boolean, Applied | null, Agent];
const pilots = ["alice", "alice", "bob"];

function parse(payload: string, spec: Spec) {
	const bytes = new TextEncoder().encode(payload);
	if (bytes.length > 1024) return;
	const decoder = new Json.Snapshot.Decoder<Control>({ schema: controlSchema });
	try {
		decoder.snapshot(bytes);
	} catch (e) {
		if (e instanceof Json.DuplicateKey || e instanceof SyntaxError) return;
		throw e;
	}
	const parsed = controlSchema.safeParse(decoder.value);
	if (!parsed.success) return;
	const command = parsed.data;
	const { sequence, timestamps, type } = command;
	let values: Record<string, number> = {};
	let clamped = false;
	if (type === "drive") {
		if (spec.kind !== type) return;
		const clamp = (n: number) => Math.max(-1, Math.min(n, 1));
		values = { linear: clamp(command.linear), angular: clamp(command.angular) };
	} else if (type === "ik_target") {
		if (spec.kind !== type) return;
		const [x, y, z] = clampTarget([command.x, command.y, command.z], spec.bounds);
		clamped = x !== command.x || y !== command.y || z !== command.z;
		values = { x, y, z, gripper: command.gripper };
	}
	const action: Applied = [type, values];
	return { sequence, timestamps, type, clamped, action, key: JSON.stringify(action) };
}

export function model({ spec, steps }: LeaseCase): Result[] {
	let holder: { who: number; watchdog: number; idle: number; key: string; ignored?: string; echo: Agent } | undefined;
	const parked = new Map<number, (string | undefined)[]>();
	const sequence = [0, 0, 0];
	return steps.map(({ ms, who, close, payload }): Result => {
		let released = false;
		if (holder && (ms >= holder.idle || ms >= holder.watchdog || (close && holder.who === who))) {
			if (ms >= holder.idle) parked.set(holder.who, [holder.key, holder.ignored]);
			holder = undefined;
			released = true;
		}
		if (close) parked.delete(who);
		let applied: Applied | null = null;
		const input = payload === undefined ? undefined : parse(payload, spec);
		if (input && input.sequence > sequence[who]) {
			sequence[who] = input.sequence;
			if ((!holder || holder.who === who) && !parked.get(who)?.includes(input.key)) {
				if (holder?.echo.estopped && input.type === spec.kind) {
					holder.watchdog = ms + 1000;
					holder.ignored = input.key;
				} else {
					parked.delete(who);
					const echo: Agent = {
						mode: "piloted",
						pilotId: pilots[who],
						sequence: input.sequence,
						timestamps: input.timestamps,
					};
					if (input.type === "estop") echo.estopped = true;
					if (input.clamped) echo.workspaceClamped = true;
					holder = {
						who,
						watchdog: ms + 1000,
						idle: holder?.key === input.key ? holder.idle : ms + 30000,
						key: input.key,
						ignored: echo.estopped ? holder?.ignored : undefined,
						echo,
					};
					applied = input.action;
				}
			}
		}
		return [released, applied, holder?.echo ?? { mode: "autonomous" }];
	});
}

export function checkHandback(results: Result[]) {
	const origin = new Moq.Origin.Producer();
	const client = new Teleop({
		origin: new Moq.Signals.Signal(origin),
		broadcast: new Moq.Signals.Signal(Moq.Path.from("stage/bay")),
	});
	const report = (rover: Agent) => client.status(statusSchema.parse({ ...status, agents: { rover } }));
	try {
		const camera = new CameraController(manifestSchema.parse(manifest));
		camera.apply(decodeState(readFileSync(new URL("../fixtures/state-keyframe.bin", import.meta.url))), 0);
		client.scene(camera);
		client.select("rover");
		report({ mode: "autonomous" });
		client.estop();
		for (const [i, [release, action, echo]] of results.entries()) {
			equal(release, i === 120);
			if (i < 120) {
				equal(echo.estopped, true);
				equal(action?.[0], i === 0 ? "estop" : undefined);
			} else if (i < 122) deepStrictEqual([action, echo], [null, { mode: "autonomous" }]);
			else {
				deepStrictEqual(action, ["drive", { linear: -1, angular: 0 }]);
				equal(echo.estopped, undefined);
				equal(client.claim(), true);
			}
			report(echo.mode === "piloted" ? { ...echo, pilotId: client.pilotId ?? "" } : echo);
			equal(client.phase, echo.mode === "piloted" ? "piloting" : "available");
			equal(client.estopped, i < 120);
		}
	} finally {
		client.close();
		origin.close();
	}
}
