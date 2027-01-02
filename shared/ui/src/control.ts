/** Viewer control broadcasts on a borrowed origin. */

import { Duration, Instant, now } from "@moq/clock";
import * as Json from "@moq/json";
import * as Moq from "@moq/net";

const HEARTBEAT = Duration.millis(250);
// Bound unacknowledged input even if status never arrives.
const MAX_PENDING = 256;
// Allow several rapid release/reclaim cycles while status is in flight.
const MAX_RELEASED = 16;

export interface Stamp {
	sequence: number;
	sentMs: number;
	sentUs: number;
}

function timestamps(elapsed: Duration) {
	return { sentMs: Math.floor(elapsed.asMillis()), sentUs: Math.floor(elapsed.asMicros()) };
}

export interface ControlProps<T> {
	origin: Moq.Signals.Getter<Pick<Moq.Origin.Table, "route"> | undefined>;
	viewerPrefix: Moq.Signals.Getter<Moq.Path.Valid>;
	/** Track name used by the viewer broadcast. Defaults to `control`. */
	track?: string;
	/** Track timescale. Defaults to microseconds for teleoperation. */
	timescale?: Moq.Time.Timescale;
	/** Whether the JSON producer may emit merge-patch deltas. Defaults to false. */
	deltas?: boolean;
	/** Current continuous input, sampled on start, input changes and heartbeats. */
	snapshot: (stamp: Stamp) => T;
	heartbeat?: boolean;
	/** Defaults to the teleop lease's 30 seconds. Heartbeats never count as activity. */
	idle?: Duration;
	/** Called once after a successful session ends, including idle expiry or a route change. */
	onStop?: () => void;
}

interface Session<T> {
	id: string;
	origin: Pick<Moq.Origin.Table, "route">;
	prefix: Moq.Path.Valid;
	route: Moq.Origin.Route;
	producer: Json.Snapshot.Producer<T>;
	pending: Map<number, Instant>;
}

/** One ephemeral viewer, with a fresh path and route identity each time it starts. */
export class ControlPublisher<T> {
	readonly viewer: Moq.Signals.Getter<string | undefined>;
	readonly #props: ControlProps<T>;
	readonly #session = new Moq.Signals.Signal<Session<T> | undefined>(undefined);
	readonly #effects = new Moq.Signals.Effect();
	readonly #held = new Moq.Signals.Signal(false);
	#lastActivity: Instant | undefined;
	#starting = false;
	#sequence = 0;
	#micros = 0;
	#millis = -1;
	#closed = false;

