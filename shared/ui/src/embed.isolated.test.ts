import { afterEach, beforeEach, expect, spyOn, test } from "bun:test";
import { type Installed, yieldNow } from "@moq/clock";
import { Manual } from "@moq/clock/test";
import * as Moq from "@moq/net";
import { hideTab, scroll, shadowed, tokens } from "../../test/test-dom.ts";
import type { EmbedProps, Stage } from "./embed.ts";

const { Attr, EMBED_ATTRIBUTES, EmbedElement } = await import("./embed.ts");

const log: string[] = [];
let stage: Stage | undefined;

const attributes = {
	channel: Attr.path("demo"),
	label: Attr.string((value) => {
		if (!value.trim()) throw new Error("empty label");
	}),
};

class Demo extends EmbedElement<typeof attributes> {
	static observedAttributes: string[] = [...EMBED_ATTRIBUTES, ...Object.keys(attributes)];

	constructor(options: Partial<EmbedProps<typeof attributes>> = {}) {
		super({
			name: "Demo",
			css: "",
			attributes,
			connect: (enabled) => new Moq.Connection({ enabled }),
			play: (at) => {
				stage = at;
				log.push("play");
				return () => {
					// Whatever the player publishes ends before the connection carrying it.
					log.push(this.connection.enabled.peek() ? "stop" : "cut off");
				};
			},
			...options,
		});
	}

	get channel() {
		return this.values.channel.peek();
	}

	set channel(value: string | undefined) {
		this.setValue("channel", value);
	}

	set label(value: string | undefined) {
		this.setValue("label", value);
	}
}
customElements.define("x-demo", Demo);

let installed: Installed;
beforeEach(() => {
	installed = new Manual().install();
});
afterEach(() => {
	document.body.replaceChildren();
	hideTab(false);
	log.length = 0;
	stage = undefined;
	installed.close();
});

function add(attributes = "", parent: Element = document.body): Demo {
	parent.insertAdjacentHTML("beforeend", `<x-demo ${attributes}></x-demo>`);
	const element = parent.querySelector("x-demo");
	if (!(element instanceof Demo)) throw new Error("the element was not upgraded");
	return element;
}

const dialing = (demo: Demo) => demo.connection.enabled.peek();
const button = (demo: Demo) => demo.shadowRoot?.querySelector<HTMLButtonElement>(".embed__play");

test("a full element plays in a visible tab, parks when hidden, and respects tabs that start hidden", () => {
	const demo = add('url="https://relay.example.com/demo"');
	expect(demo.url?.href).toBe("https://relay.example.com/demo");
	expect(dialing(demo)).toBe(true);
	expect(stage?.compact).toBe(false);
	expect(stage?.connection).not.toBe(demo.connection);
	expect(stage?.connection.url.peek()?.href).toBe(demo.url?.href);

	hideTab(true);
	expect(dialing(demo)).toBe(false);
	hideTab(false);
	expect(dialing(demo)).toBe(true);

	demo.remove();
	expect(dialing(demo)).toBe(false);
	// Attaching while the tab is already hidden stays parked until shown.
	hideTab(true);
	document.body.append(demo);
	expect(dialing(demo)).toBe(false);
	hideTab(false);
	expect(dialing(demo)).toBe(true);
	expect(log).toEqual(["play", "stop", "play", "stop", "play"]);
});

test("a compact element is idle until it is on screen in a visible tab", () => {
	const demo = add("compact");
	expect([dialing(demo), log.length]).toEqual([false, 0]);

	scroll(demo, true);
	expect(dialing(demo)).toBe(true);
	expect(stage?.compact).toBe(true);
	hideTab(true);
	expect(dialing(demo)).toBe(false);
	hideTab(false);
	expect(dialing(demo)).toBe(true);
	scroll(demo, false);
	expect(dialing(demo)).toBe(false);
	expect(log).toEqual(["play", "stop", "play", "stop"]);

	// What was on screen says nothing about where the element lands next.
	scroll(demo, true);
	demo.remove();
	document.body.append(demo);
	expect(dialing(demo)).toBe(false);
});

