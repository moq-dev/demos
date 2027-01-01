import { afterEach, beforeEach, expect, test } from "bun:test";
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

test("a full element plays whenever it is in a document", () => {
	const demo = add('url="https://relay.example.com/demo"');
	expect(demo.url?.href).toBe("https://relay.example.com/demo");
	expect(dialing(demo)).toBe(true);
	expect(stage?.compact).toBe(false);
	expect(stage?.connection).not.toBe(demo.connection);
	expect(stage?.connection.url.peek()?.href).toBe(demo.url?.href);

	demo.remove();
	expect(dialing(demo)).toBe(false);
	document.body.append(demo);
	expect(dialing(demo)).toBe(true);
	expect(log).toEqual(["play", "stop", "play"]);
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

	// Neither the url attribute nor idling reaches it.
	demo.setAttribute("url", "https://relay.example.com/demo");
	demo.paused = true;
	demo.paused = false;
	demo.remove();
	await yieldNow();
	expect([lent.enabled.peek(), lent.url.peek(), lent.closed.peek()]).toEqual([false, url, undefined]);

	document.body.append(demo);
	demo.connection = undefined;
	expect(stage?.connection.url.peek()?.href).toBe(own.url.peek()?.href);
	expect(own.enabled.peek()).toBe(true);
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
