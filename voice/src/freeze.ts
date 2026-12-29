import { Clock, Net } from "@moq/publish";
import { type Effect, type Getter, Signal } from "@moq/signals";
import * as Watch from "@moq/watch";

const CATALOG_TRACK = "catalog.json";
const CONTROL_TRACKS = new Set([CATALOG_TRACK, "transcript.json.z", "voice.json"]);

function catalogPatch(payload: Uint8Array): Record<string, unknown> | undefined {
	try {
		const catalog = JSON.parse(new TextDecoder().decode(payload));
		return catalog && typeof catalog === "object" && !Array.isArray(catalog) ? catalog : undefined;
	} catch {
		return undefined;
	}
}

function mergeCatalog(base: Record<string, unknown>, patch: Record<string, unknown>): Record<string, unknown> {
	const result = { ...base };
	for (const [key, value] of Object.entries(patch)) {
		if (value === null) delete result[key];
		else if (typeof value === "object" && !Array.isArray(value)) {
			const prior = result[key];
			result[key] = mergeCatalog(
				prior && typeof prior === "object" && !Array.isArray(prior) ? (prior as Record<string, unknown>) : {},
				value as Record<string, unknown>,
			);
		} else result[key] = value;
	}
	return result;
}

function catalogTrackNames(catalog: Record<string, unknown>): string[] {
	try {
		const root = catalog as {
			video?: { renditions?: Record<string, { track?: string }> };
			audio?: { renditions?: Record<string, { track?: string }> };
			text?: { renditions?: Record<string, { track?: string }> };
		};
		return [root.video?.renditions, root.audio?.renditions, root.text?.renditions].flatMap((section) =>
			Object.entries(section ?? {}).flatMap(([id, entry]) => (entry ? [entry.track ?? id] : [])),
		);
	} catch {
		return [];
	}
}

/** Whether the demo's network-freeze control is safe to expose. */
export function freezeEnabled(replying: boolean, leadSeconds: number, replyFinished = false): boolean {
	return replying && (leadSeconds >= 3 || (replyFinished && leadSeconds > 0));
}

/** A resilient local mirror of the agent broadcast used by the simulated network drop. */
export class ReplyForwarder {
	readonly #effect: Effect;
	readonly #connection: Pick<Net.Connection, "origin">;
	readonly #name: Net.Path.Valid;
	readonly #origin = new Net.Origin.Producer();
	readonly #remaining = new Signal<number | undefined>(undefined);
	readonly #finished = new Signal(false);
	readonly #waiters = new Set<() => void>();
	readonly #mediaSubscribers = new Set<() => void>();
	#paused = false;
	#generation = 0;
	#freezeDispose?: () => void;
	#closed = false;

	readonly origin: Net.Origin.Reader = this.#origin.consume();
	readonly remaining: Getter<number | undefined> = this.#remaining;
	readonly finished: Getter<boolean> = this.#finished;

