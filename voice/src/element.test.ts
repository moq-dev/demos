import { afterEach, expect, mock, spyOn, test } from "bun:test";
import { transformAsync } from "@babel/core";
import * as Json from "@moq/json";
import { Net } from "@moq/publish";
import { lend, scroll, shadowed, tokens } from "@moq-demos/ui/test-dom";
import { STATUS } from "./lib";

// Vite compiles the JSX with Solid's preset, so compile it the same way here.
await Bun.plugin({
	name: "solid",
	setup(build) {
		build.onLoad({ filter: /voice\/src\/.*\.tsx$/ }, async ({ path }) => {
			const result = await transformAsync(await Bun.file(path).text(), {
				filename: path,
				configFile: false,
				babelrc: false,
				presets: ["babel-preset-solid"],
				parserOpts: { plugins: ["jsx", "typescript"] },
			});
			return { contents: result?.code ?? "", loader: "ts" };
		});
	},
});

const getUserMedia = mock(async () => {
	throw new DOMException("refused", "NotAllowedError");
});
Object.defineProperty(navigator, "mediaDevices", {
	value: Object.assign(new EventTarget(), { getUserMedia, enumerateDevices: async () => [] }),
	configurable: true,
});
window.location.href = "https://voice.example/";
Object.assign(window, { isSecureContext: true });
Object.assign(globalThis, { AudioWorkletNode: class {} });

const dialed: string[] = [];
const dial = class {
	constructor(url: string | URL) {
		dialed.push(String(url));
		throw new Error("no network in tests");
	}
};
Object.assign(globalThis, { WebSocket: dial, WebTransport: dial });

const { default: MoqVoice } = await import("./element.tsx");

afterEach(() => {
	document.body.replaceChildren();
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
	Object.assign(connection, { viewers: new Net.Signals.Signal(undefined), sample: new Net.Signals.Signal(undefined) });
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
	return { el, find };
}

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

test("a relay without a project cannot offer a call even when the agent is available", () => {
	const { el, find } = open();
	el.connection.url.set(new URL("https://relay.example.com/"));
	scroll(el, true);
	expect(find<HTMLButtonElement>(".voice__start")?.disabled).toBe(true);
	expect(find("[role=status]")?.textContent).toContain("isn't set up");
	expect(getUserMedia).not.toHaveBeenCalled();
});

test("a cross-origin token endpoint idles the stage until corrected", () => {
	const { el, find } = open();
	scroll(el, true);
	expect(() => el.setAttribute("token-url", "https://other.example/token")).toThrow();
	expect(find(".voice")).toBeNull();
	el.setAttribute("token-url", "/custom");
	expect(find(".voice")).not.toBeNull();
	expect(getUserMedia).not.toHaveBeenCalled();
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
	expect(getUserMedia).toHaveBeenCalledTimes(1);
	expect(find(".voice__stop")).not.toBeNull();
	await until(() => find(".voice__failed"));
	expect(find("[role=status]")?.textContent).toContain("No microphone access");
});

test("leaving the screen mid-call tells the agent before the call's elements go", async () => {
	const sent: string[] = [];
	const append = spyOn(Json.Stream.Producer.prototype, "append").mockImplementation((record) => {
		sent.push((record as { type: string }).type);
	});
	const fetched = spyOn(globalThis, "fetch").mockImplementation((async () =>
		Response.json({ project: "kit", id: "a".repeat(16), token: "token" })) as unknown as typeof fetch);
	getUserMedia.mockImplementationOnce(async () => ({ getTracks: () => [] }) as never);
	window.turnstile = {
		render: (_container, { callback }) => {
			queueMicrotask(() => callback("passed"));
			return "widget";
		},
		remove: () => {},
	};
	try {
		const { el, find } = open();
		el.connection.url.set(new URL("https://relay.example.com/kit/?jwt=old&stale=1#old"));
		el.setAttribute("token-url", "/custom");
		scroll(el, true);
		(await until(() => find<HTMLButtonElement>(".voice__start:not(:disabled)"))).click();
		await until(() => sent.includes("client-ready"));
		expect(String(fetched.mock.calls[0]?.[0])).toBe("https://voice.example/custom");
		expect(find<HTMLElementTagNameMap["moq-publish"]>("moq-publish")?.url?.href).toBe(
			"https://relay.example.com/kit?jwt=token",
		);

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

test("the element takes the page's tokens and shadows none", () => {
	document.body.innerHTML = `<moq-voice></moq-voice><div style="--color-bg: #0f172a; --color-accent: #22c55e"><moq-voice></moq-voice></div>`;
	const [alone, branded] = document.querySelectorAll("moq-voice");
	expect(shadowed(alone)).toEqual([]);
	expect(tokens(alone)).toMatchObject({ "--color-bg": "#06121f", "--color-accent": "#6de3ff" });
	expect(tokens(branded)).toMatchObject({ "--color-bg": "#0f172a", "--color-accent": "#22c55e" });
});
