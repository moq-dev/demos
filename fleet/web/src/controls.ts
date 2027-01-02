import { Duration } from "@moq/clock";
import { LeaseClient, type Stamp } from "@moq/demo-ui/control";
import * as Moq from "@moq/net";
import type { AgentKind, ControlInput } from "./schemas.ts";
import { mapTouch, type TouchControl } from "./touch.ts";
/** What the pilot asks for. Positive is forward, right, up, and clockwise. */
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
const isEqual = (a: HeldControls, b: HeldControls): boolean =>
	a.forward === b.forward &&
	a.lateral === b.lateral &&
	a.vertical === b.vertical &&
	a.yaw === b.yaw &&
	a.brake === b.brake;
export const drivingKeys: ReadonlySet<string> = new Set([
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
/** Map to the wire, where +Y is up, -Z is forward, and turning left is positive. */
export function controlFromHeld(kind: AgentKind, held: HeldControls, stamp: Stamp): ControlInput {
	if (held.brake)
		return kind === "car"
			? {
					type: "control",
					seq: stamp.sequence,
					sent_ms: stamp.sentMs,
					kind,
					throttle: 0,
					steer: -held.lateral,
					brake: 1,
				}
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
			steer: -held.lateral,
			brake: 0,
		};
	if (kind === "robot")
		return {
			type: "control",
			seq: stamp.sequence,
			sent_ms: stamp.sentMs,
			kind,
			linear: held.forward,
			angular: -held.lateral,
		};
	return {
		type: "control",
		seq: stamp.sequence,
		sent_ms: stamp.sentMs,
		kind,
		vx: held.lateral,
		vy: held.vertical,
		vz: -held.forward,
		yaw_rate: -held.yaw,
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
	#pad?: HeldControls;
	#touch?: HeldControls;
	// Pads seen at rest since the last claim, so one stuck deflected cannot claim an agent again and again.
	readonly #centered = new Set<number>();
	#spectator = false;
	#rtt?: { viewer: string; ms: number };
	constructor(props: FleetControlProps) {
		this.#props = props;
		this.publisher = new LeaseClient({
			origin: props.origin,
			viewerPrefix: props.viewerPrefix,
			idle: Duration.secs(30),
			snapshot: (stamp) => controlFromHeld(props.kind.peek(), this.current(), stamp),
			onStop: () => {
				this.#pad = undefined;
				this.#touch = undefined;
				this.#centered.clear();
			},
		});
		this.viewer = this.publisher.viewer;
	}
	current(): HeldControls {
		return this.#touch ?? this.#pad ?? mapKeyboard(this.#props.kind.peek(), this.held.peek());
	}
	start(): void {
		this.publisher.start();
	}
	setKey(code: string, pressed: boolean): boolean {
		if (pressed && this.#spectator) return false;
		if (this.#props.kind.peek() !== "drone" && ["KeyQ", "KeyE", "ShiftLeft", "ShiftRight"].includes(code)) return false;
		if (!drivingKeys.has(code)) return false;
		const next = new Set(this.held.peek());
		// Key repeat is not new input.
		if (pressed === next.has(code)) return true;
		pressed ? next.add(code) : next.delete(code);
		this.held.set(next);
		if (pressed) this.publisher.start();
		this.publisher.send({ held: this.#active() });
		return true;
	}
	/** Let go of the keyboard and gamepad, as when the canvas loses focus. Touches end on their own. */
	clear(): void {
		if (!this.held.peek().size && !this.#pad) return;
		this.held.set(new Set());
		this.#pad = undefined;
		if (this.publisher.viewer.peek()) this.publisher.send({ held: this.#active() });
	}
	#letGo(): void {
		this.held.set(new Set());
		this.#pad = undefined;
		this.#touch = undefined;
	}
	/** Whether the pilot is still asking for something, which suspends the idle timer. */
	#active(): boolean {
		return this.#touch !== undefined || this.#pad !== undefined || this.held.peek().size > 0;
	}
	setTouch(controls: ReadonlySet<TouchControl>): void {
		if (this.#spectator) return;
		const previous = this.#touch;
		this.#touch = controls.size ? mapTouch(this.#props.kind.peek(), controls) : undefined;
		if (this.#touch && !isNeutral(this.#touch) && (!previous || isNeutral(previous))) this.publisher.start();
		this.publisher.send({ held: this.#active() });
	}
	/** Forget disconnected pad slots so a replugged deflected pad must center before driving. */
	pruneGamepads(pads: readonly (Gamepad | null)[]): void {
		const connected = new Set<number>();
		for (const pad of pads) {
			if (pad && pad.connected !== false) connected.add(pad.index);
		}
		for (const index of this.#centered) {
			if (!connected.has(index)) this.#centered.delete(index);
		}
	}
	/** Drive with the first deflected pad. Once all are neutral or gone, the keyboard takes over. */
	setGamepads(pads: readonly (Gamepad | null)[], canDrive = true): void {
		this.pruneGamepads(pads);
		if (this.#spectator || !canDrive) {
			if (!this.#pad) return;
			this.#pad = undefined;
			if (!this.#spectator && this.publisher.viewer.peek()) this.publisher.send({ held: this.#active() });
			return;
		}
		let next: HeldControls | undefined;
		for (const pad of pads) {
			if (!pad || pad.connected === false) continue;
			const mapped = mapGamepad(this.#props.kind.peek(), pad);
			if (isNeutral(mapped)) this.#centered.add(pad.index);
			else if (this.#centered.has(pad.index)) next ??= mapped;
		}
		const last = this.#pad;
		if (next === last || (next && last && isEqual(next, last))) return;
		this.#pad = next;
		if (next) this.publisher.start();
		this.publisher.send({ held: this.#active() });
	}
	respawn(): void {
		this.#letGo();
		this.publisher.send({ once: (stamp) => ({ type: "respawn", seq: stamp.sequence, sent_ms: stamp.sentMs }) });
	}
	release(): void {
		this.#letGo();
		this.publisher.send({ once: (stamp) => ({ type: "release", seq: stamp.sequence, sent_ms: stamp.sentMs }) });
		this.publisher.stop();
	}
	setSpectator(value: boolean): void {
		if (value === this.#spectator) return;
		this.#spectator = value;
		if (!value) return;
		this.publisher.stop();
		this.#letGo();
	}
	isSpectator(): boolean {
		return this.#spectator;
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
	isNeutral(): boolean {
		return isNeutral(this.current());
	}
}
