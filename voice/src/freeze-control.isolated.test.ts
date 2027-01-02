/** Exercise VoiceSession, including the freeze control, on in-memory MoQ broadcasts. */
import { afterEach, beforeEach, expect, mock, spyOn, test } from "bun:test";
import { Duration, type Installed } from "@moq/clock";
import { Manual } from "@moq/clock/test";
import * as Json from "@moq/json";
import * as Publish from "@moq/publish";
import { Signal } from "@moq/signals";
import { lend, scroll } from "../../shared/test/test-dom.ts";
import { agent, caller, parseSessionId, RTVI_TRACK, STATUS, TIMELINE_TRACK } from "./lib";
import type { VoiceSession as Session, VoiceSessionProps } from "./session";

const { Net } = Publish;
const page = (window as unknown as { happyDOM: { setURL(url: string): void } }).happyDOM;
page.setURL("https://example.com/");

function micStream() {
	let stopped = 0;
	const track = Object.assign(new EventTarget(), {
		kind: "audio",
		readyState: "live" as "live" | "ended",
		getSettings: () => ({ deviceId: "mic", sampleRate: 48_000, channelCount: 1 }),
		stop() {
			stopped++;
			this.readyState = "ended";
		},
	});
	const stream = { getTracks: () => [track], getAudioTracks: () => [track] } as unknown as MediaStream;
	return { stream, track, stopped: () => stopped };
}

const getUserMedia = mock();
Object.defineProperty(navigator, "mediaDevices", {
	value: Object.assign(new EventTarget(), {
		getUserMedia,
		enumerateDevices: async () => [{ kind: "audioinput", deviceId: "mic" }],
	}),
	configurable: true,
});
Object.assign(globalThis, {
	isSecureContext: true,
	AudioWorkletNode: class {},
	AudioContext: class extends EventTarget {
		state = "running";
		sampleRate = 48_000;
		audioWorklet = { addModule: () => new Promise<void>(() => {}) };
		close() {
			return Promise.resolve();
		}
	},
	MediaStream: class {
		tracks: MediaStreamTrack[];
		constructor(tracks: MediaStreamTrack[] = []) {
			this.tracks = tracks;
		}
		getTracks() {
			return this.tracks;
		}
		getAudioTracks() {
			return this.tracks;
		}
	},
	MediaStreamAudioSourceNode: class {
		channelCount = 1;
		connect() {}
		disconnect() {}
	},
});

const ID = parseSessionId("a".repeat(16));
const START = Net.Time.Timestamp.unscaled(0n);

/** The connection a call dials, with an in-memory origin in place of a relay. */
class CallConnection {
	static last?: CallConnection;
	readonly relay = new Net.Origin.Producer();
	readonly url = new Signal(new URL("https://example.org/kit?jwt=secret"));
	readonly status = new Signal("connected");
	readonly transport = new Signal("websocket");
	readonly probe = new Signal({ rtt: Duration.millis(42) });
	readonly liveness = new Signal(undefined);
	readonly sample = new Signal(undefined);
	readonly viewers = new Signal(undefined);
	readonly announced = this.relay.announced.bind(this.relay);
	readonly stats = mock(async () => ({ creditStalls: 7 }));
	readonly origin = new Signal(this.relay);
	readonly allocator = new Signal(undefined);
	readonly error = new Signal<Error | undefined>(undefined);
	readonly failure = new Signal<Error | undefined>(undefined);
	closed = false;

	constructor() {
		CallConnection.last = this;
	}

	close() {
		this.closed = true;
		this.relay.close();
	}
}
// Let the pickup timeout see a ready catalog without opening a real microphone.
let catalogReady = false;
class Encoder extends Publish.Audio.Encoder {
	constructor(...args: ConstructorParameters<typeof Publish.Audio.Encoder>) {
		super(...args);
		if (catalogReady)
			Object.assign(this, {
				out: { ...this.out, catalog: new Signal({ codec: "opus", sampleRate: 48000, numberOfChannels: 1 }) },
			});
	}
}
mock.module("@moq/publish", () => ({
	...Publish,
	Audio: { ...Publish.Audio, Encoder },
	Net: { ...Net, Connection: CallConnection },
}));

const { VoiceSession } = await import("./session");
const { default: MoqVoice } = await import("./element");

let manual: Manual;
let installed: Installed;
let fetched: { mockRestore(): void };
let cleanups: (() => void)[] = [];

beforeEach(() => {
	manual = new Manual();
	installed = manual.install();
	CallConnection.last = undefined;
	catalogReady = false;
	getUserMedia.mockReset();
	// Each call acquires the microphone once through Publish.Source.Microphone.
	getUserMedia.mockImplementation(async () => micStream().stream);
	fetched = spyOn(globalThis, "fetch").mockImplementation((async () =>
		Response.json({ project: "kit", id: ID, token: "token" })) as unknown as typeof fetch);
	window.turnstile = {
		render: (_container, { callback }) => {
			queueMicrotask(() => callback("passed"));
			return "widget";
		},
		remove: () => {},
	};
});

afterEach(() => {
	document.body.replaceChildren();
	for (const cleanup of cleanups.reverse()) cleanup();
	cleanups = [];
	fetched.mockRestore();
	window.turnstile = undefined;
	installed.close();
});