test("a paused element waits for its play button, and pausing stops it", () => {
	const demo = add("compact paused");
	scroll(demo, true);
	expect([dialing(demo), log.length]).toEqual([false, 0]);
	expect(button(demo)?.ariaLabel).toBe("Play Demo");

	button(demo)?.click();
	expect(demo.hasAttribute("paused")).toBe(false);
	expect(dialing(demo)).toBe(true);
	expect(button(demo)).toBeNull();

	demo.paused = true;
	expect(dialing(demo)).toBe(false);
	expect(button(demo)).not.toBeNull();
	expect(log).toEqual(["play", "stop"]);
});

test("a lent connection is played over but never touched", async () => {
	const lent = new Moq.Connection({ enabled: false });
	const url = new URL("https://relay.example.com/kit");
	lent.url.set(url);
	const demo = add();
	const own = demo.connection;
	expect(own.enabled.peek()).toBe(true);

	demo.connection = lent;
	expect(demo.connection).toBe(lent);
	const borrowed = stage?.connection;
	if (!borrowed) throw new Error("no player");
	expect(Object.isFrozen(borrowed)).toBe(true);
	expect(borrowed).not.toBe(lent);
	// These are rejected both by the type checker and at runtime.
	// @ts-expect-error The host owns the connection.
	expect(() => borrowed.close()).toThrow();
	// @ts-expect-error Only the host can disable it.
	expect(() => borrowed.enabled.set(false)).toThrow();
	// @ts-expect-error Only the host can retarget it.
	expect(() => borrowed.url.set(undefined)).toThrow();
	expect("retry" in borrowed || "tokens" in borrowed || "set" in borrowed.origin).toBe(false);
	borrowed.url.peek()?.searchParams.set("changed", "yes");
	expect(lent.url.peek()?.href).toBe("https://relay.example.com/kit");
	expect(borrowed.viewers.peek()).toBe(lent.viewers.peek());
	expect(borrowed.allocator.peek()).toBe(lent.allocator.peek());
	await yieldNow();
	const changed = borrowed.url.changed();
	lent.url.set(new URL("https://relay.example.com/other"));
	await yieldNow();
	expect((await changed)?.pathname).toBe("/other");
	lent.url.set(url);
	expect(own.enabled.peek()).toBe(false);
	expect(own.closed.peek()).toBeNull();

	// Neither the url attribute nor idling reaches it.
	demo.setAttribute("url", "https://relay.example.com/demo");
	demo.paused = true;
	demo.paused = false;
	demo.remove();
	await yieldNow();
	expect([lent.enabled.peek(), lent.url.peek(), lent.closed.peek()]).toEqual([false, url, undefined]);

	document.body.append(demo);
	demo.connection = undefined;
	expect(demo.connection).not.toBe(lent);
	expect(demo.connection).not.toBe(own);
	expect(stage?.connection.url.peek()?.href).toBe("https://relay.example.com/demo");
	expect(demo.connection.url.peek()?.href).toBe("https://relay.example.com/demo");
	expect(demo.connection.enabled.peek()).toBe(true);
	lent.close();
});

test("the page's own disable survives idling and attribute repairs", () => {
	const demo = add();
	demo.connection.enabled.set(false);
	expect(() => {
		demo.channel = "/bad";
	}).toThrow();
	demo.channel = "valid";
	demo.paused = true;
	demo.paused = false;
	expect(dialing(demo)).toBe(false);
	demo.connection.enabled.set(true);
	expect(dialing(demo)).toBe(true);
});

test("a throwing player leaves no connection dialing", () => {
	const demo = new Demo({
		play: () => {
			throw new Error("mount failed");
		},
	});
	expect(() => demo.connectedCallback()).toThrow("mount failed");
	expect(dialing(demo)).toBe(false);
	demo.disconnectedCallback();
});

test("URL errors idle before reaching the caller, and clearing or repairing resumes", () => {
	const demo = add();
	expect(() => {
		demo.url = "bad";
	}).toThrow();
	expect(dialing(demo)).toBe(false);
	expect(log).toEqual(["play", "stop"]);
	demo.url = undefined;
	expect(dialing(demo)).toBe(true);
	expect(() => demo.attributeChangedCallback("url", null, "bad")).toThrow();
	expect(dialing(demo)).toBe(false);
	demo.setAttribute("url", "https://relay.example.com/test");
	expect(demo.connection.url.peek()?.pathname).toBe("/test");
	expect(dialing(demo)).toBe(true);
});

