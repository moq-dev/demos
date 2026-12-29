import { afterEach, beforeEach, expect, test } from "bun:test";
import { type Installed, yieldNow } from "@moq/clock";
import { Manual } from "@moq/clock/test";
import * as Moq from "@moq/net";
import type { Stage } from "./embed.ts";
import { hideTab, scroll, shadowed, tokens } from "./test-dom.ts";

const { default: css } = await import("./embed.css?inline");
const { EMBED_ATTRIBUTES, EmbedElement } = await import("./embed.ts");

const log: string[] = [];
let stage: Stage | undefined;

class Demo extends EmbedElement {
	static observedAttributes = [...EMBED_ATTRIBUTES, "name"];

	constructor() {
		super({
			name: "Demo",
			css,
			connect: (enabled) => new Moq.Connection({ enabled }),
			play: (at) => {
				stage = at;
				log.push("play");
				return () => {
					// Whatever the player publishes ends before the connection carrying it.
					log.push(this.connection.enabled.peek() ? "stop" : "cut off");
				};
			},
		});
	}

	override refuse(name: string, refused: boolean): void {
		super.refuse(name, refused);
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
	expect(stage).toMatchObject({ connection: demo.connection, compact: false });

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
	expect(stage?.connection).toBe(lent);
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
	expect(stage?.connection).toBe(own);
	expect(own.enabled.peek()).toBe(true);
	lent.close();
});

test("the page's own disable survives idling, and an invalid attribute idles", () => {
	const demo = add();
	demo.refuse("name", true);
	expect(dialing(demo)).toBe(false);
	demo.refuse("name", false);
	expect(dialing(demo)).toBe(true);

	demo.connection.enabled.set(false);
	demo.paused = true;
	demo.paused = false;
	expect(dialing(demo)).toBe(false);
	demo.connection.enabled.set(true);
	expect(dialing(demo)).toBe(true);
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