/** Let host work settle until `read` is truthy. The manual clock does not move. */
async function until<T>(read: () => T | undefined | null | false): Promise<T> {
	for (let i = 0; i < 1000; i++) {
		const value = read();
		if (value) return value;
		await new Promise((resolve) => setTimeout(resolve, 0));
	}
	throw new Error("never happened");
}

/** A lent status connection whose agent is free. */
function relay(max_duration_secs = 300) {
	const { connection, origin } = lend();
	cleanups.push(() => origin.close());
	const track = origin.route(Net.Path.from(STATUS)).broadcast.createTrack("status");
	if (!track) throw new Error("the status track already exists");
	new Json.Snapshot.Producer({ track }).update(
		{ active: 0, max: 4, busy: false, budget_exhausted: false, max_duration_secs },
		START,
	);
	return connection;
}

/** The agent picks up the call: publishes its reply broadcast, and returns its transcript. */
async function pickup(session: Session) {
	const call = await until(() => session.state.peek() === "dialing" && CallConnection.last);
	const route = call.relay.route(Net.Path.from(agent(ID)));
	const catalog = route.broadcast.createTrack("catalog.json");
	const timeline = route.broadcast.createTrack(TIMELINE_TRACK);
	const transcript = route.broadcast.createTrack(RTVI_TRACK, { compression: "deflate" });
	if (!catalog || !timeline || !transcript) throw new Error("duplicate reply track");
	route.announce();
	await until(() => session.state.peek() === "live");
	return {
		call,
		route,
		records: new Json.Window.Producer<unknown>({ track: timeline }),
		messages: new Json.Stream.Producer<unknown>({ track: transcript }),
	};
}

function createSession({ connection = relay(), ...props }: Partial<VoiceSessionProps> = {}) {
	const session = new VoiceSession({ connection, challenge: async () => "passed", ...props });
	cleanups.push(() => session.close());
	return session;
}

async function live(props: Partial<VoiceSessionProps> = {}) {
	const session = createSession(props);
	await until(() => session.agent.peek());
	expect(session.freezeAvailable.peek()).toBe(false);
	expect(session.freeze()).toBe(false);
	void session.start();
	return { session, ...(await pickup(session)) };
}

test("caller control outranks the microphone and drains after hangup, even for a stalled reader", async () => {
	catalogReady = true;
	const { session, call } = await live();
	const request = call.relay.request(Net.Path.from(caller(ID)));
	const broadcast = await request.broadcast();
	const track = broadcast.track(RTVI_TRACK).subscribe();
	const reader = new Json.Stream.Consumer<{ type: string }>({ track });
	expect((await reader.next())?.value.type).toBe("client-ready");
	expect((await track.info()).priority).toBeGreaterThan(Publish.Hang.Catalog.PRIORITY.audio);

	// Hold the next read until the entire call has been released, without advancing the clock.
	session.stop();
	expect(call.closed).toBe(true);
	expect(request.closed.peek()).toBeDefined();
	expect((await reader.next())?.value.type).toBe("session-ending");
	expect(await reader.next()).toBeUndefined();
	reader.close();
	request.close();
});

test("hanging up returns to idle immediately so a second call starts while the first reader drains", async () => {
	catalogReady = true;
	const { session, call: first } = await live();
	const request = first.relay.request(Net.Path.from(caller(ID)));
	const broadcast = await request.broadcast();
	const reader = new Json.Stream.Consumer<{ type: string }>({ track: broadcast.track(RTVI_TRACK).subscribe() });
	expect((await reader.next())?.value.type).toBe("client-ready");

	// Hang up and immediately start a second call before the first agent finishes reading RTVI.
	session.stop();
	expect(session.state.peek()).toBe("idle");
	expect(first.closed).toBe(true);
	expect(request.closed.peek()).toBeDefined();

	void session.start();
	const { call: second } = await pickup(session);
	expect(second).not.toBe(first);
	expect(session.state.peek()).toBe("live");

	// The first call's stalled reader still drains session-ending and clean EOF.
	expect((await reader.next())?.value.type).toBe("session-ending");
	expect(await reader.next()).toBeUndefined();
	reader.close();
	request.close();
});

test("a default session freezes its reply, counts down, and can freeze again", async () => {
	const { session } = await live();
	expect(session.freezeAvailable.peek()).toBe(true);
	expect(session.freezeRemaining.peek()).toBeUndefined();

	expect(session.freeze()).toBe(true);
	expect(session.freeze()).toBe(false);
	await until(() => session.freezeRemaining.peek() === 3);
	for (const left of [2, 1, undefined]) {
		await manual.advance(Duration.secs(1));
		expect(session.freezeRemaining.peek()).toBe(left);
	}
	expect(session.state.peek()).toBe("live");
	expect(session.freeze(1000)).toBe(true);
	await until(() => session.freezeRemaining.peek() === 1);
});

test("a host's reply origin replaces the forwarder, so there is nothing to freeze", async () => {
	const replyOrigin = mock<NonNullable<VoiceSessionProps["replyOrigin"]>>((_effect, connection) => connection.origin);
	const { session } = await live({ replyOrigin });
	expect(replyOrigin).toHaveBeenCalledTimes(1);
	expect(replyOrigin.mock.calls[0]?.[2]).toBe(Net.Path.from(agent(ID)));
	expect(session.freezeAvailable.peek()).toBe(false);
	expect(session.freeze()).toBe(false);
	expect(session.freezeRemaining.peek()).toBeUndefined();
});

