import { Net } from "@moq/publish";
import { type Effect, type Getter, Signal } from "@moq/signals";

/** Whether the demo's network-freeze control is safe to expose. */
export function freezeEnabled(replying: boolean, leadSeconds: number): boolean {
	return replying && leadSeconds >= 3;
}

/**
 * Mirrors a remote broadcast into a local origin. The pump can pause before committing a group,
 * leaving the remote subscriptions and the local player alive while already-buffered media drains.
 */
export class ReplyForwarder {
	readonly #effect: Effect;
	readonly #connection: Pick<Net.Connection, "origin">;
	readonly #name: Net.Path.Valid;
	readonly #origin = new Net.Origin.Producer();
	readonly #remaining = new Signal<number | undefined>(undefined);
	readonly #waiters = new Set<() => void>();
	#paused = false;
	#timer?: ReturnType<typeof setInterval>;
	#until = 0;
	#closed = false;
	#request?: Net.Origin.Requesting;
	#remote?: Net.Broadcast.Consumer;
	#route: Net.Origin.Route;

	readonly origin: Net.Origin.Reader = this.#origin.consume();
	readonly remaining: Getter<number | undefined> = this.#remaining;

	constructor(effect: Effect, connection: Pick<Net.Connection, "origin">, name: Net.Path.Valid) {
		this.#effect = effect;
		this.#connection = connection;
		this.#name = name;
		this.#route = this.#origin.route(name, { hidden: true });
		effect.cleanup(() => this.close());
		effect.spawn(() => this.#run());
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
		this.#request?.close();
		this.#remote?.close();
		this.#route.close();
		this.#origin.close();
	}

	async #run(): Promise<void> {
		const table = this.#connection.origin.peek();
		if (!table) return;
		this.#request = table.request(this.#name);
		let tracks: Net.Broadcast.Tracks | undefined;
		try {
			this.#remote = await this.#request.broadcast();
			tracks = this.#remote.tracks();
			for await (const event of tracks) {
				if (this.#effect.abort.aborted || this.#closed) return;
				if (event.kind === "added" && event.type === "track") {
					const producer = this.#route.broadcast.createTrack(event.name, event.info);
					const remote = this.#remote;
					if (producer && remote) this.#effect.spawn(() => this.#forwardTrack(remote.track(event.name), producer));
					if (event.name === "catalog.json") this.#route.announce();
				} else if (event.kind === "finished" && event.type === "track") {
					this.#route.broadcast.track(event.name);
				}
			}
		} catch {
			// The player owns reconnect handling. A failed mirror simply stops adding data and
			// leaves the call's underlying connection untouched.
		} finally {
			tracks?.close();
		}
	}

	async #forwardTrack(source: Net.Track.Consumer, target: Net.Track.Producer): Promise<void> {
		const subscriber = source.subscribe({ ranges: [{ order: "ascending" }] });
		try {
			for (;;) {
				if (this.#effect.abort.aborted || this.#closed) return;
				const group = await subscriber.recvGroup();
				if (!group) return;
				await this.#waitIfPaused();
				if (this.#effect.abort.aborted || this.#closed) return;
				const frames: Net.Group.Frame[] = [];
				for (;;) {
					const frame = await group.readFrame();
					if (!frame) break;
					frames.push(frame);
				}
				if (frames.length) {
					const output = target.appendGroup(frames[0]);
					for (const frame of frames.slice(1)) output.writeFrame(frame);
					if (group.end === undefined) output.finish();
					else output.finishAt(group.end);
				}
				group.close();
			}
		} finally {
			subscriber.close();
			target.close();
		}
	}

	#waitIfPaused(): Promise<void> {
		if (!this.#paused) return Promise.resolve();
		return new Promise((resolve) => this.#waiters.add(resolve));
	}
}