	constructor(props: ControlProps<T>) {
		this.#props = props;
		this.viewer = new Moq.Signals.Derived([this.#session], (session) => session?.id);
		this.#effects.run((effect) => {
			const session = effect.get(this.#session);
			if (!session) return;
			if (
				session.origin !== effect.get(props.origin) ||
				session.prefix !== effect.get(props.viewerPrefix) ||
				effect.get(session.route.broadcast.closed) !== undefined
			) {
				this.stop();
				return;
			}
			if (props.heartbeat) effect.interval(() => this.#publish(session, props.snapshot), HEARTBEAT);
		});
		const idle = props.idle ?? Duration.secs(30);
		this.#effects.run((effect) => {
			const session = effect.get(this.#session);
			if (!session || effect.get(this.#held)) return;
			const arm = (delay: Duration) => {
				effect.timer(() => {
					if (this.#session.peek() !== session || this.#held.peek() || this.#lastActivity === undefined) return;
					const remaining = idle.saturatingSub(now().since(this.#lastActivity));
					if (remaining.isZero()) this.stop();
					else arm(remaining);
				}, delay);
			};
			const initial = this.#lastActivity === undefined ? idle : idle.saturatingSub(now().since(this.#lastActivity));
			arm(initial);
		});
	}

	/** Publish an initial snapshot before announcing. A failed start leaves viewer unset
	 * and closes the provisional route without invoking onStop. */
	start(options: { held?: boolean } = {}): void {
		const origin = this.#props.origin.peek();
		if (!origin || this.#closed || this.#starting || this.#session.peek()) return;
		const prefix = this.#props.viewerPrefix.peek();
		const bytes = crypto.getRandomValues(new Uint8Array(6));
		const id = Array.from(bytes, (byte) => (byte % 36).toString(36)).join("");
		const route = origin.route(Moq.Path.from(prefix, id), { hidden: true });
		this.#starting = true;
		try {
			const timescale = this.#props.timescale ?? Moq.Time.Timescale.MICRO;
			if (timescale !== Moq.Time.Timescale.MILLI && timescale !== Moq.Time.Timescale.MICRO) {
				throw new Error("ControlPublisher supports only millisecond and microsecond tracks");
			}
			if (this.#props.timescale === Moq.Time.Timescale.MILLI) this.#millis = -1;
			const track = route.broadcast.createTrack(this.#props.track ?? "control", {
				timescale,
				maxAge: this.#props.heartbeat ? HEARTBEAT : undefined,
			});
			if (!track) throw new Error("the control track already exists");
			const producer = new Json.Snapshot.Producer<T>({ track, deltas: this.#props.deltas ?? false });
			const session = { id, origin, prefix, route, producer, pending: new Map<number, Instant>() };
			const { sent } = this.#write(session, this.#props.snapshot);
			if (this.#closed || !this.#current(session)) return;
			route.announce();
			this.#lastActivity = options.held ? undefined : sent;
			this.#held.set(Boolean(options.held));
			this.#session.set(session);
		} finally {
			this.#starting = false;
			if (this.#session.peek()?.route !== route) route.close();
		}
	}

	/** Record real input. A one-shot command such as respawn is never repeated by a heartbeat.
	 * Lease readers must use next() with a 250 ms delay so a heartbeat cannot supersede a
	 * buffered action. Keep safety requests like estop in snapshot until status acknowledges them.
	 * Send with held: true to suspend idle expiry until the next unheld send. */
	send(options: { once?: (stamp: Stamp) => T; held?: boolean } = {}): Stamp | undefined {
		const session = this.#session.peek();
		if (!session) return;
		const written = this.#publish(session, options.once ?? this.#props.snapshot);
		if (!written) return;
		this.#lastActivity = options.held ? undefined : written.sent;
		this.#held.set(Boolean(options.held));
		return written.stamp;
	}

	#current(session: Session<T>): boolean {
		return (
			session.origin === this.#props.origin.peek() &&
			session.prefix === this.#props.viewerPrefix.peek() &&
			session.route.broadcast.closed.peek() === undefined
		);
	}

	#publish(session: Session<T>, snapshot: (stamp: Stamp) => T): { stamp: Stamp; sent: Instant } | undefined {
		if (session !== this.#session.peek()) return;
		if (!this.#current(session)) {
			this.stop();
			return;
		}
		return this.#write(session, snapshot);
	}

	#write(session: Session<T>, snapshot: (stamp: Stamp) => T): { stamp: Stamp; sent: Instant } {
		// Keep the u32 sequence across restarts.
		this.#sequence = (this.#sequence + 1) >>> 0;
		const sequence = this.#sequence;
		const sent = now();
		const elapsed = sent.since(Instant.ZERO);
		const stamp = { sequence, ...timestamps(elapsed) };
		// Only the transport needs distinct timestamps for sends in the same clock tick.
		let at: Moq.Time.Timestamp;
		if (this.#props.timescale === Moq.Time.Timescale.MILLI) {
			this.#millis = Math.max(this.#millis + 1, Math.floor(elapsed.asMillis()));
			at = Moq.Time.Timestamp.fromMillis(this.#millis);
		} else {
			this.#micros = Math.max(this.#micros + 1, Math.round(elapsed.asMicros()));
			at = Moq.Time.Timestamp.fromMicros(this.#micros);
		}
		session.producer.update(snapshot(stamp), at);
		session.pending.set(sequence, sent);
		if (session.pending.size > MAX_PENDING) {
			const oldest = session.pending.keys().next();
			if (!oldest.done) session.pending.delete(oldest.value);
		}
		return { stamp, sent };
	}

	/** Match a sentMs or sentUs echo once and return RTT in milliseconds on the local clock. */
	echo(viewer: string, sequence: number, timestamp?: number): number | undefined {
		const session = this.#session.peek();
		if (!session || viewer !== session.id) return;
		const sent = session.pending.get(sequence);
		if (sent === undefined) return;
		if (timestamp !== undefined) {
			const { sentMs, sentUs } = timestamps(sent.since(Instant.ZERO));
			if (timestamp !== sentMs && timestamp !== sentUs) return;
		}
		for (const earlier of session.pending.keys()) {
			session.pending.delete(earlier);
			if (earlier === sequence) break;
		}
		return now().since(sent).asMillis();
	}

	/** Withdraw the broadcast, leaving the borrowed origin usable. */
	stop(): void {
		const session = this.#session.peek();
		if (!session) return;
		this.#lastActivity = undefined;
		this.#held.set(false);
		this.#session.set(undefined);
		try {
			session.producer.finish();
		} finally {
			session.route.close();
			this.#props.onStop?.();
		}
	}

	close(): void {
		this.#closed = true;
		this.#effects.close();
		this.stop();
	}
}

/** Heartbeats for an exclusive agent. Yield when status awards it to another pilot. */
export class LeaseClient<T> extends ControlPublisher<T> {
	#owned = false;
	readonly #released = new Set<string>();

	constructor(props: Omit<ControlProps<T>, "heartbeat">) {
		super({ ...props, heartbeat: true });
	}

	/** Does the reported pilot belong to someone else? This never changes the lease. */
	isSpectator(pilot: string | undefined): boolean {
		return pilot !== undefined && pilot !== this.viewer.peek() && !this.#released.has(pilot);
	}

	/** Apply server status. Late echoes of recently released routes never cancel a new claim. */
	status(pilot: string | undefined): "autonomous" | "piloted" | "spectator" {
		if (pilot === undefined) {
			// Ignore initial free status while claiming, but respect a server handback.
			if (this.#owned) this.stop();
			return "autonomous";
		}
		if (pilot === this.viewer.peek()) {
			this.#owned = true;
			return "piloted";
		}
		if (!this.isSpectator(pilot)) return this.#owned ? "piloted" : "autonomous";
		this.stop();
		return "spectator";
	}

	override stop(): void {
		this.#owned = false;
		const viewer = this.viewer.peek();
		if (viewer !== undefined) {
			this.#released.add(viewer);
			if (this.#released.size > MAX_RELEASED) {
				const oldest = this.#released.values().next();
				if (!oldest.done) this.#released.delete(oldest.value);
			}
		}
		super.stop();
	}
}