test("barging in ends the freeze without ending the call", async () => {
	const { session, messages } = await live();
	session.freeze();
	await until(() => session.freezeRemaining.peek() === 3);
	// The transcript is a control track, so it still arrives while media is frozen.
	messages.append({ label: "rtvi-ai", type: "user-started-speaking" }, START);
	await until(() => session.freezeRemaining.peek() === undefined);
	expect(session.state.peek()).toBe("live");
	expect(session.freezeAvailable.peek()).toBe(true);
});

test("a transcript that answers after pickup still drives the call", async () => {
	const session = new VoiceSession({ connection: relay(), challenge: async () => "passed" });
	cleanups.push(() => session.close());
	await until(() => session.agent.peek());
	void session.start();
	const call = await until(() => session.state.peek() === "dialing" && CallConnection.last);
	const { broadcast } = call.relay.route(Net.Path.from(agent(ID)));
	broadcast.createTrack("catalog.json");
	broadcast.createTrack(TIMELINE_TRACK);
	for (let i = 0; i < 20; i++) await new Promise((resolve) => setTimeout(resolve, 0));
	await manual.advance(Duration.secs(1));
	await until(() => session.state.peek() === "live");

	const track = broadcast.createTrack(RTVI_TRACK, { compression: "deflate" });
	if (!track) throw new Error("duplicate reply track");
	session.freeze(60_000);
	await until(() => session.freezeRemaining.peek() === 60);
	new Json.Stream.Producer<Record<string, unknown>>({ track }).append(
		{ label: "rtvi-ai", type: "user-started-speaking" },
		START,
	);
	// Both the mirror and the session back off to at most five seconds.
	for (let i = 0; i < 12 && session.freezeRemaining.peek() !== undefined; i++) {
		await manual.advance(Duration.secs(1));
		for (let j = 0; j < 20; j++) await new Promise((resolve) => setTimeout(resolve, 0));
	}
	expect(session.freezeRemaining.peek()).toBeUndefined();
	expect(session.state.peek()).toBe("live");
});

for (const end of ["stop", "close"] as const) {
	test(`${end}() clears a running freeze with the call`, async () => {
		const { session, call } = await live();
		session.freeze();
		await until(() => session.freezeRemaining.peek() === 3);
		session[end]();
		expect(session.state.peek()).toBe("idle");
		expect(session.freezeRemaining.peek()).toBeUndefined();
		expect(session.freezeAvailable.peek()).toBe(false);
		expect(session.freeze()).toBe(false);
		expect(call.closed).toBe(true);
		// No countdown outlives the call.
		await manual.advance(Duration.secs(3));
		expect(session.freezeRemaining.peek()).toBeUndefined();
	});
}

/** A <moq-voice> on a live call, and the session it owns. */
async function element() {
	let session: Session | undefined;
	const start = VoiceSession.prototype.start;
	const started = spyOn(VoiceSession.prototype, "start").mockImplementation(function (this: Session) {
		session = this;
		return start.call(this);
	});
	cleanups.push(() => started.mockRestore());
	document.body.innerHTML = `<moq-voice site-key="key"></moq-voice>`;
	const el = document.querySelector("moq-voice");
	if (!(el instanceof MoqVoice)) throw new Error("the element was not upgraded");
	el.connection = relay();
	scroll(el, true);
	const find = (selector: string) => el.shadowRoot?.querySelector<HTMLButtonElement>(selector);
	const button = await until(() => find(".voice__freeze"));
	expect(button.hidden).toBe(true);
	expect(button.disabled).toBe(true);
	(await until(() => find(".voice__start:not(:disabled)"))).click();
	const owned = await until(() => session);
	await pickup(owned);
	const log = owned.log.peek();
	if (!log) throw new Error("a live call has no log");
	/** Report `secs` of reply buffered ahead, then let the stage redraw. */
	const reply = async (secs: number) => {
		log.replying(true, 0);
		log.playhead(0);
		log.buffer([{ start: 0, end: secs * 1000 }]);
		await manual.advance(Duration.millis(100));
	};
	return { el, find, button, session: owned, log, reply };
}

test("diagnostics switch from status to the call link and back on hangup", async () => {
	const { session, find } = await element();
	const pill = await until(() => find(".network-pill"));
	scroll(pill, true);
	await until(() => pill.textContent.includes("QMux"));
	expect(pill.textContent).toContain("Relay 42 ms");
	expect("set" in session.callConnection).toBe(false);
	const link = session.callConnection.peek();
	expect(Object.isFrozen(link)).toBe(true);
	expect(link?.url.peek()?.search).toBe("");
	pill.click();
	await manual.advance(Duration.millis(500));
	expect(CallConnection.last?.stats).toHaveBeenCalled();
	expect(find(".network-panel")?.textContent).toContain("Credit stalls7");
	expect(find(".network-panel")?.textContent).toContain("Audio jitter");
	session.stop();
	await until(() => pill.textContent.includes("QUIC"));
	expect(session.callConnection.peek()).toBeUndefined();
	expect(session.mediaStats()).toEqual({});
	expect(pill.textContent).not.toContain("42 ms");
});

