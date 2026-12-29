/** Viewer control broadcasts on a borrowed origin. */

import { Duration, Instant, now } from "@moq/clock";
import * as Json from "@moq/json";
import * as Moq from "@moq/net";

const HEARTBEAT = Duration.millis(250);
// Bound unacknowledged input even if status never arrives, as in World's frame matcher.
const MAX_PENDING = 256;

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
	/** Current continuous input, sampled on start, input changes and heartbeats. */
	snapshot: (stamp: Stamp) => T;
	heartbeat?: boolean;
	/** Defaults to the teleop lease's 30 seconds. Heartbeats never count as activity. */
	idle?: Duration;
	onStop?: () => void;
}

interface Session<T> {
	id: string;
	origin: Pick<Moq.Origin.Table, "route">;
	prefix: Moq.Path.Valid;
	route: Moq.Origin.Route;
	producer: Json.Snapshot.Producer<T>;
}

/** One ephemeral viewer, with a fresh path and route identity each time it starts. */
export class ControlPublisher<T> {
	readonly viewer: Moq.Signals.Getter<string | undefined>;
	readonly #props: ControlProps<T>;
	readonly #session = new Moq.Signals.Signal<Session<T> | undefined>(undefined);
	readonly #effects = new Moq.Signals.Effect();
	readonly #activity = new Moq.Signals.Signal<number | undefined>(0);
	readonly #pending = new Map<number, Instant>();
	#sequence = 0;
	#micros = 0;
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
		this.#effects.run((effect) => {
			if (!effect.get(this.#session) || effect.get(this.#activity) === undefined) return;
			effect.timer(() => this.stop(), props.idle ?? Duration.secs(30));
		});
	}

	/** Publish an initial snapshot before making the track discoverable. */
	start(): void {
		const origin = this.#props.origin.peek();
		if (!origin || this.#closed || this.#session.peek()) return;
		const prefix = this.#props.viewerPrefix.peek();
		const bytes = crypto.getRandomValues(new Uint8Array(6));
		const id = Array.from(bytes, (byte) => (byte % 36).toString(36)).join("");
		const route = origin.route(Moq.Path.from(prefix, id), { hidden: true });
		try {
			const track = route.broadcast.createTrack("control", {
				timescale: Moq.Time.Timescale.MICRO,
				maxAge: this.#props.heartbeat ? HEARTBEAT : undefined,
			});
			if (!track) throw new Error("the control track already exists");
			const producer = new Json.Snapshot.Producer<T>({ track, deltas: false });
			const session = { id, origin, prefix, route, producer };
			this.#session.set(session);
			this.send();
			route.announce();
		} catch (error) {
			route.close();
			this.stop();
			throw error;
		}
	}

	/** Record real input. A one-shot command such as respawn is never repeated by a heartbeat.
	 * Lease readers must use next() with a 250 ms delay so a heartbeat cannot supersede a
	 * buffered action. Keep safety requests like estop in snapshot until status acknowledges them.
	 * World suspends the idle timer while a key is held. */
	send(options: { once?: (stamp: Stamp) => T; held?: boolean } = {}): Stamp | undefined {
		const session = this.#session.peek();
		if (!session) return;
		const stamp = this.#publish(session, options.once ?? this.#props.snapshot);
		if (stamp) this.#activity.set(options.held ? undefined : stamp.sequence);
		return stamp;
	}

	#publish(session: Session<T>, snapshot: (stamp: Stamp) => T): Stamp | undefined {
		if (session !== this.#session.peek()) return;
		if (
			session.origin !== this.#props.origin.peek() ||
			session.prefix !== this.#props.viewerPrefix.peek() ||
			session.route.broadcast.closed.peek() !== undefined
		) {
			this.stop();
			return;
		}
		// Keep World's u32 sequence across restarts.
		this.#sequence = (this.#sequence + 1) >>> 0;
		const sequence = this.#sequence;
		const sent = now();
		const elapsed = sent.since(Instant.ZERO);
		const stamp = { sequence, ...timestamps(elapsed) };
		// Only the transport needs distinct timestamps for sends in the same clock tick.
		this.#micros = Math.max(this.#micros + 1, Math.round(elapsed.asMicros()));
		session.producer.update(snapshot(stamp), Moq.Time.Timestamp.fromMicros(this.#micros));
		this.#pending.set(sequence, sent);
		if (this.#pending.size > MAX_PENDING) {
			const oldest = this.#pending.keys().next();
			if (!oldest.done) this.#pending.delete(oldest.value);
		}
		return stamp;
	}

	/** Match a sentMs or sentUs echo once and return RTT in milliseconds on the local clock. */
	echo(viewer: string, sequence: number, timestamp?: number): number | undefined {
		if (viewer !== this.viewer.peek()) return;
		const sent = this.#pending.get(sequence);
		if (sent === undefined) return;
		if (timestamp !== undefined) {
			const { sentMs, sentUs } = timestamps(sent.since(Instant.ZERO));
			if (timestamp !== sentMs && timestamp !== sentUs) return;
		}
		for (const earlier of this.#pending.keys()) {
			this.#pending.delete(earlier);
			if (earlier === sequence) break;
		}
		return now().since(sent).asMillis();
	}

	/** Withdraw the broadcast, leaving the borrowed origin usable. */
	stop(): void {
		const session = this.#session.peek();
		if (!session) return;
		this.#session.set(undefined);
		this.#pending.clear();
		this.#activity.set(0);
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
	#previous?: string;

	constructor(props: Omit<ControlProps<T>, "heartbeat">) {
		super({ ...props, heartbeat: true });
	}

	status(pilot: string | undefined): "autonomous" | "piloted" | "spectator" {
		// A status still in flight when we restarted can name the route we just closed.
		if (pilot !== undefined && pilot === this.#previous) {
			return this.viewer.peek() === undefined ? "spectator" : "autonomous";
		}
		this.#previous = undefined;
		if (pilot === undefined) {
			// Ignore initial free status while claiming, but respect a server handback.
			if (this.#owned) this.stop();
			return "autonomous";
		}
		if (pilot === this.viewer.peek()) {
			this.#owned = true;
			return "piloted";
		}
		this.stop();
		return "spectator";
	}

	override stop(): void {
		this.#owned = false;
		this.#previous = this.viewer.peek() ?? this.#previous;
		super.stop();
	}
}
