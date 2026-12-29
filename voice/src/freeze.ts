import { Net } from "@moq/publish";
import { type Effect, type Getter, Signal } from "@moq/signals";

const CONTROL_TRACKS = new Set(["transcript.json.z", "voice.json"]);

/** Whether the demo's network-freeze control is safe to expose. */
export function freezeEnabled(replying: boolean, leadSeconds: number, replyFinished = false): boolean {
	return (replying && leadSeconds >= 3) || (replyFinished && leadSeconds > 0);
}

/**
 * Mirrors an agent broadcast into a local origin. The mirror follows the agent identity across
 * reconnects and pauses only the media track, so transcript and session-control messages continue
 * to reach the player while the buffered audio drains.
 */
export class ReplyForwarder {
	readonly #connection: Pick<Net.Connection, "origin">;
	readonly #name: Net.Path.Valid;
	readonly #origin = new Net.Origin.Producer();
	readonly #remaining = new Signal<number | undefined>(undefined);
	readonly #finished = new Signal(false);
	readonly #waiters = new Set<() => void>();
	#paused = false;
	#timer?: ReturnType<typeof setInterval>;
	#until = 0;
	#closed = false;

	readonly origin: Net.Origin.Reader = this.#origin.consume();
	readonly remaining: Getter<number | undefined> = this.#remaining;
	readonly finished: Getter<boolean> = this.#finished;

	constructor(effect: Effect, connection: Pick<Net.Connection, "origin">, name: Net.Path.Valid) {
		this.#connection = connection;
		this.#name = name;
		effect.cleanup(() => this.close());
		// Reading origin through the effect makes the pump start when Connection publishes its table,
		// rather than losing the call to a one-time peek during connection setup.
		effect.run((scope) => {
			const table = scope.get(this.#connection.origin);
			if (!table) return;
			const following = table.follow(this.#name);
			scope.cleanup(() => following.close());
			scope.run((mirror) => {
				const remote = mirror.get(following.active);
				if (remote) mirror.spawn(() => this.#mirror(mirror, remote));
			});
		});
	}

	freeze(durationMs = 3000): boolean {
		if (this.#closed || this.#paused || !Number.isFinite(durationMs) || durationMs <= 0) return false;
		this.#paused = true;
		this.#until = performance.now() + durationMs;
		this.#remaining.set(Math.ceil(durationMs / 1000));
		this.#timer = setInterval(() => {
			const left = Math.max(0, this.#until - performance.now());
			this.#remaining.set(left ? Math.ceil(left / 1000) : undefined);
			if (!left) this.resume();
		}, 100);
		return true;
	}

	resume(): void {
		if (!this.#paused) return;
		this.#paused = false;
		this.#remaining.set(undefined);
		if (this.#timer !== undefined) clearInterval(this.#timer);
		this.#timer = undefined;
		for (const wake of this.#waiters) wake();
		this.#waiters.clear();
	}

	close(): void {
		if (this.#closed) return;
		this.#closed = true;
		this.resume();
		this.#origin.close();
	}

	async #mirror(scope: Effect, remote: Net.Broadcast.Consumer): Promise<void> {
		const route = this.#origin.route(this.#name, { hidden: true });
		const producers = new Map<string, Net.Track.Producer>();
		let currentMedia: string | undefined;
		const tracks = remote.tracks();
		scope.cleanup(() => {
			tracks.close();
			route.close();
		});

		const forward = (name: string, producer: Net.Track.Producer) => {
			scope.run((child) => {
				child.spawn(() => this.#forwardTrack(child, name, remote.track(name), producer));
			});
		};
		const ensure = async (name: string, info?: Net.Track.Info): Promise<void> => {
			if (producers.has(name)) return;
			const resolved = info ?? (await remote.track(name).info());
			if (this.#closed || scope.abort.aborted) return;
			const producer = route.broadcast.createTrack(name, resolved);
			if (!producer) return;
			producers.set(name, producer);
			forward(name, producer);
		};

		try {
			for await (const event of tracks) {
				if (scope.abort.aborted || this.#closed) return;
				if (event.kind === "added" && event.type === "track") await ensure(event.name, event.info);
				if (
					event.kind === "added" &&
					event.type === "track" &&
					!CONTROL_TRACKS.has(event.name) &&
					event.name !== "catalog.json"
				) {
					currentMedia = event.name;
					this.#finished.set(false);
				}
				if (event.kind === "finished" && event.type === "track" && event.name === currentMedia)
					this.#finished.set(true);
				// Wait until all initial tracks are mirrored before making the local route visible. This
				// prevents the player from racing a later catalog event and losing a control track.
				if (event.kind === "synced") route.announce();
			}
		} finally {
			tracks.close();
			route.close();
		}
	}

	async #forwardTrack(
		scope: Effect,
		name: string,
		source: Net.Track.Consumer,
		target: Net.Track.Producer,
	): Promise<void> {
		const subscriber = source.subscribe({ ranges: [{ order: "ascending" }] }).ordered();
		try {
			for (;;) {
				if (scope.abort.aborted || this.#closed) return;
				const group = await subscriber.nextGroup();
				if (!group) {
					target.finish();
					return;
				}
				let output: Net.Group.Producer | undefined;
				try {
					for (;;) {
						const frame = await group.readFrame();
						if (!frame) break;
						if (!CONTROL_TRACKS.has(name)) {
							await this.#waitIfPaused();
							if (scope.abort.aborted || this.#closed) return;
						}
						if (output) output.writeFrame(frame);
						else output = target.appendGroup(frame);
					}
					if (output) {
						if (group.end === undefined) output.finish();
						else output.finishAt(group.end);
					}
				} catch {
					// A failed group is a gap. Keep the track alive so a later group can resume it.
				}
				group.close();
			}
		} finally {
			subscriber.close();
		}
	}

	#waitIfPaused(): Promise<void> {
		if (!this.#paused) return Promise.resolve();
		return new Promise((resolve) => this.#waiters.add(resolve));
	}
}