test("the freeze button shows on a live call and waits for enough buffered reply", async () => {
	const { button, log, reply } = await element();
	expect(button.hidden).toBe(false);
	expect(button.disabled).toBe(true);
	expect(button.textContent).toBe("Freeze 3s");
	await reply(2.9);
	expect(button.disabled).toBe(true);
	await reply(3);
	expect(button.disabled).toBe(false);
	// The tail of a finished reply is safe to freeze over however short it is.
	await reply(1);
	expect(button.disabled).toBe(true);
	log.replyFinished = true;
	await reply(1);
	expect(button.disabled).toBe(false);
});

test("clicking freeze counts down on the button, then offers it again", async () => {
	const { button, session, reply } = await element();
	await reply(10);
	button.click();
	await until(() => button.textContent === "Frozen 3s");
	expect(session.freezeRemaining.peek()).toBe(3);
	expect(button.disabled).toBe(true);
	for (const left of [2, 1]) {
		await manual.advance(Duration.secs(1));
		expect(button.textContent).toBe(`Frozen ${left}s`);
		expect(button.disabled).toBe(true);
	}
	await manual.advance(Duration.secs(1));
	expect(button.textContent).toBe("Freeze 3s");
	expect(button.disabled).toBe(false);
});

test("hanging up mid-freeze hides and resets the button", async () => {
	const { find, button, reply } = await element();
	await reply(10);
	button.click();
	await until(() => button.textContent === "Frozen 3s");
	find(".voice__stop")?.click();
	await until(() => button.hidden);
	expect(button.disabled).toBe(true);
	expect(button.textContent).toBe("Freeze 3s");
});

test("unmounting mid-freeze ends the call and leaves the old button inert", async () => {
	const { el, find, button, session, reply } = await element();
	await reply(10);
	button.click();
	await until(() => button.textContent === "Frozen 3s");
	scroll(el, false);
	expect(find(".voice__freeze")).toBeNull();
	expect(session.state.peek()).toBe("idle");
	expect(session.freezeRemaining.peek()).toBeUndefined();
	expect(CallConnection.last?.closed).toBe(true);
	const freeze = spyOn(session, "freeze");
	const text = button.textContent;
	button.click();
	await manual.advance(Duration.secs(3));
	expect(freeze).not.toHaveBeenCalled();
	expect(button.textContent).toBe(text);
});

for (const announced of [false, true]) {
	test(`pickup timeout with announced=${announced}`, async () => {
		catalogReady = announced;
		const session = createSession();
		await until(() => session.agent.peek());
		await session.start();
		await manual.advance(Duration.millis(19_999));
		expect(session.state.peek()).toBe("dialing");
		await manual.advance(Duration.millis(1));
		expect(session.outcome.peek()).toBe(announced ? "no_pickup" : "unavailable");
		expect(CallConnection.last?.closed).toBe(true);
	});
}

test("a terminal connection error ends pickup immediately", async () => {
	const session = createSession();
	await until(() => session.agent.peek());
	await session.start();
	const call = await until(() => CallConnection.last);
	call.error.set(new Error("relay unavailable"));
	await until(() => call.closed);
	expect(session.outcome.peek()).toBe("unavailable");
	await manual.advance(Duration.secs(20));
	expect(session.outcome.peek()).toBe("unavailable");
});

test("a retryable failure during pickup lets the same call connect", async () => {
	const session = createSession();
	await until(() => session.agent.peek());
	await session.start();
	const call = await until(() => CallConnection.last);
	call.failure.set(new Error("reconnecting"));
	await manual.advance(Duration.secs(2));
	expect(session.state.peek()).toBe("dialing");
	expect(call.closed).toBe(false);
	call.failure.set(undefined);
	await pickup(session);
	await manual.advance(Duration.secs(20));
	expect(session.state.peek()).toBe("live");
	expect(session.outcome.peek()).toBeUndefined();
});

for (const [status, body, outcome] of [
	[403, { error: "challenge" }, "challenge"],
	[429, { error: "rate_limited" }, "rate_limited"],
	[503, { error: "unconfigured" }, "unavailable"],
	[502, { error: "unavailable" }, "unavailable"],
	[200, { project: "other", id: ID, token: "token" }, "unavailable"],
] as const) {
	test(`ticket HTTP ${status} cannot start a call with ${JSON.stringify(body)}`, async () => {
		using _ = spyOn(console, "error").mockImplementation(() => {});
		spyOn(globalThis, "fetch").mockResolvedValueOnce(Response.json(body, { status }));
		const session = createSession();
		await until(() => session.agent.peek());
		await session.start();
		expect(session.state.peek()).toBe("idle");
		expect(session.outcome.peek()).toBe(outcome);
		expect(CallConnection.last).toBeUndefined();
	});
}

test("a failed status read backs off, doubles the wait, then recovers on the same broadcast", async () => {
	using latest = spyOn(Json.Snapshot.Consumer.prototype, "latest")
		.mockRejectedValueOnce(new Error("first"))
		.mockRejectedValueOnce(new Error("second"));
	const session = createSession();
	await until(() => latest.mock.calls.length === 1);
	await manual.advance(Duration.millis(999));
	expect(latest).toHaveBeenCalledTimes(1);
	await manual.advance(Duration.millis(1));
	expect(latest).toHaveBeenCalledTimes(2);
	await manual.advance(Duration.millis(1999));
	expect(latest).toHaveBeenCalledTimes(2);
	expect(session.agent.peek()).toBeUndefined();
	await manual.advance(Duration.millis(1));
	await until(() => session.agent.peek());
	expect(session.agent.peek()?.busy).toBe(false);
});