test("properties and attributes share validation, with each refusal cleared independently", () => {
	const demo = add('channel="first"');
	expect(() => {
		demo.channel = "/bad";
	}).toThrow();
	expect(demo.channel).toBe("first");
	expect(dialing(demo)).toBe(false);
	expect(() => demo.attributeChangedCallback("label", null, "")).toThrow("empty label");
	demo.setAttribute("channel", "next");
	expect(demo.channel).toBe("next");
	expect(dialing(demo)).toBe(false);
	demo.label = "ok";
	expect(demo.getAttribute("label")).toBe("ok");
	expect(dialing(demo)).toBe(true);
	expect(() => {
		demo.label = " ";
	}).toThrow("empty label");
	expect(dialing(demo)).toBe(false);
	demo.removeAttribute("label");
	expect(dialing(demo)).toBe(true);
	expect(() => demo.attributeChangedCallback("channel", "next", "/bad")).toThrow();
	expect(dialing(demo)).toBe(false);
	demo.removeAttribute("channel");
	expect(demo.channel).toBe("demo");
	expect(demo.hasAttribute("channel")).toBe(false);
	expect(dialing(demo)).toBe(true);
});

for (const missing of ["paused", "channel"]) {
	test(`omitting ${missing} from observedAttributes fails at construction`, () => {
		class Incomplete extends Demo {
			static override observedAttributes = Demo.observedAttributes.filter((name) => name !== missing);
		}
		customElements.define(`x-no-${missing}`, Incomplete);
		expect(() => new Incomplete()).toThrow(`"${missing}" in observedAttributes`);
	});
}

