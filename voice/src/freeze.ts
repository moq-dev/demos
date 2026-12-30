import { Clock, Net } from "@moq/publish";
import { type Effect, type Getter, Signal } from "@moq/signals";

const CATALOG_TRACK = "catalog.json";
const CONTROL_TRACKS = new Set([CATALOG_TRACK, "transcript.json.z", "voice.json"]);
// How long a track that has not answered may hold back the ones that have.
const TRACK_GRACE = Clock.Duration.secs(1);
const RETRY_MS = 100;
const RETRY_MAX_MS = 5_000;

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
	readonly #waiters = new Set<(drop: boolean) => void>();
	readonly #mediaSubscribers = new Set<() => void>();
	// The newest reply track. An older one ending late says nothing about it.
	#reply?: Net.Track.Producer;
	#paused = false;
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
		for (const wake of this.#waiters) wake(dropMedia);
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
		const pendingEnsures = new Map<string, Promise<void>>();
		const ended = new Set<string>();
		const readdPending = new Set<string>();
		const fixed = new Set<string>();
		// Tracks that ended cleanly. The broadcast still serves them, so the catalog must not mirror them again.
		const done = new Set<string>();
		let announced = false;
		let catalog: Record<string, unknown> = {};
		scope.cleanup(() => {
			route.close();
			for (const producer of producers.values()) producer.close();
			producers.clear();
		});

		const grace = () => Clock.sleep(TRACK_GRACE, { signal: scope.abort }).catch(() => {});

		const cleanup = (name: string, producer: Net.Track.Producer, clean: boolean) => {
			if (producers.get(name) !== producer) return;
			producers.delete(name);
			ended.delete(name);
			producer.close();
			// A short reply can end before the player subscribes, so leave a finished track to its cache.
			if (clean) done.add(name);
			else {
				fixed.delete(name);
				route.broadcast.removeTrack(name);
			}
			if (readdPending.delete(name)) {
				done.delete(name);
				void ensure(name);
			}
		};
		const forward = (name: string, producer: Net.Track.Producer) => {
			scope.run((child) =>
				child.spawn(() =>
					this.#forwardTrack(
						child,
						name,
						remote.track(name),
						producer,
						(clean) => cleanup(name, producer, clean),
						name === CATALOG_TRACK
							? async (frame, first) => {
									if (first) catalog = {};
									const patch = catalogPatch(frame.payload);
									if (!patch) return;
									catalog = mergeCatalog(catalog, patch);
									const names = catalogTrackNames(catalog);
									// Without a listing, a name that left the catalog and came back is a new track.
									for (const track of done) if (!names.includes(track)) done.delete(track);
									const ready = Promise.all(names.filter((track) => !done.has(track)).map((track) => ensure(track)));
									await Promise.race([ready, grace()]);
								}
							: undefined,
					),
				),
			);
		};
		const announce = () => {
			if (announced || !fixed.has(CATALOG_TRACK)) return;
			route.announce();
			announced = true;
		};
		// Give the other control tracks a moment, but a call needs only the catalog. Readers retry a later one.
		const announceIfReady = (name: string) => {
			if (fixed.size === CONTROL_TRACKS.size) announce();
			else if (name === CATALOG_TRACK) scope.timer(announce, TRACK_GRACE);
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
					else {
						this.#reply = producer;
						this.#finished.set(false);
					}
					forward(name, producer);
					if (CONTROL_TRACKS.has(name)) announceIfReady(name);
				} catch {
					// A control track is retried below, and media by the next listing or catalog update.
				} finally {
					pendingEnsures.delete(name);
				}
			});
			pendingEnsures.set(name, task);
			return task;
		};

		// These protocol tracks do not depend on a moq-lite-07 listing. Catalog updates name the media.
		for (const name of CONTROL_TRACKS) {
			scope.spawn(async () => {
				for (let backoff = RETRY_MS; ; backoff = Math.min(backoff * 2, RETRY_MAX_MS)) {
					await ensure(name);
					if (producers.has(name) || done.has(name)) return;
					try {
						await Clock.sleep(Clock.Duration.millis(backoff), { signal: scope.abort });
					} catch {
						return;
					}
				}
			});
		}

		try {
			const tracks = remote.tracks();
			// An effect waits for its tasks before it reruns, so end this read with the scope.
			scope.cleanup(() => tracks.close());
			try {
				for await (const event of tracks) {
					if (scope.abort.aborted || this.#closed) return;
					if (event.kind === "added" && event.type === "track") {
						if (producers.has(event.name)) {
							// The first listing can trail the catalog. Only an ended track is being replaced.
							if (ended.has(event.name)) readdPending.add(event.name);
						} else {
							done.delete(event.name);
							await ensure(event.name, event.info);
						}
					}
					if (event.kind === "removed" && event.type === "track") {
						const producer = producers.get(event.name);
						if (producer) cleanup(event.name, producer, false);
					}
					if (event.kind === "finished" && event.type === "track" && producers.has(event.name)) ended.add(event.name);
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
		onEnd: (clean: boolean) => void,
		beforeFrame?: (frame: Net.Group.Frame, first: boolean) => Promise<void>,
	): Promise<void> {
		const subscriber = source.subscribe({ ranges: [{ order: "ascending" }] }).ordered();
		let group: Net.Group.Consumer | undefined;
		scope.cleanup(() => {
			group?.close();
			subscriber.close();
		});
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
				group = undefined;
				try {
					group = await subscriber.nextGroup();
				} catch {
					try {
						target.close();
					} catch {
						/* already closed */
					}
					onEnd(false);
					return;
				}
				if (!group) {
					try {
						target.finish();
					} catch {
						// A listing removal or finish may have already closed this target.
					}
					if (target === this.#reply) this.#finished.set(true);
					onEnd(true);
					return;
				}
				let output: Net.Group.Producer | undefined;
				let outputClosed = false;
				try {
					let firstFrame = true;
					for (;;) {
						const frame = await group.readFrame();
						if (!frame) break;
						await beforeFrame?.(frame, firstFrame);
						firstFrame = false;
						if (!CONTROL_TRACKS.has(name)) {
							if (await this.#waitIfPaused(scope)) {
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

	#waitIfPaused(scope: Effect): Promise<boolean> {
		if (!this.#paused) return Promise.resolve(false);
		return new Promise((resolve) => {
			const wake = (drop: boolean) => {
				this.#waiters.delete(wake);
				resolve(drop);
			};
			this.#waiters.add(wake);
			scope.cleanup(() => wake(false));
		});
	}
}
