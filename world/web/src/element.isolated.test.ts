import { afterEach, beforeEach, expect, mock, test } from "bun:test";
import { type Installed, yieldNow } from "@moq/clock";
import { Manual } from "@moq/clock/test";
import type { BorrowedConnection } from "@moq-demos/ui/embed";
import { lend, scroll, shadowed, tokens } from "@moq-demos/ui/test-dom";
import type { World } from "./world.ts";

let installed: Installed;
beforeEach(() => {
	installed = new Manual().install();
});
afterEach(() => {
	document.body.replaceChildren();
	installed.close();
});

// The real view, keeping each world it opens.
const worlds: World[] = [];
const view = await import("./view.ts");
const { mount } = view;
mock.module("./view.ts", () => ({
	mount: (root: ShadowRoot, connection: BorrowedConnection, open: (canvas: HTMLCanvasElement) => World) =>
		mount(root, connection, (canvas) => {
			const world = open(canvas);
			worlds.push(world);
			return world;
		}),
}));

const { default: MoqWorld } = await import("./element.ts");

test("the element registers and observes its attributes", () => {
	expect(customElements.get("moq-world")).toBe(MoqWorld);
	expect([...MoqWorld.observedAttributes]).toEqual([
		"url",
		"compact",
		"paused",
		"full",
		"broadcast",
		"viewer-prefix",
		"single-viewer",
	]);
});

test("world properties mirror paths and flags and refuse invalid writes", () => {
	const el = new MoqWorld();
	document.body.append(el);
	expect(() => {
		el.viewerPrefix = "/bad";
	}).toThrow();
	expect(el.connection.enabled.peek()).toBe(false);
	el.viewerPrefix = "control";
	el.broadcast = "player";
	el.singleViewer = true;
	expect(el.connection.enabled.peek()).toBe(true);
	expect(el.getAttribute("viewer-prefix")).toBe("control");
	expect(el.getAttribute("broadcast")).toBe("player");
	expect(el.hasAttribute("single-viewer")).toBe(true);
	el.removeAttribute("single-viewer");
	expect(el.singleViewer).toBe(false);
});

test("the connection is open only while the element is in a document", async () => {
	const el = new MoqWorld();
	el.attributeChangedCallback("url", null, "https://relay.example.com/anon");
	expect(el.url?.href).toBe("https://relay.example.com/anon");
	el.attributeChangedCallback("url", "https://relay.example.com/anon", null);
	expect(el.url).toBeUndefined();
	expect(el.connection.enabled.peek()).toBe(false);

	// Moving the element disconnects and reconnects it.
	for (let round = 0; round < 2; round += 1) {
		el.connectedCallback();
		await yieldNow();
		expect(el.connection.enabled.peek()).toBe(true);
		el.disconnectedCallback();
		await yieldNow();
		expect(el.connection.enabled.peek()).toBe(false);
	}
	el.disconnectedCallback();
});

for (const [attribute, fallback] of [
	["broadcast", "world.hang"],
	["viewer-prefix", "viewer/world"],
] as const) {
	test(`an invalid ${attribute} idles the element until a valid one arrives`, async () => {
		const el = new MoqWorld();
		try {
			expect(() => el.attributeChangedCallback(attribute, null, "/world")).toThrow();
			el.connectedCallback();
			await yieldNow();
			expect(el.connection.enabled.peek()).toBe(false);

			el.attributeChangedCallback(attribute, "/world", "world/gpu1");
			await yieldNow();
			expect(el.connection.enabled.peek()).toBe(true);
			if (attribute === "broadcast") expect(name()).toBe("world/gpu1");

			el.attributeChangedCallback(attribute, "world/gpu1", null);
			await yieldNow();
			if (attribute === "broadcast") expect(name()).toBe(fallback);
			expect(el.connection.enabled.peek()).toBe(true);
		} finally {
			el.disconnectedCallback();
		}
	});
}

// The broadcast the newest world plays.
function name(): string | undefined {
	return worlds.at(-1)?.player.broadcast.in.name.peek();
}

test("a compact element steers a lent connection's world only while on screen", async () => {
	const { connection } = lend();
	worlds.length = 0;
	document.body.innerHTML = "<moq-world compact></moq-world>";
	const el = document.querySelector("moq-world");
	if (!el) throw new Error("the element did not render");
	el.connection = connection;
	expect(worlds).toHaveLength(0);

	scroll(el, true);
	await yieldNow();
	el.shadowRoot?.querySelector("canvas")?.dispatchEvent(new FocusEvent("focus"));
	expect(worlds).toHaveLength(1);
	expect(worlds[0].controls.viewer.peek()).toMatch(/^[a-z0-9]{6}$/);

	scroll(el, false);
	await yieldNow();
	expect(worlds[0].controls.viewer.peek()).toBeUndefined();
	expect(el.shadowRoot?.querySelector("canvas")).toBeNull();
});

test("the element takes the page's tokens and shadows none", () => {
	document.body.innerHTML = `<moq-world></moq-world><div style="--color-bg: #0f172a; --color-accent: #22c55e"><moq-world></moq-world></div>`;
	const [alone, branded] = document.querySelectorAll("moq-world");
	expect(shadowed(alone)).toEqual([]);
	expect(tokens(alone)).toMatchObject({ "--color-bg": "#06121f", "--color-accent": "#6de3ff" });
	expect(tokens(branded)).toMatchObject({ "--color-bg": "#0f172a", "--color-accent": "#22c55e" });
});