	constructor(effect: Effect, connection: Pick<Net.Connection, "origin">, name: Net.Path.Valid) {
		this.#effect = effect;
		this.#connection = connection;
		this.#name = name;
		effect.cleanup(() => this.close());
		effect.run((scope) => {
			const table = scope.get(this.#connection.origin);
			if (!table) return;
			const following = table.follow(this.#name);
			scope.cleanup(() => following.close());
			scope.run((mirror) => {
				const remote = mirror.get(following.active);
				if (!remote) return;
				this.#finished.set(false);
				mirror.spawn(() => this.#mirror(mirror, remote));
			});
		});
	}

	freeze(durationMs = 3000): boolean {
		if (this.#closed || this.#paused || !Number.isFinite(durationMs) || durationMs <= 0) return false;
		const deadline = Clock.now().checkedAdd(Clock.Duration.millis(durationMs));
		if (!deadline) return false;
		this.#paused = true;
		this.#remaining.set(Math.ceil(durationMs / 1000));
		this.#freezeDispose = this.#effect.run((scope) => {
			scope.interval(() => {
				const left = Math.max(0, deadline.since(Clock.now()).asMillis());
				this.#remaining.set(left > 0 ? Math.ceil(left / 1000) : undefined);
			}, Clock.Duration.millis(100));
			scope.timer(() => this.resume(), Clock.Duration.millis(durationMs));
		});
		return true;
	}

	resume(dropMedia = false): void {
		if (!this.#paused) return;
		this.#paused = false;
		if (dropMedia) this.#generation++;
		if (dropMedia) {
			for (const drop of this.#mediaSubscribers) {
				try {
					drop();
				} catch {
					// A failed subscriber is already closed. Its forwarding loop cleans it up.
				}
			}
		}
		this.#remaining.set(undefined);
		this.#freezeDispose?.();
		this.#freezeDispose = undefined;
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
		const pending = new Set<string>();
		const pendingEnsures = new Map<string, Promise<void>>();
		const readdPending = new Set<string>();
		const fixed = new Set<string>();
		let announced = false;
		let catalog: Record<string, unknown> = {};
		scope.cleanup(() => {
			route.close();
			for (const producer of producers.values()) producer.close();
			producers.clear();
		});

		const cleanup = (name: string, producer?: Net.Track.Producer) => {
			if (producers.get(name) !== producer) return;
			producers.delete(name);
			fixed.delete(name);
			producer?.close();
			route.broadcast.removeTrack(name);
			if (readdPending.delete(name)) void ensure(name);
		};
		const forward = (name: string, producer: Net.Track.Producer) => {
			scope.run((child) =>
				child.spawn(() =>
					this.#forwardTrack(
						child,
						name,
						remote.track(name),
						producer,
						() => cleanup(name, producer),
						name === CATALOG_TRACK
							? async (frame, first) => {
									if (first) catalog = {};
									const patch = catalogPatch(frame.payload);
									if (!patch) return;
									catalog = mergeCatalog(catalog, patch);
									const names = catalogTrackNames(catalog);
									await Promise.all(names.map((track) => ensure(track)));
								}
							: undefined,
					),
				),
			);
		};
		const announceIfReady = () => {
			if (!announced && fixed.has(CATALOG_TRACK) && fixed.has("transcript.json.z") && fixed.has("voice.json")) {
				route.announce();
				announced = true;
			}
		};
		const ensure = (name: string, info?: Net.Track.Info): Promise<void> => {
			if (this.#closed || scope.abort.aborted || producers.has(name)) return Promise.resolve();
			const existing = pendingEnsures.get(name);
			if (existing) return existing;
			const task = Promise.resolve().then(async () => {
				try {
					const resolved = info ?? (await remote.track(name).info({ signal: scope.abort }));
					if (this.#closed || scope.abort.aborted || producers.has(name)) return;
					const producer = route.broadcast.createTrack(name, resolved);
					if (!producer) return;
					producers.set(name, producer);
					if (CONTROL_TRACKS.has(name)) fixed.add(name);
					if (!CONTROL_TRACKS.has(name)) this.#finished.set(false);
					forward(name, producer);
					announceIfReady();
				} catch {
					// A missing fixed/on-demand track is retried by the listing or catalog watcher.
				} finally {
					pending.delete(name);
					pendingEnsures.delete(name);
				}
			});
			pending.add(name);
			pendingEnsures.set(name, task);
			return task;
		};

		// These protocol tracks do not depend on a moq-lite-07 listing.
		for (const name of [CATALOG_TRACK, "transcript.json.z", "voice.json"]) void ensure(name);
		// Catalog entries are authoritative for on-demand media names.
		scope.spawn(async () => {
			try {
				for await (const { value: catalog } of Watch.Hang.Catalog.watch(remote)) {
					const names = [catalog.video?.renditions, catalog.audio?.renditions, catalog.text?.renditions].flatMap(
						(section) => Object.entries(section ?? {}).map(([id, entry]) => entry.track ?? id),
					);
					await Promise.all(names.map((name) => ensure(name)));
				}
			} catch {
				// The ordinary catalog forwarder remains authoritative if parsing is unavailable.
			}
		});

		try {
			const tracks = remote.tracks();
			try {
				for await (const event of tracks) {
					if (scope.abort.aborted || this.#closed) return;
					if (event.kind === "added" && event.type === "track") {
						if (producers.has(event.name) && readdPending.has(event.name)) readdPending.delete(event.name);
						else await ensure(event.name, event.info);
					}
					if ((event.kind === "removed" || event.kind === "finished") && event.type === "track") {
						readdPending.add(event.name);
						if (event.kind === "removed") cleanup(event.name, producers.get(event.name));
						if (event.kind === "finished" && !CONTROL_TRACKS.has(event.name)) this.#finished.set(true);
					}
				}
			} catch {
				// moq-transport and older relays reject listings. Fixed/catalog discovery continues.
			} finally {
				tracks.close();
			}
		} catch {
			// Listing is optional by design.
		}
	}

	async #forwardTrack(
		scope: Effect,
		name: string,
		source: Net.Track.Consumer,
		target: Net.Track.Producer,
		onEnd: () => void,
		beforeFrame?: (frame: Net.Group.Frame, first: boolean) => Promise<void>,
	): Promise<void> {
		const subscriber = source.subscribe({ ranges: [{ order: "ascending" }] }).ordered();
		let generation = this.#generation;
		const dropQueued = () => {
			try {
				for (;;) {
					const queued = subscriber.tryNextGroup();
					if (!queued) return;
					queued.close();
				}
			} catch {
				return;
			}
		};
		if (!CONTROL_TRACKS.has(name)) {
			this.#mediaSubscribers.add(dropQueued);
			scope.cleanup(() => this.#mediaSubscribers.delete(dropQueued));
		}
		try {
			for (;;) {
				if (scope.abort.aborted || this.#closed) return;
				const pausedAtRead = this.#paused;
				let group: Net.Group.Consumer | undefined;
				try {
					group = await subscriber.nextGroup();
				} catch {
					try {
						target.close();
					} catch {
						/* already closed */
					}
					onEnd();
					return;
				}
				if (!pausedAtRead) generation = this.#generation;
				if (!group) {
					try {
						target.finish();
					} catch {
						// A listing removal or finish may have already closed this target.
					}
					if (!CONTROL_TRACKS.has(name)) this.#finished.set(true);
					onEnd();
					return;
				}
				let output: Net.Group.Producer | undefined;
				let outputClosed = false;
				const groupGeneration = pausedAtRead ? generation : this.#generation;
				try {
					let firstFrame = true;
					for (;;) {
						const frame = await group.readFrame();
						if (!frame) break;
						await beforeFrame?.(frame, firstFrame);
						firstFrame = false;
						if (!CONTROL_TRACKS.has(name)) {
							await this.#waitIfPaused(scope);
							if (groupGeneration !== this.#generation) {
								try {
									output?.abort();
									outputClosed = true;
								} catch {
									/* already closed */
								}
								break;
							}
							if (scope.abort.aborted || this.#closed) return;
						}
						if (output) output.writeFrame(frame);
						else output = target.appendGroup(frame);
					}
					if (output) {
						group.end === undefined ? output.finish() : output.finishAt(group.end);
						outputClosed = true;
					}
				} catch {
					try {
						output?.abort();
						outputClosed = true;
					} catch {
						// It may already be closed by the target lifecycle.
					}
					if (scope.abort.aborted || this.#closed) return;
				} finally {
					if (output && !outputClosed) {
						try {
							output.abort();
						} catch {
							/* already closed */
						}
					}
					group.close();
				}
			}
		} finally {
			subscriber.close();
		}
	}

	#waitIfPaused(scope: Effect): Promise<void> {
		if (!this.#paused) return Promise.resolve();
		return new Promise((resolve) => {
			const wake = () => {
				this.#waiters.delete(wake);
				resolve();
			};
			this.#waiters.add(wake);
			scope.cleanup(wake);
		});
	}
}
