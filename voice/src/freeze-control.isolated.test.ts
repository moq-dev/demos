/** The network freeze through a real VoiceSession and <moq-voice>. Only the call's relay is in memory. */
import { afterEach, beforeEach, expect, mock, spyOn, test } from "bun:test";
import { Duration, type Installed } from "@moq/clock";
import { Manual } from "@moq/clock/test";
import * as Json from "@moq/json";
import * as Publish from "@moq/publish";
import { Signal } from "@moq/signals";
import { lend, scroll } from "../../shared/test/test-dom.ts";
import { agent, parseSessionId, RTVI_TRACK, STATUS, TIMELINE_TRACK } from "./lib";
import type { VoiceSession as Session, VoiceSessionProps } from "./session";

const { Net } = Publish;
const page = (window as unknown as { happyDOM: { setURL(url: string): void } }).happyDOM;
page.setURL("https://example.com/");

const getUserMedia = mock();
Object.defineProperty(navigator, "mediaDevices", {
	value: Object.assign(new EventTarget(), {
		getUserMedia,
		enumerateDevices: async () => [{ kind: "audioinput", deviceId: "mic" }],
	}),
	configurable: true,
});
Object.assign(globalThis, { isSecureContext: true, AudioWorkletNode: class {} });

const ID = parseSessionId("a".repeat(16));
const START = Net.Time.Timestamp.unscaled(0n);

/** The connection a call dials, with an in-memory origin in place of a relay. */
class CallConnection {
	static last?: CallConnection;
	readonly relay = new Net.Origin.Producer();
	readonly origin = new Signal(this.relay);
	readonly allocator = new Signal(undefined);
	closed = false;

	constructor() {
		CallConnection.last = this;
	}

	close() {
		this.closed = true;
		this.relay.close();
	}
}
mock.module("@moq/publish", () => ({ ...Publish, Net: { ...Net, Connection: CallConnection } }));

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
	getUserMedia.mockReset();
	// The probe passes, then the call's own capture stays pending: no audio graph is needed.
	getUserMedia.mockImplementation(() => new Promise<never>(() => {}));
	getUserMedia.mockImplementationOnce(async () => ({ getTracks: () => [] }));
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
function relay() {
	const { connection, origin } = lend();
	cleanups.push(() => origin.close());
	const track = origin.route(Net.Path.from(STATUS)).broadcast.createTrack("status");
	if (!track) throw new Error("the status track already exists");
	new Json.Snapshot.Producer({ track }).update(
		{ active: 0, max: 4, busy: false, budget_exhausted: false, max_duration_secs: 300 },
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
	return { call, messages: new Json.Stream.Producer<Record<string, unknown>>({ track: transcript }) };
}

async function live(props: Partial<VoiceSessionProps> = {}) {
	const session = new VoiceSession({ connection: relay(), challenge: async () => "passed", ...props });
	cleanups.push(() => session.close());
	await until(() => session.agent.peek());
	expect(session.freezeAvailable.peek()).toBe(false);
	expect(session.freeze()).toBe(false);
	void session.start();
	return { session, ...(await pickup(session)) };
}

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