test("status clears stale capacity and recovers with backoff after clean track EOF", async () => {
	using latest = spyOn(Json.Snapshot.Consumer.prototype, "latest");
	const { connection, origin } = lend();
	cleanups.push(() => origin.close());
	const route = origin.route(Net.Path.from(STATUS));

	const publishStatus = (state: { active: number; busy: boolean }) => {
		const track = route.broadcast.createTrack("status");
		if (!track) throw new Error("the status track already exists");
		const producer = new Json.Snapshot.Producer({ track });
		producer.update({ ...state, max: 4, budget_exhausted: false, max_duration_secs: 300 }, START);
		return { track, producer };
	};

	const first = publishStatus({ active: 0, busy: false });
	const session = createSession({ connection });
	await until(() => session.agent.peek()?.busy === false);

	// Ending the status track cleanly while the broadcast stays active clears stale capacity
	// and retries with exponential backoff instead of leaving the status loop dead.
	first.track.finish();
	first.track.close();
	route.broadcast.removeTrack("status");
	const empty = route.broadcast.createTrack("status");
	if (!empty) throw new Error("duplicate status track");
	empty.finish();
	empty.close();
	await until(() => session.agent.peek() === undefined);

	for (const wait of [1000, 2000]) {
		latest.mockClear();
		await manual.advance(Duration.millis(wait - 1));
		for (let i = 0; i < 10; i++) await new Promise((resolve) => setTimeout(resolve, 0));
		expect(latest).not.toHaveBeenCalled();
		await manual.advance(Duration.millis(1));
		await until(() => latest.mock.calls.length === 1);
		expect(session.agent.peek()).toBeUndefined();
	}

	// A replacement track on the same active broadcast recovers after the 4 s backoff.
	route.broadcast.removeTrack("status");
	const second = publishStatus({ active: 1, busy: true });
	await manual.advance(Duration.secs(4));
	await until(() => session.agent.peek()?.busy === true);
	expect(session.agent.peek()?.active).toBe(1);

	// Recovery resets the backoff back to 1 s.
	second.track.finish();
	second.track.close();
	route.broadcast.removeTrack("status");
	await until(() => session.agent.peek() === undefined);
	const third = publishStatus({ active: 0, busy: false });
	await manual.advance(Duration.secs(1));
	await until(() => session.agent.peek()?.busy === false);

	// Closing the broadcast mid-backoff stops all retries.
	third.track.finish();
	third.track.close();
	route.broadcast.removeTrack("status");
	await until(() => session.agent.peek() === undefined);
	route.close();
	for (let i = 0; i < 10; i++) await new Promise((resolve) => setTimeout(resolve, 0));
	latest.mockClear();
	await manual.advance(Duration.secs(60));
	for (let i = 0; i < 10; i++) await new Promise((resolve) => setTimeout(resolve, 0));
	expect(latest).not.toHaveBeenCalled();
});

test("a stalled /voice/token fetch times out after 10 seconds and leaves minting cleanly", async () => {
	using error = spyOn(console, "error").mockImplementation(() => {});
	let signal: AbortSignal | undefined;
	spyOn(globalThis, "fetch").mockImplementationOnce(((_url: unknown, init?: RequestInit) => {
		signal = init?.signal ?? undefined;
		return new Promise<Response>((_resolve, reject) => {
			signal?.addEventListener("abort", () => reject(signal?.reason), { once: true });
		});
	}) as unknown as typeof fetch);

	const session = createSession();
	await until(() => session.agent.peek());
	const pending = session.start();
	await until(() => session.state.peek() === "minting" && signal);

	await manual.advance(Duration.millis(9_999));
	expect(session.state.peek()).toBe("minting");
	expect(signal?.aborted).toBe(false);

	await manual.advance(Duration.millis(1));
	await pending;
	expect(signal?.aborted).toBe(true);
	expect((signal?.reason as { name?: string } | undefined)?.name).toBe("TimeoutError");
	expect(session.state.peek()).toBe("idle");
	expect(session.outcome.peek()).toBe("unavailable");
	expect(error).toHaveBeenCalledTimes(1);

	// A follow-up attempt succeeds once /voice/token responds again.
	void session.start();
	await pickup(session);
	expect(session.state.peek()).toBe("live");
});

test("stopping during /voice/token minting aborts the fetch immediately without error", async () => {
	using error = spyOn(console, "error").mockImplementation(() => {});
	let signal: AbortSignal | undefined;
	spyOn(globalThis, "fetch").mockImplementationOnce(((_url: unknown, init?: RequestInit) => {
		signal = init?.signal ?? undefined;
		return new Promise<Response>((_resolve, reject) => {
			signal?.addEventListener("abort", () => reject(signal?.reason), { once: true });
		});
	}) as unknown as typeof fetch);

	const session = createSession();
	await until(() => session.agent.peek());
	const pending = session.start();
	await until(() => session.state.peek() === "minting" && signal);

	session.stop();
	await pending;
	expect(signal?.aborted).toBe(true);
	expect(session.state.peek()).toBe("idle");
	expect(session.outcome.peek()).toBeUndefined();

	await manual.advance(Duration.secs(15));
	expect(error).not.toHaveBeenCalled();
	expect(session.outcome.peek()).toBeUndefined();
});

