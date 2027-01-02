/** One voice agent and its calls. The host owns the status connection and the bot-check UI. */
import { type BorrowedConnection, borrow } from "@moq/demo-ui";
import type { MediaStats } from "@moq/demo-ui/stats";
import * as Json from "@moq/json";
import * as Publish from "@moq/publish";
import { Clock, MediaClock, Net } from "@moq/publish";
import { Derived, Effect, type Getter, type GetterInit, getter, Signal } from "@moq/signals";
import * as Watch from "@moq/watch";
import { type AgentRecord, CallLog, pruneTimeline, Timeline } from "./call.ts";
import { ReplyForwarder } from "./freeze.ts";
import * as Voice from "./lib.ts";

// An RTVI message as it travels on a transcript track. A reconnect on either side replays the
// whole log, so each side numbers its records (`seq`, per publisher `epoch`) and the reader drops
// what it has already seen.
type Message = {
	label: string;
	type: string;
	id?: string;
	data?: Record<string, unknown>;
	seq?: number;
	epoch?: string;
};

// Snapshot published on the status broadcast.
export type AgentStatus = Voice.AgentStatus;

// The agent subscribes to this fixed-name track on our broadcast and publishes its own beside
// its audio. Neither is in the catalog.
const RTVI_TRACK = Voice.RTVI_TRACK;
// The agent's own measurements of the call, a window of records.
const TIMELINE_TRACK = Voice.TIMELINE_TRACK;
const RTVI_VERSION = Voice.RTVI_VERSION;

// How long to wait for POST /voice/token to mint a one-call ticket before failing out of "minting".
const TOKEN_TIMEOUT_MS = 10_000;
// How long to wait for the worker to announce our reply broadcast after we start publishing.
const PICKUP_TIMEOUT_MS = 20_000;
// A hangup this close to the limit is the limit: the agent stops at its own start time, which
// lands slightly before our pickup.
const LIMIT_SLACK_SECS = 15;
// How long a live call waits for the agent's broadcast to come back before calling it dropped:
// long enough to ride out a relay reconnect, short of leaving a dead call looking live.
const RECONNECT_GRACE_MS = 5_000;
// How soon to read the status again after a read fails, doubling up to the max.
const STATUS_RETRY_MS = 1_000;
const STATUS_RETRY_MAX_MS = 30_000;
// Bounded deduplication window for bot-output segment IDs: covers a full 5-minute call while
// preventing a runaway or hostile peer from growing memory without bound.
const MAX_SEGMENTS = 256;
// Keep remembered timeline keys at least one MoQ window group behind live `records.offset` so a
// reconnect replaying the open group's header never mistakes an older index for a producer restart.
const TIMELINE_REPLAY_SLACK = 1024;
// Keep the visual scale in line with the watcher's maximum lookahead.
export const BUFFER_LEAD_WINDOW_SECS = 30;

export type Outcome =
	| "unavailable"
	| "challenge"
	| "rate_limited"
	| "offline"
	| "busy"
	| "daily_budget"
	| "unsupported"
	| "microphone"
	| "no_microphone"
	| "no_pickup"
	| "dropped"
	| "time_up";

// Opus falls back to a WASM polyfill and the relay to WebSocket, so the hard requirements are a
// secure context, capture, and an audio worklet.
function supported(): boolean {
	return (
		globalThis.isSecureContext &&
		typeof navigator.mediaDevices?.getUserMedia === "function" &&
		typeof AudioWorkletNode !== "undefined" &&
		typeof WebAssembly !== "undefined"
	);
}

function microphoneError(error?: unknown): Outcome {
	const name = error instanceof Error || error instanceof DOMException ? error.name : "";
	return name === "NotFoundError" || name === "OverconstrainedError" ? "no_microphone" : "microphone";
}

// Fast-fail before Turnstile when the browser already knows microphone permission is denied.
// `navigator.permissions.query({ name: "microphone" })` is absent or throws in some browsers;
// never block a call when it is unavailable.
async function microphoneDenied(query: Permissions["query"]): Promise<boolean> {
	try {
		const status = await query.call(navigator.permissions, { name: "microphone" as PermissionName });
		return status?.state === "denied";
	} catch {
		return false;
	}
}

