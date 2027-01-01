import { LeaseClient, type Stamp } from "@moq/demo-ui/control";
import * as Moq from "@moq/net";
import { type CameraController, compose, type Pose, type Vec3 } from "./camera.ts";
import type { Box, Control, Manifest, Status } from "./wire.ts";

/** One controllable agent. Its parts share a lease, command kind and workspace. */
export interface Robot {
	agentId: string;
	name: string;
	kind: "ik_target" | "drive";
	bounds?: Box;
	/** Entity IDs in manifest order. */
	parts: number[];
}

/**
 * - `unavailable`: no robot is selected or its producer has not reported it.
 * - `available`: autonomous and free to claim.
 * - `claiming`: publishing commands, not yet confirmed by status.
 * - `piloting`: status names this viewer.
 * - `spectating`: status names another pilot.
 */
export type Phase = "unavailable" | "available" | "claiming" | "piloting" | "spectating";

const KEYS: Readonly<Record<string, readonly [linear: number, angular: number]>> = {
	KeyW: [1, 0],
	ArrowUp: [1, 0],
	KeyS: [-1, 0],
	ArrowDown: [-1, 0],
	KeyA: [0, 1],
	ArrowLeft: [0, 1],
	KeyD: [0, -1],
	ArrowRight: [0, -1],
};
const DEADZONE = 0.15;

export type Pad = Pick<Gamepad, "connected" | "axes">;

export function robots(manifest: Manifest): Map<string, Robot> {
	const found = new Map<string, Robot>();
	for (const { id, name, controllable } of manifest.entities) {
		if (!controllable) continue;
		const robot = found.get(controllable.agentId);
		if (robot) robot.parts.push(id);
		else found.set(controllable.agentId, { ...controllable, name, parts: [id] });
	}
	return found;
}

/** `viewer/stage/{stageName}/{agentId}`, or undefined when the broadcast is not `stage/{stageName}`. */
export function viewerPrefix(broadcast: Moq.Path.Valid, agentId: string): Moq.Path.Valid | undefined {
	const [root, name, ...rest] = broadcast.split("/");
	return root === "stage" && name && !rest.length ? Moq.Path.from("viewer/stage", name, agentId) : undefined;
}

export function clampTarget(point: Vec3, bounds?: Box): Vec3 {
	if (!bounds) return [...point];
	return point.map((value, axis) => Math.min(bounds.max[axis], Math.max(bounds.min[axis], value))) as Vec3;
}

const same = (a: Vec3, b: Vec3) => a.every((value, axis) => value === b[axis]);

/** Hundredths absorb stick noise, which would otherwise count as fresh input. */
function stick(value: number | undefined): number {
	const magnitude = Math.abs(value ?? 0);
	if (!(magnitude > DEADZONE)) return 0;
	return (Math.sign(value ?? 0) * Math.round((100 * (Math.min(1, magnitude) - DEADZONE)) / (1 - DEADZONE))) / 100;
}

export interface TeleopProps {
	origin: Moq.Signals.Getter<Pick<Moq.Origin.Table, "route"> | undefined>;
	broadcast: Moq.Signals.Getter<Moq.Path.Valid>;
}

/** This viewer's selected robot and its exclusive lease. DOM-free, so a host can supply its own UI. */
export class Teleop {
	readonly #props: TeleopProps;
	readonly #prefix = new Moq.Signals.Signal<Moq.Path.Valid>(Moq.Path.from("viewer/stage"));
	readonly #client: LeaseClient<Control>;
	readonly #keys = new Set<string>();
	#pad: [number, number] = [0, 0];
	#padArmed = false;
	#camera?: CameraController;
	#robots = new Map<string, Robot>();
	#robot?: Robot;
	#status?: Status;
	#confirmed = false;
	#target?: Vec3;
	#clamped = false;
	#gripper = 0;
	#stopping = false;
	#resetSequence?: number;
	#rtt?: number;