test("bot-output segment deduplication stays bounded and evicts the least recently seen entry", async () => {
	const { session, messages } = await live();
	let seq = 0;
	const say = (text: string, segment_id?: unknown) =>
		messages.append({ type: "bot-output", seq: seq++, data: { text, segment_id } }, START);

	// Fill the 256-entry deduplication window (0..255).
	for (let i = 0; i < 256; i++) say(`s${i}`, i);
	// Re-seeing segment 0 refreshes it while dropping the duplicate; segment 1 is now oldest.
	say("dup0", 0);
	// Adding segment 256 evicts segment 1 while retaining 0 and 2..256.
	say("s256", 256);
	say("still-dup0", 0);
	say("still-dup256", 256);
	// Segment 1 was evicted, so a new message with id 1 is accepted.
	say("evicted1", 1);
	// Non-primitive segment IDs are ignored for dedup without failing or retaining objects.
	say("obj", { raw: true });

	await until(() => session.transcript.peek()[0]?.text.endsWith("obj"));
	const words = session.transcript.peek()[0]?.text.split(" ") ?? [];
	expect(words).not.toContain("dup0");
	expect(words).not.toContain("still-dup0");
	expect(words).not.toContain("still-dup256");
	expect(words.slice(-3)).toEqual(["s256", "evicted1", "obj"]);
});

for (const [elapsed, outcome] of [
	[14_999, "dropped"],
	[15_000, "time_up"],
] as const) {
	test(`a control stream that ends cleanly at ${elapsed} ms of 30 seconds is ${outcome}`, async () => {
		const { session, call, messages } = await live({ connection: relay(30) });
		await manual.advance(Duration.millis(elapsed));
		messages.append({ type: "bot-output", data: { text: "bye" } }, START);
		messages.finish();
		await until(() => session.state.peek() === "idle");
		expect(session.outcome.peek()).toBe(outcome);
		expect(session.transcript.peek()).toEqual([{ who: "ai", text: "bye", interim: "" }]);
		expect(call.closed).toBe(true);
	});
}

test("losing the agent behind the default mirror keeps the reconnect grace", async () => {
	const { session, route } = await live();
	route.withdraw();
	await manual.advance(Duration.millis(4999));
	for (let i = 0; i < 20; i++) await new Promise((resolve) => setTimeout(resolve, 0));
	expect(session.state.peek()).toBe("live");
	await manual.advance(Duration.millis(1));
	expect(session.outcome.peek()).toBe("dropped");
});

test("a live call rides out a flicker but drops after five seconds without the agent", async () => {
	const { session, call, route, messages } = await live({ replyOrigin: (_, connection) => connection.origin });
	call.failure.set(new Error("reconnecting"));
	route.withdraw();
	await manual.advance(Duration.millis(4999));
	expect(session.state.peek()).toBe("live");
	route.announce();
	messages.append({ type: "bot-output", data: { text: "back" } }, START);
	await until(() => session.transcript.peek().length);
	await manual.advance(Duration.secs(1));
	expect(session.state.peek()).toBe("live");
	route.withdraw();
	await manual.advance(Duration.millis(4999));
	expect(session.state.peek()).toBe("live");
	await manual.advance(Duration.millis(1));
	expect(session.outcome.peek()).toBe("dropped");
});

for (const [elapsed, outcome] of [
	[14_999, "dropped"],
	[15_000, "time_up"],
] as const) {
	test(`session-ending at ${elapsed} ms of 30 seconds is ${outcome}`, async () => {
		const { session, messages } = await live({ connection: relay(30) });
		await manual.advance(Duration.millis(elapsed));
		messages.append({ label: "moq-transport", type: "session-ending" }, START);
		await until(() => session.state.peek() === "idle");
		expect(session.outcome.peek()).toBe(outcome);
	});
}

test("a negative limit keeps the agent online and expires the call at the default limit", async () => {
	const { session } = await live({ connection: relay(-1) });
	expect(session.remaining.peek()).toBe(300);
	await manual.advance(Duration.secs(299));
	expect(session.remaining.peek()).toBe(1);
	await manual.advance(Duration.secs(1));
	expect(session.outcome.peek()).toBe("time_up");
});

test("malformed records do not suppress later measurements, speech, barge-in or hangup", async () => {
	const { session, records, messages } = await live();
	session.freeze();
	await until(() => session.freezeRemaining.peek());
	for (const junk of [null, 1, "bad", {}, { seq: 100 }]) {
		messages.append(junk, START);
		records.push(junk, START);
	}
	records.push({ version: 2, type: "arrival", media_ticks: 10, timescale: 1000, arrival_ns: 30_000_000 }, START);
	for (const [seq, data] of [
		{ text: "one" },
		{ text: "two" },
		{ text: "three", segment_id: 0 },
		{ text: "duplicate", segment_id: 0 },
	].entries()) {
		messages.append({ type: "bot-output", seq, data }, START);
	}
	messages.append({ type: "user-started-speaking" }, START);
	await until(() => session.freezeRemaining.peek() === undefined);
	await until(() => session.log.peek()?.mic.length);
	expect(session.transcript.peek()).toEqual([{ who: "ai", text: "one two three", interim: "" }]);
	messages.append({ label: "moq-transport", type: "session-ending" }, START);
	await until(() => session.state.peek() === "idle");
	expect(session.outcome.peek()).toBe("dropped");
});