// Wait for a newly created Microphone to become live or end before running the bot check,
// so a refused prompt costs no Turnstile token and one call opens the microphone once.
async function waitForMicrophone(call: Effect, microphone: Publish.Source.Microphone): Promise<Outcome | undefined> {
	while (!call.abort.aborted) {
		const state = microphone.out.state.peek();
		if (state.kind === "live") return undefined;
		if (state.kind === "ended") return microphoneError(state.reason === "error" ? state.error : undefined);
		await call.race([microphone.out.state.changed()]);
	}
	return undefined;
}

function refusal(body: unknown): Outcome {
	const error = Voice.parseRefusal(body);
	return error === "challenge" || error === "rate_limited" ? error : "unavailable";
}

// Why the agent can't take a call right now, if it can't.
function unavailable(state: AgentStatus | undefined): Outcome | undefined {
	if (!state) return "offline";
	if (state.budget_exhausted) return "daily_budget";
	if (state.busy) return "busy";
	return undefined;
}

/** A run of speech. The recognizer can still revise the interim suffix. */
export type Turn = { who: "you" | "ai"; text: string; interim: string };

export type VoiceState = "idle" | "checking" | "challenge" | "minting" | "dialing" | "live";

export interface VoiceSessionProps {
	/** Borrowed for capacity and the relay project. Calls dial their own connection. */
	connection: Pick<Net.Connection, "origin" | "status"> & { readonly url: Getter<URL | undefined> };
	/** Resolve with a Turnstile token. Remove the widget on abort, including after success. */
	challenge: GetterInit<((signal: AbortSignal) => Promise<string>) | undefined>;
	/** Defaults to /voice/token. */
	tokenUrl?: GetterInit<string | undefined>;
	/** Optionally route playback through a local origin. Its lifetime is the call's. */
	replyOrigin?: (
		effect: Effect,
		connection: Net.Connection,
		name: Net.Path.Valid,
	) => NonNullable<Watch.PlayerProps["origin"]>;
}

/** Subscribe to a track once it exists, since the local mirror adds one that answers slowly after it announces. */
async function subscribeWhenReady(effect: Effect, broadcast: Watch.Net.Broadcast.Consumer, name: string) {
	for (let backoff = 100; !effect.abort.aborted; backoff = Math.min(backoff * 2, 5_000)) {
		const track = broadcast.track(name);
		try {
			await track.info({ signal: effect.abort });
			if (!effect.abort.aborted) return track.subscribe();
		} catch {
			await Clock.sleep(Clock.Duration.millis(backoff), { signal: effect.abort }).catch(() => {});
		}
	}
	return undefined;
}

let sessionReplyingReader: (session: VoiceSession) => Getter<boolean>;

/** Internal: whether reply audio is actively playing (not stalled), for lip-sync parking. */
export function sessionReplying(session: VoiceSession): Getter<boolean> {
	return sessionReplyingReader(session);
}

