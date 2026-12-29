/**
 * Publishes this viewer's input as a `control` broadcast, only while it gives any.
 *
 * @module
 */

import { Duration } from "@moq/clock";
import type * as Moq from "@moq/net";
import { ControlPublisher } from "@moq-demos/ui/control";
import type { Latency } from "./latency.ts";
import type { Control } from "./schemas.ts";

/** The `KeyboardEvent.code` values that steer. */
const KEYS: ReadonlySet<string> = new Set([
	"KeyW",
	"KeyA",
	"KeyS",
	"KeyD",
	"ArrowUp",
	"ArrowDown",
	"ArrowLeft",
	"ArrowRight",
]);

// Stop publishing after a minute without input or a held key.
const IDLE = Duration.secs(60);

/** Inputs of {@link Controls}. */
export interface ControlsProps {
	/** Where to publish, or undefined while disconnected. */
	origin: Moq.Signals.Getter<Pick<Moq.Origin.Table, "route"> | undefined>;
	/** The prefix viewers publish beneath. */
	viewerPrefix: Moq.Signals.Getter<Moq.Path.Valid>;
	/** Told of each input event sent. */
	latency: Latency;
}

/** This viewer's held keys and drag, and the broadcast that carries them. */
export class Controls {
	#latency: Latency;
	#publisher: ControlPublisher<Control>;
	#keys = new Set<string>();
	#pointer: [number, number] = [0, 0];

	/** This viewer's id, the last segment of its broadcast, while it publishes. */
	readonly viewer: Moq.Signals.Getter<string | undefined>;

	constructor(props: ControlsProps) {
		this.#latency = props.latency;
		this.#publisher = new ControlPublisher<Control>({
			origin: props.origin,
			viewerPrefix: props.viewerPrefix,
			idle: IDLE,
			snapshot: ({ sequence }) => ({ sequence, keys: [...this.#keys], pointer: this.#rounded() }),
			onStop: () => {
				this.#keys.clear();
				this.#pointer = [0, 0];
				this.#latency.reset();
			},
		});
		this.viewer = this.#publisher.viewer;
	}

	/** The producer measures drags from this first, neutral snapshot. */
	start(): void {
		this.#publisher.start();
	}

	/** Press a key at the event time `at`, returning whether it is a control. */
	press(code: string, at: number): boolean {
		if (!KEYS.has(code)) return false;
		this.start();
		if (this.viewer.peek() && !this.#keys.has(code)) {
			this.#keys.add(code);
			this.#send(at);
		}
		return true;
	}

	/** Release a key. */
	release(code: string): void {
		if (this.#keys.delete(code)) this.#send();
	}

	/** Release every key, as when focus leaves. */
	releaseAll(): void {
		if (!this.#keys.size) return;
		this.#keys.clear();
		this.#send();
	}

	/** Drag by a distance in pixels at the event time `at`. */
	drag(dx: number, dy: number, at: number): void {
		this.start();
		if (!this.viewer.peek()) return;
		const before = this.#rounded();
		this.#pointer = [this.#pointer[0] + dx, this.#pointer[1] + dy];
		const [x, y] = this.#rounded();
		if (x !== before[0] || y !== before[1]) this.#send(at);
	}

	/** Stop publishing. Idempotent. */
	close(): void {
		this.#publisher.close();
	}

	#rounded(): [number, number] {
		return [Math.round(this.#pointer[0]), Math.round(this.#pointer[1])];
	}

	// Publish the current state, awaiting its picture if an event at `at` changed it.
	#send(at?: number): void {
		const stamp = this.#publisher.send({ held: this.#keys.size > 0 });
		if (stamp && at !== undefined) this.#latency.sent(stamp.sequence, at);
	}
}
