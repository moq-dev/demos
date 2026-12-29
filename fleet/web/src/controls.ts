import { Duration } from "@moq/clock";
import * as Moq from "@moq/net";
import { LeaseClient, type Stamp } from "@moq-demos/ui/control";
import type { AgentKind, ControlInput } from "./schemas.ts";
export interface HeldControls {
	forward: number;
	lateral: number;
	vertical: number;
	yaw: number;
	brake: boolean;
}
export const neutralControls = (): HeldControls => ({ forward: 0, lateral: 0, vertical: 0, yaw: 0, brake: false });
const isNeutral = (value: HeldControls): boolean =>
	value.forward === 0 && value.lateral === 0 && value.vertical === 0 && value.yaw === 0 && !value.brake;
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
	if (held.brake)
		return kind === "car"
			? { type: "control", seq: stamp.sequence, sent_ms: stamp.sentMs, kind, throttle: 0, steer: 0, brake: 1 }
			: kind === "robot"
				? { type: "control", seq: stamp.sequence, sent_ms: stamp.sentMs, kind, linear: 0, angular: 0 }
				: { type: "control", seq: stamp.sequence, sent_ms: stamp.sentMs, kind, vx: 0, vy: 0, vz: 0, yaw_rate: 0 };
	if (kind === "car")
		return {
			type: "control",
			seq: stamp.sequence,
			sent_ms: stamp.sentMs,
			kind,
			throttle: held.forward,
			steer: held.lateral,
			brake: 0,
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
	readonly publisher: LeaseClient<ControlInput>;
	readonly viewer: Moq.Signals.Getter<string | undefined>;
	readonly held = new Moq.Signals.Signal<ReadonlySet<string>>(new Set());
	readonly #props: FleetControlProps;
	#pad?: Gamepad;
	#estop?: boolean;
	#spectator = false;
	#rtt?: { viewer: string; ms: number };
	constructor(props: FleetControlProps) {
		this.#props = props;
		this.publisher = new LeaseClient({
			origin: props.origin,
			viewerPrefix: props.viewerPrefix,
			idle: Duration.secs(30),
			snapshot: (stamp) => this.#snapshot(stamp),
			// The server clears estop with the lease, so the next claim must not repeat it.
			onStop: () => {
				this.#estop = undefined;
			},
		});
		this.viewer = this.publisher.viewer;
	}
	current(): HeldControls {
		return this.#pad
			? mapGamepad(this.#props.kind.peek(), this.#pad)
			: mapKeyboard(this.#props.kind.peek(), this.held.peek());
	}
	start(): void {
		this.publisher.start();
	}
	setKey(code: string, pressed: boolean): boolean {
		if (pressed && this.#spectator) return false;
		if (this.#props.kind.peek() !== "drone" && ["KeyQ", "KeyE", "ShiftLeft", "ShiftRight"].includes(code)) return false;
		if (!keys.has(code)) return false;
		const next = new Set(this.held.peek());
		if (!pressed && !next.has(code)) return true;
		pressed ? next.add(code) : next.delete(code);
		this.held.set(next);
		if (pressed) this.publisher.start();
		this.publisher.send({ held: next.size > 0 });
		return true;
	}
	clear(): void {
		this.held.set(new Set());
		this.#pad = undefined;
		if (this.publisher.viewer.peek()) this.publisher.send({ held: false });
	}
	/** Drive with a deflected pad. A neutral or disconnected one hands control back to the keyboard. */
	setGamepad(pad: Gamepad | undefined): void {
		if (this.#spectator) return;
		if (!pad || isNeutral(mapGamepad(this.#props.kind.peek(), pad))) {
			if (!this.#pad) return;
			this.#pad = undefined;
			this.publisher.send({ held: this.held.peek().size > 0 });
			return;
		}
		this.#pad = pad;
		this.publisher.start();
		this.publisher.send({ held: true });
	}
	estop(active: boolean): void {
		if (this.#spectator) return;
		this.#estop = active ? true : undefined;
		this.publisher.start();
		this.publisher.send({
			held: true,
			once: (stamp) => ({ type: "estop", seq: stamp.sequence, sent_ms: stamp.sentMs, active }),
		});
	}
	respawn(): void {
		this.#estop = undefined;
		this.publisher.send({ once: (stamp) => ({ type: "respawn", seq: stamp.sequence, sent_ms: stamp.sentMs }) });
	}
	release(): void {
		this.#estop = undefined;
		this.publisher.send({ once: (stamp) => ({ type: "release", seq: stamp.sequence, sent_ms: stamp.sentMs }) });
		this.publisher.stop();
	}
	setSpectator(value: boolean): void {
		if (value === this.#spectator) return;
		this.#spectator = value;
		if (!value) return;
		this.publisher.stop();
		this.clear();
	}
	/** The latest control RTT of this lease. Status repeats an echo until a newer command arrives. */
	rtt(sequence: number, sentMs?: number): number | undefined {
		const viewer = this.viewer.peek();
		if (viewer === undefined) return undefined;
		const ms = this.publisher.echo(viewer, sequence, sentMs);
		if (ms !== undefined) this.#rtt = { viewer, ms };
		return this.#rtt?.viewer === viewer ? this.#rtt.ms : undefined;
	}
	close(): void {
		this.publisher.close();
	}
	#snapshot(stamp: Stamp): ControlInput {
		if (this.#estop !== undefined)
			return { type: "estop", seq: stamp.sequence, sent_ms: stamp.sentMs, active: this.#estop };
		return controlFromHeld(this.#props.kind.peek(), this.current(), stamp);
	}
	isNeutral(): boolean {
		return isNeutral(this.current());
	}
}
