import { Duration } from "@moq/clock";
import * as Moq from "@moq/net";
import { ControlPublisher, type Stamp } from "@moq-demos/ui/control";
import type { AgentKind, ControlInput } from "./schemas.ts";

export interface HeldControls {
	forward: number;
	lateral: number;
	vertical: number;
	yaw: number;
	brake: boolean;
}
export const neutralControls = (): HeldControls => ({ forward: 0, lateral: 0, vertical: 0, yaw: 0, brake: false });
const keys = new Set([
	"KeyW",
	"KeyA",
	"KeyS",
	"KeyD",
	"ArrowUp",
	"ArrowDown",
	"ArrowLeft",
	"ArrowRight",
	"KeyQ",
	"KeyE",
	"ShiftLeft",
	"ShiftRight",
	"Space",
]);

export function mapKeyboard(kind: AgentKind, held: ReadonlySet<string>): HeldControls {
	const down = (...names: string[]) => names.some((name) => held.has(name));
	const signed = (positive: string[], negative: string[]) => (down(...positive) ? 1 : 0) - (down(...negative) ? 1 : 0);
	if (kind === "drone")
		return {
			forward: signed(["KeyW", "ArrowUp"], ["KeyS", "ArrowDown"]),
			lateral: signed(["KeyD", "ArrowRight"], ["KeyA", "ArrowLeft"]),
			vertical: signed(["ShiftLeft", "ShiftRight"], ["Space"]),
			yaw: signed(["KeyE"], ["KeyQ"]),
			brake: false,
		};
	return {
		forward: signed(["KeyW", "ArrowUp"], ["KeyS", "ArrowDown"]),
		lateral: signed(["KeyD", "ArrowRight"], ["KeyA", "ArrowLeft"]),
		vertical: 0,
		yaw: 0,
		brake: down("Space"),
	};
}
export function mapGamepad(kind: AgentKind, pad: Gamepad): HeldControls {
	const axis = (index: number) =>
		Math.abs(pad.axes[index] ?? 0) < 0.12 ? 0 : Math.max(-1, Math.min(1, pad.axes[index] ?? 0));
	const brake = Boolean(pad.buttons[0]?.pressed || pad.buttons[1]?.pressed);
	if (kind === "drone")
		return {
			forward: -axis(1),
			lateral: axis(0),
			vertical: (pad.buttons[5]?.value ?? 0) - (pad.buttons[4]?.value ?? 0),
			yaw: axis(2),
			brake,
		};
	return { forward: -axis(1), lateral: axis(0), vertical: 0, yaw: 0, brake };
}
export function controlFromHeld(kind: AgentKind, held: HeldControls, stamp: Stamp): ControlInput {
	if (kind === "car")
		return {
			type: "control",
			seq: stamp.sequence,
			sent_ms: stamp.sentMs,
			kind,
			throttle: held.forward,
			steer: held.lateral,
			brake: held.brake ? 1 : 0,
		};
	if (kind === "robot")
		return {
			type: "control",
			seq: stamp.sequence,
			sent_ms: stamp.sentMs,
			kind,
			linear: held.forward,
			angular: held.lateral,
		};
	return {
		type: "control",
		seq: stamp.sequence,
		sent_ms: stamp.sentMs,
		kind,
		vx: held.lateral,
		vy: held.forward,
		vz: held.vertical,
		yaw_rate: held.yaw,
	};
}
export interface FleetControlProps {
	origin: Moq.Signals.Getter<Pick<Moq.Origin.Table, "route"> | undefined>;
	viewerPrefix: Moq.Signals.Getter<Moq.Path.Valid>;
	kind: Moq.Signals.Getter<AgentKind>;
}
export class FleetControl {
	readonly publisher: ControlPublisher<ControlInput>;
	readonly viewer: Moq.Signals.Getter<string | undefined>;
	readonly held = new Moq.Signals.Signal<ReadonlySet<string>>(new Set());
	readonly #props: FleetControlProps;
	constructor(props: FleetControlProps) {
		this.#props = props;
		this.publisher = new ControlPublisher({
			origin: props.origin,
			viewerPrefix: props.viewerPrefix,
			heartbeat: true,
			idle: Duration.secs(30),
			snapshot: (stamp) => controlFromHeld(props.kind.peek(), this.current(), stamp),
		});
		this.viewer = this.publisher.viewer;
	}
	current(): HeldControls {
		return mapKeyboard(this.#props.kind.peek(), this.held.peek());
	}
	start(): void {
		this.publisher.start();
	}
	setKey(code: string, pressed: boolean): boolean {
		if (!keys.has(code)) return false;
		const next = new Set(this.held.peek());
		pressed ? next.add(code) : next.delete(code);
		this.held.set(next);
		this.publisher.start();
		this.publisher.send({ held: next.size > 0 });
		return true;
	}
	setGamepad(pad: Gamepad): void {
		this.publisher.start();
		this.publisher.send({ held: true, once: (stamp) => this.#fromGamepad(pad, stamp) });
	}
	estop(active: boolean): void {
		this.publisher.send({ once: (stamp) => ({ type: "estop", seq: stamp.sequence, sent_ms: stamp.sentMs, active }) });
	}
	respawn(): void {
		this.publisher.send({ once: (stamp) => ({ type: "respawn", seq: stamp.sequence, sent_ms: stamp.sentMs }) });
	}
	release(): void {
		this.publisher.send({ once: (stamp) => ({ type: "release", seq: stamp.sequence, sent_ms: stamp.sentMs }) });
		this.publisher.stop();
	}
	rtt(sequence: number, sentMs?: number): number | undefined {
		const viewer = this.viewer.peek();
		return viewer === undefined ? undefined : this.publisher.echo(viewer, sequence, sentMs);
	}
	close(): void {
		this.publisher.close();
	}
	#fromGamepad(pad: Gamepad, stamp: Stamp): ControlInput {
		return controlFromHeld(this.#props.kind.peek(), mapGamepad(this.#props.kind.peek(), pad), stamp);
	}
}
