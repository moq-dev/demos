import { afterEach, expect, mock, spyOn, test } from "bun:test";
import * as Json from "@moq/json";
import { Net } from "@moq/publish";
import { hideTab, lend, scroll } from "../../shared/test/test-dom.ts";
import { STATUS } from "./lib";

const page = (window as unknown as { happyDOM: { setURL(url: string): void } }).happyDOM;
page.setURL("https://example.com/");

function micStream() {
	const track = Object.assign(new EventTarget(), {
		kind: "audio",
		readyState: "live" as "live" | "ended",
		getSettings: () => ({ deviceId: "mic", sampleRate: 48_000, channelCount: 1 }),
		stop() {
			this.readyState = "ended";
		},
	});
	return { getTracks: () => [track], getAudioTracks: () => [track] } as unknown as MediaStream;
}

const getUserMedia = mock<() => Promise<MediaStream>>(async () => {
	throw new DOMException("refused", "NotAllowedError");
});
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

const dialed: string[] = [];
const dial = class extends EventTarget {
	constructor(url: string | URL) {
		super();
		dialed.push(String(url));
	}
	close() {}
};
Object.assign(globalThis, { WebSocket: dial, WebTransport: undefined });

const { default: MoqVoice } = await import("./element");

afterEach(() => {
	document.body.replaceChildren();
	hideTab(false);
	getUserMedia.mockClear();
	dialed.length = 0;
});

async function until<T>(read: () => T | undefined | null | false): Promise<T> {
	for (let i = 0; i < 200; i++) {
		const value = read();
		if (value) return value;
		await new Promise((resolve) => setTimeout(resolve, 5));
	}
	throw new Error("never happened");
}

/** An on-screen element whose lent relay says the agent is free. */
function open() {
	const { connection, origin } = lend();
	const track = origin.route(Net.Path.from(STATUS)).broadcast.createTrack("status");
	if (!track) throw new Error("the status track already exists");
	new Json.Snapshot.Producer({ track }).update(
		{ active: 0, max: 4, busy: false, budget_exhausted: false, max_duration_secs: 300 },
		Net.Time.Timestamp.unscaled(0n),
	);
	document.body.innerHTML = `<moq-voice site-key="key"></moq-voice>`;
	const el = document.querySelector("moq-voice");
	if (!(el instanceof MoqVoice)) throw new Error("the element was not upgraded");
	el.connection = connection;
	const find = <T extends HTMLElement = HTMLElement>(selector: string) => el.shadowRoot?.querySelector<T>(selector);
	return { el, find, track };
}

test("voice properties mirror the page's settings and full layout can be selected", () => {
	const { el } = open();
	expect(el.siteKey).toBe("key");
	el.siteKey = "other";
	el.tokenUrl = "/token";
	expect(el.tokenUrl).toBe("https://example.com/token");
	expect(el.getAttribute("site-key")).toBe("other");
	expect(el.getAttribute("token-url")).toBe("/token");
	el.removeAttribute("token-url");
	expect(el.tokenUrl).toBeUndefined();
	el.compact = false;
	expect(el.hasAttribute("compact")).toBe(false);
});

test("status follows the lent origin directly and stops with the stage", async () => {
	const { el, find, track } = open();
	scroll(el, true);
	await until(() => find(".voice__start:not(:disabled)"));
	expect(find("moq-watch")).toBeNull();
	expect(track.demand().wanted.peek()).toBe(true);
	scroll(el, false);
	await until(() => !track.demand().wanted.peek());
	expect(dialed).toEqual([]);
});

test("the stage idles off screen, and shows where the audio goes before a call can start", () => {
	const { el, find } = open();
	expect(el.compact).toBe(true);
	expect(find(".voice")).toBeNull();

	scroll(el, true);
	expect(find(".voice__start")?.textContent).toBe("Start talking");
	expect(find(".voice__privacy")?.textContent).toContain("Deepgram");
	expect(find(".buffer-lead")?.textContent).toContain("+0.0s buffered ahead");
	scroll(el, false);
	expect(find(".voice")).toBeNull();
	// The bot check's slot leaves with the player.
	expect(el.children).toHaveLength(0);
});

test("only a click on Start asks for the microphone", async () => {
	const { el, find } = open();
	scroll(el, true);
	const start = await until(() => find<HTMLButtonElement>(".voice__start:not(:disabled)"));
	expect(find("[role=status]")?.textContent).toContain("Needs your microphone");
	expect(getUserMedia).not.toHaveBeenCalled();
	// The agent's status came over the lent connection alone.
	expect(dialed).toEqual([]);

	start.click();
	expect(find(".voice__stop")).not.toBeNull();
	await until(() => find(".voice__failed"));
	expect(getUserMedia).toHaveBeenCalledTimes(1);
	expect(find("[role=status]")?.textContent).toContain("No microphone access");
});