test("a failed timeline warns but a broken control stream ends the call", async () => {
	using warning = spyOn(console, "warn").mockImplementation(() => {});
	using timeline = spyOn(Json.Window.Consumer.prototype, "next").mockRejectedValueOnce(new Error("timeline"));
	using control = spyOn(Json.Stream.Consumer.prototype, "next");
	const { session, messages } = await live();
	await until(() => warning.mock.calls.some(([message]) => message === "voice: timeline stream failed"));
	expect(timeline).toHaveBeenCalled();
	expect(session.state.peek()).toBe("live");
	control.mockRejectedValueOnce(new Error("control"));
	messages.append({ type: "user-started-speaking" }, START);
	await until(() => session.outcome.peek() === "dropped");
});

test("single microphone acquisition: denied permission fast-fails before Turnstile without getUserMedia", async () => {
	const challenge = mock(async () => "passed");
	const originalPermissions = navigator.permissions;
	Object.defineProperty(navigator, "permissions", {
		value: { query: mock(async () => ({ state: "denied" })) },
		configurable: true,
	});
	try {
		const session = createSession({ challenge });
		await until(() => session.agent.peek());
		await session.start();
		expect(session.state.peek()).toBe("idle");
		expect(session.outcome.peek()).toBe("microphone");
		expect(getUserMedia).not.toHaveBeenCalled();
		expect(challenge).not.toHaveBeenCalled();
	} finally {
		Object.defineProperty(navigator, "permissions", { value: originalPermissions, configurable: true });
	}
});

for (const [label, permissionsValue] of [
	["missing", undefined],
	[
		"synchronous throw",
		{
			query: () => {
				throw new TypeError("unsupported");
			},
		},
	],
	[
		"rejected promise",
		{
			query: async () => {
				throw new TypeError("unsupported");
			},
		},
	],
	["prompt state", { query: async () => Object.assign(new EventTarget(), { state: "prompt" }) }],
] as const) {
	test(`permissions.query ${label} does not block a call and opens the microphone once`, async () => {
		const originalPermissions = navigator.permissions;
		Object.defineProperty(navigator, "permissions", { value: permissionsValue, configurable: true });
		const streams: ReturnType<typeof micStream>[] = [];
		getUserMedia.mockImplementation(async () => {
			const next = micStream();
			streams.push(next);
			return next.stream;
		});
		try {
			const { session } = await live();
			expect(getUserMedia).toHaveBeenCalledTimes(1);
			expect(streams[0]?.stopped()).toBe(0);
			session.stop();
			await Promise.resolve();
			expect(streams[0]?.stopped()).toBe(1);
		} finally {
			Object.defineProperty(navigator, "permissions", { value: originalPermissions, configurable: true });
		}
	});
}

for (const [errorName, expectedOutcome] of [
	["NotAllowedError", "microphone"],
	["NotFoundError", "no_microphone"],
	["OverconstrainedError", "no_microphone"],
] as const) {
	test(`getUserMedia ${errorName} refuses before Turnstile without retrying`, async () => {
		const challenge = mock(async () => "passed");
		getUserMedia.mockRejectedValueOnce(new DOMException("nope", errorName));
		const session = createSession({ challenge });
		await until(() => session.agent.peek());
		await session.start();
		expect(session.state.peek()).toBe("idle");
		expect(session.outcome.peek()).toBe(expectedOutcome);
		expect(getUserMedia).toHaveBeenCalledTimes(1);
		expect(challenge).not.toHaveBeenCalled();
	});
}

test("stopping while getUserMedia is pending cancels Turnstile and stops a late-resolving track", async () => {
	const challenge = mock(async () => "passed");
	const deferred = Promise.withResolvers<MediaStream>();
	getUserMedia.mockImplementationOnce(() => deferred.promise);
	const session = createSession({ challenge });
	await until(() => session.agent.peek());
	const pending = session.start();
	await until(() => getUserMedia.mock.calls.length === 1);

	session.stop();
	await pending;
	expect(session.state.peek()).toBe("idle");
	expect(challenge).not.toHaveBeenCalled();

	const late = micStream();
	deferred.resolve(late.stream);
	await until(() => late.stopped() === 1);
	expect(late.track.readyState).toBe("ended");
});

test("Turnstile failure closes the opened microphone so the recording indicator turns off", async () => {
	const opened = micStream();
	getUserMedia.mockResolvedValueOnce(opened.stream);
	const session = createSession({
		challenge: async () => {
			throw new Error("turnstile failed");
		},
	});
	await until(() => session.agent.peek());
	await session.start();
	expect(session.state.peek()).toBe("idle");
	expect(session.outcome.peek()).toBe("challenge");
	expect(getUserMedia).toHaveBeenCalledTimes(1);
	await Promise.resolve();
	expect(opened.stopped()).toBe(1);
	expect(opened.track.readyState).toBe("ended");
});