/** Follow the agent's capacity immediately. Only start() requests microphone access. */
export class VoiceSession {
	readonly #props: VoiceSessionProps;
	readonly #effects = new Effect();
	#call?: Effect;
	readonly #callConnection = new Signal<BorrowedConnection | undefined>(undefined);
	/** Call diagnostics use the media link, which owns a separate one-call token. */
	readonly callConnection: Getter<BorrowedConnection | undefined> = new Derived([this.#callConnection], (link) => link);
	#media?: () => MediaStats;

	/** Snapshot counters on demand, without retaining the call after hangup. */
	mediaStats(): MediaStats {
		return this.#media?.() ?? {};
	}

	readonly #agent = new Signal<AgentStatus | undefined>(undefined);
	readonly #state = new Signal<VoiceState>("idle");
	readonly #outcome = new Signal<Outcome | undefined>(undefined);
	readonly #transcript = new Signal<Turn[]>([]);
	readonly #voice = new Signal<AudioNode | undefined>(undefined);
	readonly #replying = new Signal(false);
	readonly #log = new Signal<CallLog | undefined>(undefined);
	readonly #remaining = new Signal<number | undefined>(undefined);
	readonly #freezeRemaining = new Signal<number | undefined>(undefined);
	readonly #freezeAvailable = new Signal(false);
	#forwarder?: ReplyForwarder;

	readonly agent: Getter<AgentStatus | undefined> = this.#agent;
	readonly state: Getter<VoiceState> = this.#state;
	readonly outcome: Getter<Outcome | undefined> = this.#outcome;
	readonly transcript: Getter<readonly Turn[]> = this.#transcript;
	/** Decoded agent audio before volume, for lip sync. */
	readonly voice: Getter<AudioNode | undefined> = this.#voice;
	/** The current call's measurements, retained after hangup. */
	readonly log: Getter<CallLog | undefined> = this.#log;
	/** Seconds left while live. */
	readonly remaining: Getter<number | undefined> = this.#remaining;
	readonly freezeRemaining: Getter<number | undefined> = this.#freezeRemaining;
	readonly freezeAvailable: Getter<boolean> = this.#freezeAvailable;
	readonly configured: Getter<boolean>;
	readonly connected: Getter<boolean>;
	readonly #challenge: Getter<((signal: AbortSignal) => Promise<string>) | undefined>;

	static {
		sessionReplyingReader = (session) => session.#replying;
	}

	constructor(props: VoiceSessionProps) {
		this.#props = props;
		this.#challenge = getter(props.challenge);
		this.configured = new Derived([props.connection.url, this.#challenge], (url, challenge) => {
			if (!url || !challenge) return false;
			try {
				Voice.parseRelayProject(url);
				return true;
			} catch {
				return false;
			}
		});
		this.connected = new Derived([props.connection.status], (status) => status === "connected");
		const status = new Watch.Broadcast({
			origin: props.connection.origin,
			name: Net.Path.from(Voice.STATUS),
			catalogFormat: "manual",
		});
		this.#effects.cleanup(() => status.close());
		this.#effects.run((effect) => {
			const active = effect.get(status.out.active);
			if (!active) return;
			effect.cleanup(() => this.#agent.set(undefined));
			// A read can fail or reach clean EOF while the broadcast is still up. Clear stale capacity
			// and retry with backoff until the broadcast goes away.
			let consumer: Json.Snapshot.Consumer<unknown> | undefined;
			effect.cleanup(() => consumer?.close());
			effect.spawn(async () => {
				for (let backoff = STATUS_RETRY_MS; ; backoff = Math.min(backoff * 2, STATUS_RETRY_MAX_MS)) {
					consumer = new Json.Snapshot.Consumer({ track: active.track("status") });
					try {
						for (;;) {
							const next = await consumer.latest();
							if (effect.abort.aborted) return;
							if (!next) {
								this.#agent.set(undefined);
								break;
							}
							this.#agent.set(Voice.parseAgentStatus(next.value));
							backoff = STATUS_RETRY_MS;
						}
					} catch {
						if (effect.abort.aborted) return;
						this.#agent.set(undefined);
					} finally {
						consumer.close();
					}
					try {
						await Clock.sleep(Clock.Duration.millis(backoff), { signal: effect.abort });
					} catch {
						return;
					}
				}
			});
		});
	}

	/** Request the microphone, solve the challenge, then mint and dial a one-call ticket. */
	async start(): Promise<void> {
		if (this.#call || this.#effects.abort.aborted) return;
		const relay = this.#props.connection.url.peek();
		const challenge = this.#challenge.peek();
		this.#transcript.set([]);
		this.#log.set(undefined);
		this.#outcome.set(undefined);
		const busy = unavailable(this.agent.peek());
		if (busy) return this.#finish(busy);
		if (!relay || !challenge) return this.#finish("unavailable");
		let project: string;
		try {
			project = Voice.parseRelayProject(relay);
		} catch {
			return this.#finish("unavailable");
		}
		if (!supported()) return this.#finish("unsupported");

		const call = new Effect();
		this.#call = call;
		this.#state.set("checking");
		const query = navigator.permissions?.query;
		if (typeof query === "function") {
			const denied = await call.race([microphoneDenied(query)]);
			if (call.abort.aborted) return;
			if (denied) return this.#finish("microphone");
		}

		const microphone = new Publish.Source.Microphone();
		call.cleanup(() => microphone.close());
		const mic = await waitForMicrophone(call, microphone);
		if (call.abort.aborted) return;
		if (mic) return this.#finish(mic);

		// End the call immediately if the live microphone fails or is revoked during challenge,
		// minting, dialing, or live playback.
		call.run((effect) => {
			const state = effect.get(microphone.out.state);
			if (state.kind === "ended")
				return this.#finish(microphoneError(state.reason === "error" ? state.error : undefined));
		});

		this.#state.set("challenge");
		const widget = new AbortController();
		call.cleanup(() => widget.abort());
		let token: string;
		try {
			token = await challenge(widget.signal);
		} catch {
			if (!call.abort.aborted) this.#finish("challenge");
			return;
		} finally {
			widget.abort();
		}
		if (call.abort.aborted) return;
		this.#state.set("minting");
		const done = new AbortController();
		try {
			const signal = Clock.timeoutSignal(Clock.Duration.millis(TOKEN_TIMEOUT_MS), {
				signal: AbortSignal.any([call.abort, done.signal]),
			});
			const res = await fetch(getter(this.#props.tokenUrl).peek() ?? "/voice/token", {
				method: "POST",
				headers: { "Content-Type": "application/json" },
				body: JSON.stringify({ challenge: token }),
				signal,
			});
			const body: unknown = await res.json().catch(() => undefined);
			if (call.abort.aborted) return;
			if (signal.aborted) throw signal.reason;
			if (!res.ok) return this.#finish(refusal(body));
			const ticket = Voice.parseTicket(body, project);
			const latest = this.agent.peek();
			const reason = unavailable(latest);
			if (reason || !latest) return this.#finish(reason);
			const url = Voice.callRelayUrl(relay, ticket);
			this.#dial(call, url, ticket.id, latest.max_duration_secs, microphone);
		} catch (error) {
			if (call.abort.aborted) return;
			console.error("voice: could not start call", error);
			this.#finish("unavailable");
		} finally {
			done.abort();
		}
	}

	/** Hang up or cancel an in-progress attempt. The session may be started again. */
	stop(): void {
		this.#forwarder?.resume(true);
		if (this.#call) this.#finish();
	}

	/** Pause forwarding while already-buffered reply audio continues playing. */
	freeze(durationMs = 3000): boolean {
		return this.#forwarder?.freeze(durationMs) ?? false;
	}

	/** Hang up and stop following capacity. Never closes the borrowed connection. */
	close(): void {
		this.stop();
		this.#effects.close();
	}

	#finish(outcome?: Outcome) {
		this.#forwarder?.resume(true);
		this.#call?.close();
		this.#call = undefined;
		this.#remaining.set(undefined);
		this.#outcome.set(outcome);
		this.#state.set("idle");
	}

	#dial(call: Effect, url: URL, id: Voice.SessionId, limit: number, microphone: Publish.Source.Microphone) {
		this.#state.set("dialing");
		const log = new CallLog();
		this.#log.set(log);
		call.cleanup(() => this.#replying.set(false));
		// Keep the per-call connection pooled (no private options): closing the handle returns the UI
		// to idle immediately without blocking a fresh call (whose unique ?jwt= token gets its own pool
		// entry), while @moq/net's 2 s pool linger plus 1 s session drain flush session-ending and
		// route withdrawal over the wire.
		const connection = new Net.Connection({ url });
		call.cleanup(() => connection.close());
		const link = borrow(connection);
		// Keep the one-call JWT out of diagnostics.
		const address = new Derived([link.url], (url) => {
			if (url) url.search = "";
			return url;
		});
		this.#callConnection.set(Object.freeze({ ...link, url: address }));
		call.cleanup(() => {
			this.#callConnection.set(undefined);
			this.#media = undefined;
		});
		const { announced, encoder } = this.#publish(call, connection, id, microphone);
		const cancelPickup = call.run((effect) => {
			// Only a terminal error ends pickup. The relay can still redial after a transient failure.
			if (effect.get(connection.error)) return this.#finish("unavailable");
			effect.timer(() => {
				// Without a catalog (e.g. a failed capture worklet), the agent never saw the call.
				this.#finish(announced.peek() ? (unavailable(this.agent.peek()) ?? "no_pickup") : "unavailable");
			}, Clock.Duration.millis(PICKUP_TIMEOUT_MS));
		});

		const name = Net.Path.from(Voice.agent(id));
		const forwarder = this.#props.replyOrigin ? undefined : new ReplyForwarder(call, connection, name);
		this.#forwarder = forwarder;
		this.#freezeAvailable.set(!!forwarder);
		if (forwarder) {
			call.watch(forwarder.remaining, (remaining) => this.#freezeRemaining.set(remaining));
			call.watch(forwarder.finished, (finished) => {
				log.replyFinished = finished;
			});
			call.cleanup(() => {
				this.#forwarder = undefined;
				this.#freezeAvailable.set(false);
				this.#freezeRemaining.set(undefined);
			});
		}
		const playbackOrigin = this.#props.replyOrigin
			? this.#props.replyOrigin(call, connection, name)
			: (() => {
					if (!forwarder) throw new Error("reply forwarding unavailable");
					return forwarder.origin;
				})();
		const player = new Watch.Player({
			origin: playbackOrigin,
			name,
			audio: { volume: 1 },
			delay: Clock.Duration.millis(100),
			// The agent sends its reply up to ~25s ahead of real time.
			lookahead: Clock.Duration.secs(BUFFER_LEAD_WINDOW_SECS),
		});
		call.cleanup(() => player.close());
		const audio = player.audio.out;
		this.#media = () => ({
			audio: audio.stats.peek(),
			sentAudioBytes: encoder.out.stats.peek().bytes,
			jitter: audio.jitter?.peek(),
			delay: player.sync.out.delay.peek(),
			extra: { "Buffer ahead": `${log.bufferLead.toFixed(2)} s` },
		});
		call.run((effect) => effect.set(this.#voice, effect.get(audio.root)));
		call.watch(audio.timestamp, (time) => log.playhead(time?.asMillis()));
		call.watch(audio.buffered, (ranges) =>
			log.buffer(ranges.map(({ start, end }) => ({ start: start.asMillis(), end: end.asMillis() }))),
		);
		call.watch(audio.stalled, (stalled) => {
			this.#replying.set(!stalled);
			log.replying(!stalled, MediaClock.now().asMillis());
		});
		call.watch(audio.stats, (stats) => {
			if (stats) log.audioStats(stats);
		});
		this.#listen(call, player, log, limit, cancelPickup);
	}

	#publish(call: Effect, connection: Net.Connection, id: Voice.SessionId, microphone: Publish.Source.Microphone) {
		const source = call.computed((effect) => effect.get(microphone.out.source)?.audio);
		const capture = new Publish.Audio.Capture({ source });
		call.cleanup(() => capture.close());
		// As with the publisher element, the first announcement should already list audio.
		const announce = new Signal(false);
		const broadcast = new Publish.Broadcast({
			origin: connection.origin,
			name: Net.Path.from(Voice.caller(id)),
			announce,
		});
		call.cleanup(() => broadcast.close());
		const encoder = new Publish.Audio.Encoder("audio", { broadcast, capture, bandwidth: connection.allocator });
		call.cleanup(() => encoder.close());
		call.run((effect) => {
			if (effect.get(encoder.out.error)) return this.#finish("unavailable");
			if (effect.get(encoder.out.catalog)) announce.set(true);
		});

		// There are only two outgoing messages. Replay the same first record on reconnect.
		const epoch = Array.from(crypto.getRandomValues(new Uint8Array(8)), (b) => b.toString(16).padStart(2, "0")).join(
			"",
		);
		const ready: Message = {
			epoch,
			seq: 0,
			label: "rtvi-ai",
			type: "client-ready",
			id: crypto.randomUUID(),
			data: { version: RTVI_VERSION, about: { library: "moq.dev" } },
		};
		call.run((effect) => {
			const active = effect.get(broadcast.out.active);
			if (!active) return;
			// The entire call log shares one stream. A microphone group waiting for stream credit
			// could otherwise preempt it before we ever write session-ending.
			const track = active.createTrack(RTVI_TRACK, {
				compression: "deflate",
				priority: Publish.Hang.Catalog.PRIORITY.catalog,
			});
			if (!track) throw new Error(`the track ${RTVI_TRACK} already exists`);
			const producer = new Json.Stream.Producer<Message>({ track });
			const at = Net.Time.Timestamp.unscaled(0n);
			// Effects unwind in reverse registration order. Finish the log synchronously before releasing
			// its broadcast and finally the call's connection: Broadcast.Producer.close() keeps finished
			// tracks readable while the pooled connection lingers and drains. Under WAN loss past that
			// transport drain bound, broadcast withdrawal is the authoritative hangup signal.
			effect.cleanup(() => {
				try {
					if (call.abort.aborted)
						producer.append({ epoch, seq: 1, label: "moq-transport", type: "session-ending" }, at);
					producer.finish();
				} finally {
					producer.close();
				}
			});
			producer.append(ready, at);
		});
		return { announced: announce, encoder };
	}

	#listen(call: Effect, player: Watch.Player, log: CallLog, limit: number, cancelPickup: () => void) {
		let liveAt: Clock.Instant | undefined;
		let previousActive: Watch.Net.Broadcast.Consumer | undefined;
		const hangup = () => {
			const elapsed = liveAt === undefined ? 0 : Clock.now().since(liveAt).asSecs();
			this.#finish(liveAt !== undefined && elapsed >= limit - LIMIT_SLACK_SECS ? "time_up" : "dropped");
		};

		// Keep both tracks' replay cursors across reconnections.
		let epoch: string | undefined;
		let seq = -1;
		const segments = new Set<string | number>();
		const timeline = new Timeline();
		call.run((effect) => {
			const active = effect.get(player.broadcast.out.active);
			if (active && active !== previousActive) {
				previousActive = active;
				log.replyFinished = false;
			}
			if (!active) {
				if (liveAt !== undefined) effect.timer(hangup, Clock.Duration.millis(RECONNECT_GRACE_MS));
				return;
			}
			if (liveAt === undefined) {
				cancelPickup();
				const start = Clock.now();
				liveAt = start;
				this.#state.set("live");
				this.#remaining.set(limit);
				call.timer(() => this.#finish("time_up"), Clock.Duration.secs(limit));
				call.interval(() => {
					this.#remaining.set(Math.max(0, Math.ceil(limit - Clock.now().since(start).asSecs())));
				}, Clock.Duration.secs(1));
			}
			effect.spawn(async () => {
				let records: Json.Window.Consumer<AgentRecord> | undefined;
				try {
					const track = await subscribeWhenReady(effect, active, TIMELINE_TRACK);
					if (!track) return;
					records = new Json.Window.Consumer<AgentRecord>({ track });
					effect.cleanup(() => records?.close());
					for await (const { value } of records) {
						if (effect.abort.aborted) return;
						if (records.offset > TIMELINE_REPLAY_SLACK) pruneTimeline(timeline, records.offset - TIMELINE_REPLAY_SLACK);
						if (!value || typeof value !== "object" || !("push" in value)) continue;
						const record = value.push?.value;
						if (!record || typeof record !== "object" || Array.isArray(record)) continue;
						if (timeline.accept(value.push.index, record)) log.agent(record);
					}
				} catch {
					// Measurements are optional. A broken timeline must not interrupt audio or control.
					if (!effect.abort.aborted) console.warn("voice: timeline stream failed");
				} finally {
					records?.close();
				}
			});
			effect.spawn(async () => {
				let messages: Json.Stream.Consumer<Message> | undefined;
				try {
					const track = await subscribeWhenReady(effect, active, RTVI_TRACK);
					if (!track) return;
					messages = new Json.Stream.Consumer<Message>({ track });
					effect.cleanup(() => messages?.close());
					for await (const { value } of messages) {
						if (effect.abort.aborted) return;
						if (!value || typeof value !== "object" || typeof value.type !== "string") continue;
						if (typeof value.seq === "number") {
							if (!Number.isSafeInteger(value.seq) || value.seq < 0) continue;
							if (value.epoch !== epoch) {
								epoch = value.epoch;
								seq = -1;
							}
							if (value.seq <= seq) continue;
							seq = value.seq;
						}
						const { label, type, data } = value;
						if (label === "moq-transport") {
							if (type === "session-ending") return hangup();
							continue;
						}
						const text = data?.text;
						switch (type) {
							case "user-started-speaking":
								this.#forwarder?.resume(true);
								player.reset();
								log.reset();
								break;
							case "user-transcription":
								if (typeof text === "string") this.#say("you", text, data?.final === true);
								break;
							case "bot-output":
								if (typeof text === "string") {
									const id = data?.segment_id;
									if (typeof id === "string" || typeof id === "number") {
										if (segments.has(id)) {
											segments.delete(id);
											segments.add(id);
											continue;
										}
										if (segments.size >= MAX_SEGMENTS) {
											const oldest = segments.values().next().value;
											if (oldest !== undefined) segments.delete(oldest);
										}
										segments.add(id);
									}
									this.#say("ai", text, true);
								}
								break;
							case "error":
								if (data?.fatal === true) return this.#finish("dropped");
								break;
						}
					}
					// The agent ended its control stream without saying so, and nothing can follow it.
					if (!effect.abort.aborted) hangup();
				} catch {
					// Continuing without barge-in or session-ending would leave a broken call live.
					if (!effect.abort.aborted) this.#finish("dropped");
				} finally {
					messages?.close();
				}
			});
		});
	}

	#say(who: Turn["who"], text: string, final: boolean) {
		const turns = this.#transcript.peek().slice();
		const last = turns.at(-1);
		// Only the last turn can still have an interim when the other side cuts in.
		if (last?.interim && last.who !== who) {
			turns.pop();
			if (last.text) turns.push({ ...last, interim: "" });
		}
		const previous = turns.at(-1)?.who === who ? (turns.pop()?.text ?? "") : "";
		turns.push({ who, text: final ? `${previous} ${text}`.trim() : previous, interim: final ? "" : text });
		this.#transcript.set(turns);
	}
}