	constructor(props: TeleopProps) {
		this.#props = props;
		this.#client = new LeaseClient<Control>({
			origin: props.origin,
			viewerPrefix: this.#prefix,
			snapshot: (stamp) => this.#snapshot(stamp),
			onStop: () => this.#reset(),
		});
	}

	get robots(): ReadonlyMap<string, Robot> {
		return this.#robots;
	}
	get robot(): Robot | undefined {
		return this.#robot;
	}
	/** Whether commands are being published, confirmed or not. */
	get holding(): boolean {
		return this.#client.viewer.peek() !== undefined;
	}
	/** This viewer's pilot ID while it holds or claims a lease. */
	get pilotId(): string | undefined {
		return this.#client.viewer.peek();
	}
	/** The pilot named by the latest status, whoever it is. */
	get owner(): string | undefined {
		const agent = this.#agent;
		return agent?.mode === "piloted" ? agent.pilotId : undefined;
	}
	get phase(): Phase {
		if (this.holding) return this.#confirmed ? "piloting" : "claiming";
		if (!this.#robot || !this.#agent || !viewerPrefix(this.#props.broadcast.peek(), this.#robot.agentId))
			return "unavailable";
		return this.#client.isSpectator(this.owner) ? "spectating" : "available";
	}
	/** Whether a local stop is active or its reset still awaits an acknowledgement. */
	get stopping(): boolean {
		return this.#stopping || this.#resetSequence !== undefined;
	}
	/** Whether the producer reports the robot stopped. */
	get estopped(): boolean {
		return !!this.#agent?.estopped;
	}
	get workspaceClamped(): boolean {
		return this.holding && (this.#clamped || (this.#confirmed && !!this.#agent?.workspaceClamped));
	}
	/** Latest control round trip in milliseconds, on this viewer's clock. */
	get rttMs(): number | undefined {
		return this.#rtt;
	}
	/** 0 is open and 1 is closed. */
	get gripper(): number {
		return this.#gripper;
	}
	/** The commanded IK target, or the tool's live position while this viewer commands none. */
	get target(): Vec3 | undefined {
		if (this.#robot?.kind !== "ik_target") return undefined;
		return this.#target ?? this.#tool();
	}

	get #agent() {
		return this.#robot && this.#status?.agents[this.#robot.agentId];
	}

	/** Follow a new manifest revision, or release and forget everything when the scene ends. */
	scene(camera: CameraController | undefined): void {
		const previous = this.#robot;
		if (this.#camera && this.#camera !== camera) this.#camera.wasdCaptured = false;
		this.#camera = camera;
		this.#robots = camera ? robots(camera.manifest) : new Map();
		const next = previous && this.#robots.get(previous.agentId);
		if (!camera) this.#status = undefined;
		if (!next || next.kind !== previous?.kind) {
			this.select(undefined);
			return;
		}
		this.#robot = next;
		this.#capture();
		if (this.#target) {
			// Reapply changed bounds even before this revision's first keyframe.
			const point = this.#target;
			this.#target = clampTarget(point, next.bounds);
			this.#clamped = !same(this.#target, point);
			if (this.#clamped && !this.stopping && !this.estopped) this.#client.send();
		}
	}

	/** Select a robot by agent, releasing any other. */
	select(agentId: string | undefined): void {
		const robot = agentId === undefined ? undefined : this.#robots.get(agentId);
		if (robot && robot === this.#robot) return;
		this.release();
		this.#robot = robot;
	}

	/** Select the robot owning an entity or its nearest controllable ancestor. */
	selectEntity(id: number | undefined): Robot | undefined {
		const entities = this.#camera?.manifest.entities ?? [];
		for (let next = id; next !== undefined; ) {
			const entity = entities.find((item) => item.id === next);
			if (entity?.controllable) {
				this.select(entity.controllable.agentId);
				return this.#robot;
			}
			next = entity?.parentId;
		}
		return undefined;
	}

	/** Take the selected robot's lease, unless another pilot holds it. */
	claim(): boolean {
		return !!this.#camera?.ready && this.#claim();
	}

	#claim(): boolean {
		if (this.holding) return true;
		if (this.phase !== "available" || !this.#robot) return false;
		const prefix = viewerPrefix(this.#props.broadcast.peek(), this.#robot.agentId);
		if (!prefix) return false;
		this.#prefix.set(prefix);
		// Hold the tool where it is until the first drag.
		if (!this.#stopping) this.#target ??= this.#tool();
		try {
			this.#client.start();
		} finally {
			if (!this.holding) this.#reset();
		}
		this.#capture();
		return this.holding;
	}

	/** Withdraw the control broadcast, which ends the lease. */
	release(): void {
		this.#client.stop();
	}

	/** Stop the robot. Taking a free robot for this makes `estop` its first command. */
	estop(): void {
		if (this.#stopping) return;
		if (!this.holding && this.phase !== "available") return;
		this.#stopping = true;
		this.#resetSequence = undefined;
		this.#neutral();
		if (this.holding) this.#client.send();
		else if (!this.#claim()) this.#stopping = false;
	}

	/** Clear the stop. Motion waits for fresh input. */
	resume(): void {
		if (this.holding && this.#camera?.ready && (this.stopping || this.estopped))
			this.#restart("reset_estop", this.#tool());
	}

	respawn(): void {
		// State still shows the old pose, so aim at the one the robot is about to jump to.
		if (this.holding) this.#restart("respawn", this.#tool(true));
	}

	/** Move the IK target, clamped to the workspace. Returns where it landed. */
	moveTarget(point: Vec3): Vec3 | undefined {
		const robot = this.#robot;
		if (robot?.kind !== "ik_target" || !point.every(Number.isFinite)) return this.target;
		if (this.stopping || this.estopped || !this.claim()) return this.target;
		const target = clampTarget(point, robot.bounds);
		this.#clamped = !same(target, point);
		const changed = !this.#target || !same(target, this.#target);
		this.#target = target;
		if (changed) this.#client.send();
		return target;
	}

	setGripper(closed: boolean): void {
		if (this.#robot?.kind !== "ik_target" || !this.holding || this.stopping || this.estopped) return;
		if (this.#gripper === Number(closed)) return;
		this.#gripper = Number(closed);
		this.#client.send();
	}

	/** Press a drive key by `KeyboardEvent.code`, returning whether it was taken from the camera. */
	press(code: string, repeat = false): boolean {
		if (!this.#driving || !Object.hasOwn(KEYS, code)) return false;
		// A key held through a stop must be pressed again.
		if (!repeat && !this.stopping && !this.estopped) this.#drive(() => this.#keys.add(code));
		return true;
	}
	releaseKey(code: string): void {
		this.#drive(() => this.#keys.delete(code));
	}
	/** Let go of every input, as when focus leaves. */
	neutral(): void {
		this.#drive(() => this.#neutral());
	}

	/** Sample gamepads. The left stick, or right stick sideways, drives once it has rested at centre. */
	pollGamepads(pads: readonly (Pad | null)[]): void {
		if (!this.#driving || this.stopping || this.estopped) return;
		let axes: [number, number] = [0, 0];
		for (const pad of pads) {
			if (!pad?.connected) continue;
			const candidate: [number, number] = [0 - stick(pad.axes[1]), 0 - (stick(pad.axes[0]) || stick(pad.axes[2]))];
			if (!candidate[0] && !candidate[1]) continue;
			axes = candidate;
			break;
		}
		if (!axes[0] && !axes[1]) this.#padArmed = true;
		if (!this.#padArmed) return;
		this.#drive(() => {
			this.#pad = axes;
		});
	}

	/** Current normalized `[linear, angular]`. Keys win over a gamepad. */
	get axes(): [number, number] {
		if (!this.#keys.size) return [...this.#pad];
		let linear = 0;
		let angular = 0;
		for (const key of this.#keys) {
			linear += KEYS[key][0];
			angular += KEYS[key][1];
		}
		return [Math.max(-1, Math.min(1, linear)), Math.max(-1, Math.min(1, angular))];
	}

	/** Apply one status snapshot, or undefined when status is lost. */
	status(snapshot: Status | undefined): void {
		this.#status = snapshot;
		if (!snapshot) {
			this.release();
			return;
		}
		if (!this.#robot || !this.holding) return;
		const agent = this.#agent;
		this.#confirmed = this.#client.status(this.owner) === "piloted";
		if (!this.#confirmed || agent?.mode !== "piloted" || agent.pilotId !== this.pilotId) return;
		if (agent.estopped) this.#neutral();
		const rtt = this.#client.echo(agent.pilotId, agent.sequence, agent.timestamps[0].ts);
		if (rtt === undefined) return;
		this.#rtt = rtt;
		// A delayed pre-stop echo must not unlock motion. Status may skip
		// the reset itself and name a later safe heartbeat.
		if (!agent.estopped && this.#resetSequence !== undefined && agent.sequence >= this.#resetSequence)
			this.#resetSequence = undefined;
	}

	close(): void {
		this.#client.close();
	}

	get #driving() {
		return this.#robot?.kind === "drive" && this.holding;
	}

	#drive(change: () => void) {
		const [linear, angular] = this.axes;
		change();
		const next = this.axes;
		if (!this.#driving || (next[0] === linear && next[1] === angular)) return;
		this.#client.send();
	}

	#neutral() {
		this.#keys.clear();
		this.#pad = [0, 0];
		this.#padArmed = false;
	}

	#restart(type: "reset_estop" | "respawn", target: Vec3 | undefined) {
		const stopped = this.stopping || this.estopped;
		this.#stopping = false;
		this.#neutral();
		if (type === "respawn") this.#gripper = 0;
		this.#target = target;
		this.#clamped = false;
		const sent = this.#client.send({ once: (stamp) => ({ type, ...wire(stamp) }) });
		this.#resetSequence = stopped ? sent?.sequence : undefined;
	}

	#reset() {
		this.#neutral();
		this.#stopping = false;
		this.#confirmed = false;
		this.#resetSequence = undefined;
		this.#target = undefined;
		this.#clamped = false;
		this.#gripper = 0;
		this.#rtt = undefined;
		this.#capture();
	}

	/** WASD drives instead of flying for exactly as long as this viewer publishes drive commands. */
	#capture() {
		if (this.#camera) this.#camera.wasdCaptured = this.#driving;
	}

	/** The contract lists the tool centre last, so commanding its own pose holds the robot still. */
	#tool(initial = false): Vec3 | undefined {
		const robot = this.#robot;
		const camera = this.#camera;
		const part = robot?.parts.at(-1);
		if (robot?.kind !== "ik_target" || !camera || part === undefined) return undefined;
		const pose = initial ? initialPose(camera.manifest, part) : camera.worldTransform(part);
		return clampTarget(pose.pos, robot.bounds);
	}

	#snapshot(stamp: Stamp): Control {
		const echo = wire(stamp);
		if (this.#stopping) return { type: "estop", ...echo };
		if (this.#robot?.kind === "ik_target") {
			const [x, y, z] = this.#target ?? [0, 0, 0];
			return { type: "ik_target", ...echo, x, y, z, gripper: this.#gripper };
		}
		const [linear, angular] = this.axes;
		return { type: "drive", ...echo, linear, angular };
	}
}

function wire({ sequence, sentUs }: Stamp): Pick<Control, "sequence" | "timestamps"> {
	return { sequence, timestamps: [{ label: "sent", ts: sentUs }] };
}

function initialPose(manifest: Manifest, id: number): Pose {
	const entities = new Map(manifest.entities.map((entity) => [entity.id, entity]));
	let entity = entities.get(id);
	if (!entity) throw new Error("Unknown entity");
	let pose: Pose = entity.initialTransform;
	while (entity?.parentId !== undefined) {
		entity = entities.get(entity.parentId);
		if (entity) pose = compose(entity.initialTransform, pose);
	}
	return pose;
}