test("abort during Turnstile closes the opened microphone", async () => {
	const opened = micStream();
	getUserMedia.mockResolvedValueOnce(opened.stream);
	const widgetReady = Promise.withResolvers<AbortSignal>();
	const session = createSession({
		challenge: (signal) => {
			widgetReady.resolve(signal);
			return new Promise<string>((_resolve, reject) => {
				signal.addEventListener("abort", () => reject(signal.reason), { once: true });
			});
		},
	});
	await until(() => session.agent.peek());
	const pending = session.start();
	const signal = await widgetReady.promise;
	expect(opened.stopped()).toBe(0);

	session.stop();
	await pending;
	expect(signal.aborted).toBe(true);
	expect(session.state.peek()).toBe("idle");
	await Promise.resolve();
	expect(opened.stopped()).toBe(1);
});

test("microphone revocation during Turnstile aborts the widget and returns microphone outcome", async () => {
	const opened = micStream();
	getUserMedia.mockResolvedValueOnce(opened.stream);
	getUserMedia.mockRejectedValueOnce(new DOMException("revoked", "NotAllowedError"));
	const widgetReady = Promise.withResolvers<AbortSignal>();
	const session = createSession({
		challenge: (signal) => {
			widgetReady.resolve(signal);
			return new Promise<string>((_resolve, reject) => {
				signal.addEventListener("abort", () => reject(signal.reason), { once: true });
			});
		},
	});
	await until(() => session.agent.peek());
	const pending = session.start();
	const signal = await widgetReady.promise;

	// Simulate the browser revoking/ending the track while the user is solving Turnstile.
	opened.track.readyState = "ended";
	opened.track.dispatchEvent(new Event("ended"));
	await manual.advance(Duration.secs(1));
	await pending;
	expect(signal.aborted).toBe(true);
	expect(session.state.peek()).toBe("idle");
	expect(session.outcome.peek()).toBe("microphone");
});

test("/voice/token timeout, refusal, and abort during minting each close the microphone", async () => {
	using _error = spyOn(console, "error").mockImplementation(() => {});

	// 1. Token 10 s timeout
	const timedOut = micStream();
	getUserMedia.mockResolvedValueOnce(timedOut.stream);
	let signal: AbortSignal | undefined;
	spyOn(globalThis, "fetch").mockImplementationOnce(((_url: unknown, init?: RequestInit) => {
		signal = init?.signal ?? undefined;
		return new Promise<Response>((_resolve, reject) => {
			signal?.addEventListener("abort", () => reject(signal?.reason), { once: true });
		});
	}) as unknown as typeof fetch);
	const session = createSession();
	await until(() => session.agent.peek());
	const p1 = session.start();
	await until(() => session.state.peek() === "minting" && signal);
	await manual.advance(Duration.secs(10));
	await p1;
	expect(session.outcome.peek()).toBe("unavailable");
	await Promise.resolve();
	expect(timedOut.stopped()).toBe(1);

	// 2. Token HTTP 429 refusal
	const refused = micStream();
	getUserMedia.mockResolvedValueOnce(refused.stream);
	spyOn(globalThis, "fetch").mockResolvedValueOnce(Response.json({ error: "rate_limited" }, { status: 429 }));
	await session.start();
	expect(session.outcome.peek()).toBe("rate_limited");
	await Promise.resolve();
	expect(refused.stopped()).toBe(1);

	// 3. Abort during minting
	const aborted = micStream();
	getUserMedia.mockResolvedValueOnce(aborted.stream);
	let abortSignal: AbortSignal | undefined;
	spyOn(globalThis, "fetch").mockImplementationOnce(((_url: unknown, init?: RequestInit) => {
		abortSignal = init?.signal ?? undefined;
		return new Promise<Response>((_resolve, reject) => {
			abortSignal?.addEventListener("abort", () => reject(abortSignal?.reason), { once: true });
		});
	}) as unknown as typeof fetch);
	const p3 = session.start();
	await until(() => session.state.peek() === "minting" && abortSignal);
	session.stop();
	await p3;
	await Promise.resolve();
	expect(aborted.stopped()).toBe(1);
});

test("agent becoming busy after minting closes the microphone before dialing", async () => {
	const { connection, origin } = lend();
	cleanups.push(() => origin.close());
	const track = origin.route(Net.Path.from(STATUS)).broadcast.createTrack("status");
	if (!track) throw new Error("duplicate status track");
	const producer = new Json.Snapshot.Producer({ track });
	producer.update({ active: 0, max: 4, busy: false, budget_exhausted: false, max_duration_secs: 300 }, START);

	const opened = micStream();
	getUserMedia.mockResolvedValueOnce(opened.stream);
	const session = createSession({
		connection,
		challenge: async () => {
			producer.update({ active: 4, max: 4, busy: true, budget_exhausted: false, max_duration_secs: 300 }, START);
			await until(() => session.agent.peek()?.busy === true);
			return "passed";
		},
	});
	await until(() => session.agent.peek()?.busy === false);
	await session.start();
	expect(session.state.peek()).toBe("idle");
	expect(session.outcome.peek()).toBe("busy");
	expect(CallConnection.last).toBeUndefined();
	await Promise.resolve();
	expect(opened.stopped()).toBe(1);
});