test("leaving the screen mid-call tells the agent before the call's elements go", async () => {
	const sent: string[] = [];
	const append = spyOn(Json.Stream.Producer.prototype, "append").mockImplementation((record) => {
		sent.push((record as { type: string }).type);
	});
	const fetched = spyOn(globalThis, "fetch").mockImplementation((async () =>
		Response.json({ project: "kit", id: "a".repeat(16), token: "token" })) as unknown as typeof fetch);
	getUserMedia.mockImplementationOnce(async () => micStream());
	window.turnstile = {
		render: (_container, { callback }) => {
			queueMicrotask(() => callback("passed"));
			return "widget";
		},
		remove: () => {},
	};
	try {
		const { el, find } = open();
		scroll(el, true);
		(await until(() => find<HTMLButtonElement>(".voice__start:not(:disabled)"))).click();
		await until(() => sent.includes("client-ready"));
		expect(sent).toEqual(["client-ready"]);
		expect(find("moq-watch, moq-publish")).toBeNull();

		scroll(el, false);
		expect(sent.at(-1)).toBe("session-ending");
	} finally {
		append.mockRestore();
		fetched.mockRestore();
		window.turnstile = undefined;
	}
});

test("a page that sets up no relay or site key offers no call", () => {
	document.body.innerHTML = "<moq-voice></moq-voice>";
	const el = document.querySelector("moq-voice");
	if (!el) throw new Error("the element did not render");
	scroll(el, true);
	expect(el.shadowRoot?.querySelector<HTMLButtonElement>(".voice__start")?.disabled).toBe(true);
	expect(el.shadowRoot?.querySelector("[role=status]")?.textContent).toContain("isn't set up");
});

test("the full layout runs off screen on a lent connection, with a transcript, and pausing clears it", () => {
	const { connection, origin } = lend();
	const el = new MoqVoice();
	el.setAttribute("full", "");
	el.siteKey = "test";
	el.connection = connection;
	document.body.append(el);
	expect(el.compact).toBe(false);
	expect(el.connection).toBe(connection);
	expect(el.shadowRoot?.querySelector("[aria-label=Transcript]")).not.toBeNull();
	expect(el.shadowRoot?.querySelectorAll(".transcript ul li")).toHaveLength(6);
	expect(el.shadowRoot?.querySelector("moq-watch, moq-publish")).toBeNull();
	expect(el.querySelector("[slot=challenge]")).not.toBeNull();
	el.paused = true;
	expect(el.shadowRoot?.querySelector(".voice")).toBeNull();
	expect(el.children).toHaveLength(0);
	el.paused = false;
	el.removeAttribute("full");
	expect(el.compact).toBe(true);
	scroll(el, true);
	expect(el.shadowRoot?.querySelector(".transcript")).toBeNull();
	el.remove();
	expect(origin.closed.peek()).toBeUndefined();
	expect(dialed).toEqual([]);
	origin.close();
});

test("Turnstile renders in light DOM, and pausing removes the widget before its callback can dial", async () => {
	const { el, find } = open();
	scroll(el, true);
	const rendered = Promise.withResolvers<(token: string) => void>();
	const remove = mock(() => {});
	const fetch = spyOn(globalThis, "fetch");
	getUserMedia.mockImplementationOnce(async () => micStream());
	window.turnstile = {
		render: (container, { callback, sitekey }) => {
			expect(sitekey).toBe("key");
			expect(container.parentElement).toBe(el);
			expect(container.slot).toBe("challenge");
			rendered.resolve(callback);
			return "widget";
		},
		remove,
	};
	try {
		(await until(() => find<HTMLButtonElement>(".voice__start:not(:disabled)"))).click();
		const token = await rendered.promise;
		el.paused = true;
		expect(remove).toHaveBeenCalledWith("widget");
		token("late");
		await Promise.resolve();
		expect(fetch).not.toHaveBeenCalled();
	} finally {
		window.turnstile = undefined;
		fetch.mockRestore();
	}
});

test("the transcript redraws delivery without re-aligning unchanged words and clears after a new call", async () => {
	const { Effect } = await import("@moq/signals");
	const { CallLog } = await import("./call");
	const { mountTranscript } = await import("./transcript");
	const scope = new Effect();
	const root = document.createElement("div");
	const draw = mountTranscript(scope, root);
	const log = new CallLog();
	const turns = [{ who: "ai" as const, text: "Hello", interim: "" }];
	const read = mock(() => "Hello");
	try {
		draw(turns, log, true);
		const word = root.querySelector<HTMLElement>(".turn p span");
		expect(word?.textContent).toBe("Hello");
		log.agentWords.push({
			get text() {
				return read();
			},
			start: 0,
			end: 20,
		});
		log.received(0, 10, false);
		draw(turns, log, true);
		expect(word?.style.backgroundImage).toContain("--_buffered");
		log.playhead(20);
		draw(turns, log, false);
		expect(word?.style.backgroundImage).toContain("--_delivered");
		expect(read).toHaveBeenCalledTimes(1);
		draw([], undefined, false);
		expect(root.querySelector(".turn")).toBeNull();
	} finally {
		scope.close();
	}
});