test("demo styles cannot redeclare host tokens, even with comments between tokens", () => {
	expect(() => new Demo({ css: ":host{--color-bg:red}" })).toThrow("--color-bg");
	expect(() => new Demo({ css: "p { --font-sans /* test */ : serif }" })).toThrow("--font-sans");
	const demo = new Demo({ css: "/* --color-bg: red;\n --font-sans: serif */ p { color: var(--color-ink) }" });
	document.body.append(demo);
	expect(shadowed(demo)).toEqual([]);
	expect(demo.shadowRoot?.querySelector("style")?.textContent).toMatch(/--_bg:[\s\S]*p \{ color:/);
});

test("compact-only keeps the stage and its visibility gate through attempts at full layout", () => {
	const demo = new Demo({ layout: "compact-only" });
	document.body.append(demo);
	demo.compact = false;
	demo.removeAttribute("compact");
	demo.setAttribute("full", "");
	expect(demo.compact).toBe(true);
	expect(demo.hasAttribute("compact")).toBe(true);
	expect(dialing(demo)).toBe(false);
	scroll(demo, true);
	expect(stage?.compact).toBe(true);
});

test("compact-default reflects its default and supports full layout before and after attach", () => {
	const demo = new Demo({ layout: "compact-default" });
	document.body.append(demo);
	expect(demo.hasAttribute("compact")).toBe(true);
	expect(dialing(demo)).toBe(false);
	demo.setAttribute("full", "");
	expect(stage?.compact).toBe(false);
	expect(demo.hasAttribute("compact")).toBe(false);
	demo.removeAttribute("full");
	expect(dialing(demo)).toBe(false);
	demo.remove();
	demo.compact = false;
	document.body.append(demo);
	expect(demo.compact).toBe(false);
	expect(dialing(demo)).toBe(true);
	demo.compact = true;
	expect(demo.hasAttribute("full")).toBe(false);
	expect(dialing(demo)).toBe(false);
	const full = new Demo({ layout: "compact-default" });
	full.setAttribute("full", "");
	document.body.append(full);
	expect(dialing(full)).toBe(true);
	expect(full.hasAttribute("compact")).toBe(false);
	full.removeAttribute("compact");
	full.setAttribute("compact", "");
	expect(full.compact).toBe(true);
	expect(full.hasAttribute("full")).toBe(false);
});

test("the page's tokens replace Midnight Tide inside the shadow root", () => {
	const alone = add();
	expect(tokens(alone)).toMatchObject({ "--color-bg": "#06121f", "--color-accent": "#6de3ff" });
	expect(shadowed(alone)).toEqual([]);

	const branded = document.createElement("div");
	branded.style.cssText = "--color-bg: #0f172a; --color-accent: #22c55e; --font-sans: Brand";
	document.body.append(branded);
	expect(tokens(add("", branded))).toEqual({
		"--color-bg": "#0f172a",
		"--color-accent": "#22c55e",
		"--font-sans": "Brand",
	});
});

test("a paused update keeps the stylesheet and focused button until disconnect", () => {
	const demo = add("compact paused");
	const style = demo.shadowRoot?.firstChild;
	const play = button(demo);
	play?.focus();
	scroll(demo, true);
	demo.label = "new";
	hideTab(true);
	expect(button(demo)).toBe(play);
	expect(demo.shadowRoot?.activeElement).toBe(play);
	expect(demo.shadowRoot?.firstChild).toBe(style);
	demo.remove();
	expect(demo.shadowRoot?.childNodes.length).toBe(0);
});

test("a throwing stop still idles the connection, clears player DOM and permits a restart", () => {
	const demo = new Demo({
		play: ({ root }) => {
			root.append(document.createElement("video"));
			return () => {
				throw new Error("stop failed");
			};
		},
	});
	demo.connectedCallback();
	for (let i = 0; i < 2; i++) {
		expect(dialing(demo)).toBe(true);
		expect(() => demo.disconnectedCallback()).toThrow("stop failed");
		expect(dialing(demo)).toBe(false);
		expect(demo.shadowRoot?.childNodes.length).toBe(0);
		if (!i) demo.connectedCallback();
	}
	demo.connection.close();
});

test("a failed stop while pausing still renders a working play button", () => {
	let fail = true;
	const demo = new Demo({
		play: () => () => {
			if (fail) {
				fail = false;
				throw new Error("stop failed");
			}
		},
	});
	document.body.append(demo);
	expect(() => demo.setAttribute("paused", "")).toThrow("stop failed");
	expect(dialing(demo)).toBe(false);
	button(demo)?.click();
	expect(dialing(demo)).toBe(true);
});

test("writes during mount and stop cannot overlap players or mount with stale settings", () => {
	const lent = new Moq.Connection({ enabled: false });
	const demo = new Demo({
		play: ({ root }) => {
			log.push("play");
			demo.label = "mounted";
			root.append(document.createElement("video"));
			return () => {
				log.push("stopping");
				demo.label = "stopped";
				if (demo.connection === lent) demo.connection = undefined;
				log.push("stopped");
			};
		},
	});
	document.body.append(demo);
	demo.connection = lent;
	expect(dialing(demo)).toBe(true);
	expect(log).toEqual(["play", "stopping", "stopped", "play"]);
	demo.remove();
	expect(demo.shadowRoot?.childNodes.length).toBe(0);
	expect(log.slice(4)).toEqual(["stopping", "stopped"]);
	lent.close();
});

test("full wins on HTML upgrade, but the last detached layout write wins after construction", () => {
	const tag = "x-layout-upgrade";
	document.body.innerHTML = `<${tag} full compact></${tag}><${tag} compact full></${tag}>`;
	class Compact extends Demo {
		constructor() {
			super({ layout: "compact-default" });
		}
	}
	customElements.define(tag, Compact);
	for (const element of document.querySelectorAll<Compact>(tag)) {
		expect(element.compact).toBe(false);
		expect(element.hasAttribute("compact")).toBe(false);
		expect(dialing(element)).toBe(true);
	}
	const detached = new Compact();
	detached.setAttribute("full", "");
	detached.setAttribute("compact", "");
	expect(detached.compact).toBe(true);
	expect(detached.hasAttribute("full")).toBe(false);
	document.body.append(detached);
	expect(dialing(detached)).toBe(false);
});

test("own connection is created lazily and closed on disconnect or replacement", () => {
	const created: Moq.Connection[] = [];
	const lent = new Moq.Connection({ enabled: false });
	const borrowed = new Demo({
		connect: (enabled) => {
			const conn = new Moq.Connection({ enabled });
			created.push(conn);
			return conn;
		},
	});
	borrowed.setAttribute("url", "https://relay.example.com/unused");
	expect(borrowed.url?.href).toBe("https://relay.example.com/unused");
	borrowed.connection = lent;
	document.body.append(borrowed);
	hideTab(true);
	hideTab(false);
	borrowed.paused = true;
	borrowed.paused = false;
	borrowed.remove();
	expect(created).toHaveLength(0);

	// A paused or hidden element does not allocate its own connection until it plays.
	hideTab(true);
	const lazy = new Demo({
		connect: (enabled) => {
			const conn = new Moq.Connection({ enabled });
			created.push(conn);
			return conn;
		},
	});
	lazy.url = "https://relay.example.com/lazy";
	document.body.append(lazy);
	expect(created).toHaveLength(0);
	hideTab(false);
	expect(created).toHaveLength(1);
	expect(created[0].url.peek()?.href).toBe("https://relay.example.com/lazy");
	expect(created[0].enabled.peek()).toBe(true);

	// Disabling the page's own connection survives disconnect + lazy recreation.
	lazy.connection.enabled.set(false);
	lazy.remove();
	expect(created[0].closed.peek()).toBeNull();
	document.body.append(lazy);
	expect(created).toHaveLength(2);
	expect(created[1].url.peek()?.href).toBe("https://relay.example.com/lazy");
	expect(created[1].enabled.peek()).toBe(false);
	lazy.connection.enabled.set(true);
	expect(created[1].enabled.peek()).toBe(true);

	// Replacing with a lent connection closes the own connection cleanly.
	lazy.connection = lent;
	expect(created[1].closed.peek()).toBeNull();
	lazy.remove();
	lent.close();
});

test("re-entrant lending during play closes the replaced own connection after stop", () => {
	const created: Moq.Connection[] = [];
	const lent = new Moq.Connection({ enabled: false });
	let first = true;
	const demo = new Demo({
		connect: (enabled) => {
			const conn = new Moq.Connection({ enabled });
			created.push(conn);
			return conn;
		},
		play: () => {
			log.push("play");
			if (first) {
				first = false;
				demo.connection = lent;
			}
			return () => {
				log.push(created[0]?.closed.peek() === undefined ? "stop-open" : "stop-closed");
			};
		},
	});
	document.body.append(demo);
	expect(created).toHaveLength(1);
	expect(created[0].closed.peek()).toBeNull();
	expect(demo.connection).toBe(lent);
	expect(log).toEqual(["play", "stop-open", "play"]);
	demo.remove();
	lent.close();
});

test("stylesheet token checks are memoized per CSS string", () => {
	const unique = ".memoized-demo-rule { color: var(--_ink); }";
	const scan = spyOn(String.prototype, "matchAll");
	try {
		new Demo({ css: unique });
		const afterFirst = scan.mock.calls.length;
		expect(afterFirst).toBeGreaterThan(0);
		new Demo({ css: unique });
		new Demo({ css: unique });
		expect(scan.mock.calls.length).toBe(afterFirst);
	} finally {
		scan.mockRestore();
	}
});

test("full-layout backgroundAudio keeps static and reactive embeds active in hidden tabs", async () => {
	hideTab(true);
	const always = new Demo({ backgroundAudio: true });
	document.body.append(always);
	expect(dialing(always)).toBe(true);
	expect(log).toEqual(["play"]);
	hideTab(false);
	hideTab(true);
	expect(log).toEqual(["play"]);
	// Switching to compact while hidden immediately parks even with backgroundAudio.
	always.compact = true;
	expect(dialing(always)).toBe(false);
	always.compact = false;
	expect(dialing(always)).toBe(true);
	always.remove();
	expect(log).toEqual(["play", "stop", "play", "stop"]);

	log.length = 0;
	const sound = new Moq.Signals.Signal(false);
	const reactive = new Demo({ backgroundAudio: sound });
	document.body.append(reactive);
	// Tab starts hidden with sound off -> parked.
	expect(dialing(reactive)).toBe(false);
	expect(log).toEqual([]);
	hideTab(false);
	expect(dialing(reactive)).toBe(true);
	expect(log).toEqual(["play"]);

	// Same-turn true -> hide -> false coalesces in Signal without notifying subscribers, yet still parks.
	sound.set(true);
	hideTab(true);
	expect(dialing(reactive)).toBe(true);
	expect(log).toEqual(["play"]);
	sound.set(false);
	await yieldNow();
	expect(dialing(reactive)).toBe(false);
	expect(log).toEqual(["play", "stop"]);

	// Turn sound back on while hidden -> resumes on flush, then turns off after settling -> parks.
	sound.set(true);
	await yieldNow();
	expect(dialing(reactive)).toBe(true);
	expect(log).toEqual(["play", "stop", "play"]);
	sound.set(false);
	await yieldNow();
	expect(dialing(reactive)).toBe(false);
	expect(log).toEqual(["play", "stop", "play", "stop"]);

	// Detached element drops its backgroundAudio subscription.
	reactive.remove();
	expect(dialing(reactive)).toBe(false);
	sound.set(true);
	await yieldNow();
	expect(log).toEqual(["play", "stop", "play", "stop"]);
});

test("visibility, layout, backgroundAudio and connection state machine matches its reference model", async () => {
	const audio = new Moq.Signals.Signal(false);
	const lent = new Moq.Connection({ enabled: false });
	const owned: Moq.Connection[] = [];
	let activePlayers = 0;
	let activeCompact = false;
	let activeConnection: Moq.Connection | undefined;

	const demo = new Demo({
		backgroundAudio: audio,
		connect: (enabled) => {
			const conn = new Moq.Connection({ enabled });
			owned.push(conn);
			return conn;
		},
		play: ({ root, compact }) => {
			expect(activePlayers).toBe(0);
			activePlayers++;
			activeCompact = compact;
			activeConnection = demo.connection;
			root.append(document.createElement("div"));
			return () => {
				expect(activePlayers).toBe(1);
				activePlayers--;
				activeConnection = undefined;
			};
		},
	});

	const model = {
		attached: false,
		paused: false,
		refused: false,
		compact: false,
		intersecting: false,
		hidden: false,
		audio: false,
		lent: false,
	};
	const shouldPlay = () => {
		const visible = model.compact ? model.intersecting && !model.hidden : !model.hidden || model.audio;
		return model.attached && !model.paused && !model.refused && visible;
	};
	const check = () => {
		const playing = shouldPlay();
		expect(activePlayers).toBe(playing ? 1 : 0);
		if (playing) {
			expect(activeCompact).toBe(model.compact);
			expect(activeConnection).toBe(model.lent ? lent : owned.at(-1));
		}
		if (owned.length) {
			const latest = owned.at(-1);
			expect(latest?.enabled.peek()).toBe(playing && !model.lent);
		}
		if (!model.attached) {
			expect(demo.shadowRoot?.childNodes.length ?? 0).toBe(0);
			for (const conn of owned) expect(conn.closed.peek()).toBeNull();
		} else if (model.paused) {
			expect(button(demo)).not.toBeNull();
		}
	};

	// Deterministic pseudo-random walk covering every boolean state dimension and edge transition.
	let seed = 0x5eed1234;
	const next = (max: number) => {
		seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0;
		return seed % max;
	};
	try {
		for (let step = 0; step < 300; step++) {
			switch (next(8)) {
				case 0:
					model.attached = !model.attached;
					if (model.attached) document.body.append(demo);
					else {
						demo.remove();
						model.intersecting = false;
					}
					break;
				case 1:
					model.paused = !model.paused;
					demo.paused = model.paused;
					break;
				case 2:
					model.refused = !model.refused;
					if (model.refused) expect(() => demo.attributeChangedCallback("channel", null, "/bad")).toThrow();
					else demo.removeAttribute("channel");
					break;
				case 3:
					model.compact = !model.compact;
					demo.compact = model.compact;
					if (!model.compact) model.intersecting = false;
					break;
				case 4:
					if (model.attached && model.compact) {
						model.intersecting = !model.intersecting;
						scroll(demo, model.intersecting);
					}
					break;
				case 5:
					model.hidden = !model.hidden;
					hideTab(model.hidden);
					break;
				case 6:
					model.audio = !model.audio;
					audio.set(model.audio);
					await yieldNow();
					break;
				case 7:
					model.lent = !model.lent;
					demo.connection = model.lent ? lent : undefined;
					if (model.lent) {
						for (const conn of owned) expect(conn.closed.peek()).toBeNull();
					}
					break;
			}
			check();
		}
	} finally {
		demo.remove();
		lent.close();
	}
});