test("a blocked or cancelled Turnstile load can be retried, even when widget removal throws", async () => {
	const { el, find } = open();
	scroll(el, true);
	const script = () => document.head.querySelector<HTMLScriptElement>('script[src*="turnstile"]');
	// Drive the browser's load events ourselves, without contacting Cloudflare.
	using append = spyOn(document.head, "append").mockImplementation((node) => {
		if (!(node instanceof HTMLScriptElement)) throw new Error("expected a script");
		node.type = "application/octet-stream";
		document.head.appendChild(node);
	});
	const start = async () => {
		getUserMedia.mockImplementationOnce(async () => micStream());
		(await until(() => find<HTMLButtonElement>(".voice__start:not(:disabled)"))).click();
		return until(script);
	};
	const remove = mock(() => {
		throw new Error("widget gone");
	});
	try {
		const blocked = await start();
		blocked.dispatchEvent(new Event("load"));
		await until(() => find(".voice__failed"));
		expect(blocked.isConnected).toBe(false);
		const cancelled = await start();
		find<HTMLButtonElement>(".voice__stop")?.click();
		await until(() => !cancelled.isConnected);
		const loaded = await start();
		expect(append).toHaveBeenCalledTimes(3);
		const rendered = Promise.withResolvers<void>();
		window.turnstile = {
			render: () => {
				rendered.resolve();
				return "widget";
			},
			remove,
		};
		loaded.dispatchEvent(new Event("load"));
		await rendered.promise;
		el.paused = true;
		expect(remove).toHaveBeenCalledWith("widget");
		expect(dialed).toEqual([]);
	} finally {
		script()?.remove();
		window.turnstile = undefined;
	}
});

test("a failed stage mount closes the session and removes its challenge slot", async () => {
	const { VoiceSession } = await import("./session");
	const { el, track } = open();
	using close = spyOn(VoiceSession.prototype, "close");
	using _ = spyOn(await import("./stage"), "mountStage").mockImplementationOnce(() => {
		throw new Error("cannot mount SVG");
	});
	expect(() => scroll(el, true)).toThrow("cannot mount SVG");
	expect(close).toHaveBeenCalledTimes(1);
	expect(el.children).toHaveLength(0);
	expect(track.demand().wanted.peek()).toBe(false);
});

test("a full voice call carries on in a hidden tab and starts in a hidden tab, while compact idles", async () => {
	const sent: string[] = [];
	const append = spyOn(Json.Stream.Producer.prototype, "append").mockImplementation((record) => {
		sent.push((record as { type: string }).type);
	});
	const fetched = spyOn(globalThis, "fetch").mockImplementation((async () =>
		Response.json({ project: "kit", id: "b".repeat(16), token: "token" })) as unknown as typeof fetch);
	window.turnstile = {
		render: (_container, { callback }) => {
			queueMicrotask(() => callback("passed"));
			return "widget";
		},
		remove: () => {},
	};
	try {
		// Tab starts hidden: full voice mounts and follows status; compact stays idle.
		hideTab(true);
		const { el, find, track } = open();
		scroll(el, true);
		expect(find(".voice")).toBeNull();
		expect(track.demand().wanted.peek()).toBe(false);

		el.setAttribute("full", "");
		const start = await until(() => find<HTMLButtonElement>(".voice__start:not(:disabled)"));
		expect(track.demand().wanted.peek()).toBe(true);

		hideTab(false);
		getUserMedia.mockImplementationOnce(async () => ({ getTracks: () => [] }) as never);
		getUserMedia.mockImplementationOnce(() => new Promise<never>(() => {}));
		start.click();
		await until(() => sent.includes("client-ready"));
		expect(sent).toEqual(["client-ready"]);

		// Hiding and showing the tab keeps the full-mode call alive.
		hideTab(true);
		expect(sent).toEqual(["client-ready"]);
		expect(find(".voice__stop")).not.toBeNull();
		hideTab(false);
		expect(sent).toEqual(["client-ready"]);

		// Switching to compact while hidden ends the call.
		hideTab(true);
		el.compact = true;
		expect(sent.at(-1)).toBe("session-ending");
		expect(find(".voice")).toBeNull();
	} finally {
		append.mockRestore();
		fetched.mockRestore();
		window.turnstile = undefined;
	}
});
