/**
 * What `EMBED.md` promises a host page, checked against a demo's real entry points.
 *
 * Imported through `test-dom.ts`, which installs the DOM first.
 *
 * @module
 */

import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { dirname } from "node:path";
import { Duration, timeoutSignal, yieldNow } from "@moq/clock";
import { Manual } from "@moq/clock/test";
import type * as Moq from "@moq/net";
import { borrow } from "../ui/src/connection.ts";
import type { EmbedElement } from "../ui/src/embed.ts";
import { hideTab, lend, scroll, shadowed } from "./test-dom.ts";

/** One demo's public surface. */
export interface EmbedContract {
	/** The element's tag name. */
	tag: string;
	/** The resolved `./element` entry, from `import.meta.resolve`, so the package's exports are what is tested. */
	element: string;
	/** The resolved `./embed` entry. */
	embed: string;
	/** Set only when the demo has no full layout. */
	compactOnly?: boolean;
	/** Set only when the full layout stays active in a hidden tab (e.g. voice calls). */
	backgroundAudio?: boolean;
	/** A refused value for each of the demo's own attributes that validates. */
	invalid?: Record<string, string>;
}

const INPUT = /^(key|pointer|mouse|touch|wheel|gamepad|focus|blur)/;

/** Everything an element holds that an idle one must not. */
class Page implements Disposable {
	/** Relay URLs dialed. */
	readonly dialed: string[] = [];
	readonly #clock = new Manual();
	readonly #resize = new Set<ResizeObserver>();
	readonly #intersection = new Set<IntersectionObserver>();
	readonly #inputs = new Set<object>();
	readonly #frames = new Map<number, FrameRequestCallback>();
	readonly #handles = new Set<object>();
	readonly #undo: (() => void)[] = [];

	constructor() {
		const clock = this.#clock.install();
		this.#undo.push(() => clock.close());

		const { dialed } = this;
		const resize = this.#resize;
		const intersection = this.#intersection;
		this.#replace(
			globalThis,
			"ResizeObserver",
			class extends ResizeObserver {
				override observe(target: Element, options?: ResizeObserverOptions) {
					super.observe(target, options);
					resize.add(this);
				}
				override disconnect() {
					super.disconnect();
					resize.delete(this);
				}
			},
		);
		this.#replace(
			globalThis,
			"IntersectionObserver",
			class extends IntersectionObserver {
				override observe(target: Element) {
					super.observe(target);
					intersection.add(this);
				}
				override disconnect() {
					super.disconnect();
					intersection.delete(this);
				}
			},
		);
		this.#replace(globalThis, "WebTransport", undefined);
		this.#replace(
			globalThis,
			"WebSocket",
			class extends EventTarget {
				constructor(url: string | URL) {
					super();
					dialed.push(String(url));
				}
				close() {}
			},
		);
		let id = 0;
		this.#replace(globalThis, "requestAnimationFrame", (callback: FrameRequestCallback) => {
			this.#frames.set(++id, callback);
			return id;
		});
		this.#replace(globalThis, "cancelAnimationFrame", (frame: number) => this.#frames.delete(frame));
		this.listen(window);
		this.listen(document);
	}

	#replace(target: object, name: string, value: unknown): void {
		const previous = Object.getOwnPropertyDescriptor(target, name);
		Object.defineProperty(target, name, { value, configurable: true, writable: true });
		this.#undo.push(() => {
			if (previous) Object.defineProperty(target, name, previous);
			else Reflect.deleteProperty(target, name);
		});
	}

	/** Count the input listeners on a target that outlives the player. */
	listen(target: EventTarget): void {
		const add = target.addEventListener;
		const remove = target.removeEventListener;
		const live: { type: string; listener: unknown; capture: boolean }[] = [];
		const capture = (options?: boolean | AddEventListenerOptions) =>
			typeof options === "boolean" ? options : !!options?.capture;
		const drop = (type: string, listener: unknown, captured: boolean) => {
			const index = live.findIndex(
				(entry) => entry.type === type && entry.listener === listener && entry.capture === captured,
			);
			if (index !== -1) this.#inputs.delete(live.splice(index, 1)[0]);
		};
		this.#replace(
			target,
			"addEventListener",
			(type: string, listener: EventListenerOrEventListenerObject, options?: boolean | AddEventListenerOptions) => {
				add.call(target, type, listener, options);
				const signal = typeof options === "object" ? options.signal : undefined;
				if (!INPUT.test(type) || signal?.aborted) return;
				const captured = capture(options);
				drop(type, listener, captured);
				const entry = { type, listener, capture: captured };
				live.push(entry);
				this.#inputs.add(entry);
				signal?.addEventListener("abort", () => drop(type, listener, captured), { once: true });
			},
		);
		this.#replace(
			target,
			"removeEventListener",
			(type: string, listener: EventListenerOrEventListenerObject, options?: boolean | EventListenerOptions) => {
				remove.call(target, type, listener, options);
				drop(type, listener, capture(options));
			},
		);
	}

	/** Count what is read from and published into a lent origin until it is closed. */
	track(origin: Moq.Origin.Producer): void {
		for (const name of ["route", "claim", "request", "follow", "announced", "routes"] as const) {
			const open = origin[name].bind(origin) as (...args: unknown[]) => { close(): void };
			this.#replace(origin, name, (...args: unknown[]) => {
				const handle = open(...args);
				const close = handle.close.bind(handle);
				this.#handles.add(handle);
				handle.close = () => {
					this.#handles.delete(handle);
					close();
				};
				return handle;
			});
		}
	}

	/** Let effects rerun and the display refresh. */
	async settle(): Promise<void> {
		for (let i = 0; i < 5; i++) {
			await yieldNow();
			const frames = [...this.#frames.values()];
			this.#frames.clear();
			for (const frame of frames) frame(i);
		}
		await yieldNow();
	}

	/** When idle, the next deadline must be our own probe, even for retries and long timeouts. */
	async held() {
		const probe = timeoutSignal(Duration.secs(86_400));
		await this.#clock.fire();
		return {
			inputs: this.#inputs.size,
			frames: this.#frames.size,
			lent: this.lent,
			resize: this.#resize.size,
			intersection: this.#intersection.size,
			timer: !probe.aborted,
		};
	}

	get lent() {
		return this.#handles.size;
	}

	[Symbol.dispose](): void {
		document.body.replaceChildren();
		hideTab(false);
		for (const undo of this.#undo.reverse()) undo();
	}
}

/** Everything in the shadow root beside the stylesheet and the play button. */
const rendered = (element: Element) =>
	[...(element.shadowRoot?.children ?? [])].filter((child) => !child.matches("style, .embed__play")).length +
	element.children.length;

let urls = 0;

/** Take one element through each reason to idle, playing in between. */
async function lifecycle(contract: EmbedContract, lent: boolean): Promise<void> {
	using page = new Page();
	const element = document.createElement(contract.tag) as EmbedElement;
	page.listen(element);
	const own = element.connection;
	const { connection, origin } = lend();
	page.track(origin);
	const borrowed = connection.url.peek()?.href;
	// Unique, since connections to one relay may share a session.
	const url = `https://relay-${++urls}.example.com/demo`;
	if (lent) {
		element.url = url;
		Object.freeze(connection);
		const view = borrow(connection);
		expect(Object.isFrozen(view)).toBe(true);
		for (const key of ["transport", "liveness", "sample"] as const) {
			expect("set" in view[key]).toBe(false);
			expect(view[key].peek()).toBe(connection[key].peek());
		}
		expect(await view.stats()).toBeUndefined();
		element.connection = connection;
	}

	const check = async (playing: boolean, why: string) => {
		const before = page.dialed.length;
		await page.settle();
		expect({ why, dialing: own.enabled.peek() }).toEqual({ why, dialing: playing && !lent });
		// A detached element shows nobody the last thing it rendered.
		expect({ why, rendered: rendered(element) > 0 }).toEqual({ why, rendered: playing });
		expect(element.shadowRoot?.querySelector("main, header, footer, nav") ?? null).toBeNull();
		if (!playing) {
			// Only the compact host's visibility gate may remain while connected.
			expect({ why, ...(await page.held()) }).toEqual({
				why,
				inputs: 0,
				frames: 0,
				lent: 0,
				resize: 0,
				intersection: element.isConnected && element.compact ? 1 : 0,
				timer: false,
			});
			expect(page.dialed.slice(before)).toEqual([]);
		} else if (lent) {
			// Or every idle check above passes by looking in the wrong place.
			expect(page.lent).toBeGreaterThan(0);
		}
	};

	try {
		await check(false, "never attached");
		element.compact = true;
		element.paused = true;
		document.body.append(element);
		scroll(element, true);
		await check(false, "paused");
		element.paused = false;
		await check(true, "played");

		const refusals: [string, string][] = [["url", "not a url"], ...Object.entries(contract.invalid ?? {})];
		const reasons: [string, () => void, () => void][] = [
			["off screen", () => scroll(element, false), () => scroll(element, true)],
			["in a hidden tab", () => hideTab(true), () => hideTab(false)],
			[
				"detached",
				() => element.remove(),
				() => {
					document.body.append(element);
					scroll(element, true);
				},
			],
			...refusals.map(([name, value]): [string, () => void, () => void] => [
				`refusing ${name}`,
				// The browser reports what this callback throws rather than rethrowing it from setAttribute.
				() => expect(() => element.attributeChangedCallback(name, null, value)).toThrow(),
				() => element.attributeChangedCallback(name, value, name === "url" && lent ? url : null),
			]),
			[
				"paused again",
				() => {
					element.paused = true;
				},
				() => element.shadowRoot?.querySelector<HTMLButtonElement>(".embed__play")?.click(),
			],
		];
		for (const [why, idle, resume] of reasons) {
			idle();
			await check(false, why);
			resume();
			await check(true, `after ${why}`);
		}
		element.compact = false;
		expect(element.hasAttribute("compact")).toBe(!!contract.compactOnly);
		await check(true, "after requesting full layout");
		const staysActive = !contract.compactOnly && !!contract.backgroundAudio;
		hideTab(true);
		await check(staysActive, "hidden after requesting full layout");
		hideTab(false);
		if (contract.compactOnly) scroll(element, true);
		await check(true, "shown after hiding in full layout");
		hideTab(true);
		await check(staysActive, "hidden again in full layout");
		element.compact = true;
		expect(element.hasAttribute("compact")).toBe(true);
		await check(false, "compact again in a hidden tab");
		element.remove();
		await check(false, "removed while hidden");
		element.compact = false;
		document.body.append(element);
		await check(staysActive, "attached to a hidden tab in full layout");
		hideTab(false);
		if (contract.compactOnly) scroll(element, true);
		await check(true, "shown after attaching to a hidden tab");
		element.compact = true;
		scroll(element, true);
		await check(true, "compact again");
		element.remove();
		await check(false, "removed");

		expect(connection.enabled.peek()).toBe(true);
		expect(connection.url.peek()?.href).toBe(borrowed as string);
		expect(connection.status.peek()).toBe("connected");
		expect(connection.origin.peek()).toBe(origin);
		expect(origin.closed.peek()).toBeUndefined();
		if (lent) {
			expect(element.connection).toBe(connection);
			expect(page.dialed).toEqual([]);
		} else {
			// Test actual dialing last. @moq/net keeps a shared transport warm for two
			// seconds after disable, independently of any timers held by the player.
			element.url = url;
			await page.settle();
			expect(page.dialed).toEqual([]);
			element.paused = true;
			document.body.append(element);
			scroll(element, true);
			await page.settle();
			expect(page.dialed).toEqual([]);
			element.paused = false;
			await page.settle();
			expect(page.dialed[0]).toContain(new URL(url).host);
			element.remove();
			await page.settle();
			expect(own.enabled.peek()).toBe(false);
			expect(rendered(element)).toBe(0);
		}
	} finally {
		element.remove();
		element.connection = undefined;
		own.close();
		origin.close();
	}
}

/** The private aliases in the shared theme, each with the host token it reads and its Midnight Tide fallback. */
function aliases(): { alias: string; token: string; fallback: string }[] {
	const css = readFileSync(new URL("../ui/src/theme.css", import.meta.url), "utf8");
	const found = [...css.matchAll(/(--_[\w-]+): var\((--(?:color|font)-[\w-]+), (.+)\);/g)];
	return found.map(([, alias, token, fallback]) => ({ alias, token, fallback: fallback.replaceAll('"', "") }));
}

/** Each alias as computed inside the shadow root. */
function computed(element: Element): Record<string, string> {
	const root = element.shadowRoot;
	if (!root) throw new Error("the element has not rendered");
	const probe = document.createElement("div");
	root.append(probe);
	try {
		return Object.fromEntries(
			aliases().map(({ alias, token }) => {
				const property = token.startsWith("--font") ? "font-family" : "color";
				probe.style.cssText = `${property}: var(${alias})`;
				// happy-dom drops some of the quotes around font names.
				return [alias, getComputedStyle(probe).getPropertyValue(property).replaceAll('"', "")];
			}),
		);
	} finally {
		probe.remove();
	}
}

/** Import `entry` in a realm with no DOM, reporting the elements it tried to register. */
async function headless(entry: string): Promise<{ registered: string[]; exports: number }> {
	const script = `
		const registered = [];
		globalThis.customElements = { define: (name) => registered.push(name), get: () => undefined };
		const entry = await import(${JSON.stringify(entry)});
		console.log("\\n" + JSON.stringify({ registered, exports: Object.keys(entry).length }));
		process.exit(0);
	`;
	const child = Bun.spawn([process.execPath, "--conditions=browser", "-e", script], {
		cwd: dirname(Bun.fileURLToPath(entry)),
		stdout: "pipe",
		stderr: "pipe",
	});
	const [output, errors, code] = await Promise.all([
		new Response(child.stdout).text(),
		new Response(child.stderr).text(),
		child.exited,
	]);
	if (code !== 0) throw new Error(`the embed entry needs a DOM: ${errors}`);
	return JSON.parse(output.trim().split("\n").at(-1) ?? "");
}

/** Each promise, as a check that rejects when the demo breaks it. */
export const embedChecks: Record<string, (contract: EmbedContract) => Promise<void>> = {
	"the element entry registers its default export, built on the shared base": async ({ tag, element, invalid }) => {
		const { EMBED_ATTRIBUTES, EmbedElement } = await import("../ui/src/embed.ts");
		const { default: Element } = await import(element);
		expect(customElements.get(tag)).toBe(Element);
		// Which freezes the view it lends a player, and proves so in its own suite.
		expect(Element.prototype).toBeInstanceOf(EmbedElement);
		expect(Element.observedAttributes).toEqual(
			expect.arrayContaining([...EMBED_ATTRIBUTES, ...Object.keys(invalid ?? {})]),
		);
	},
	"the embed entry loads without a DOM and registers nothing": async ({ embed }) => {
		const { registered, exports } = await headless(embed);
		expect(registered).toEqual([]);
		expect(exports).toBeGreaterThan(0);
	},
	"it idles detached, paused, refused, off screen and hidden on its own connection": (contract) =>
		lifecycle(contract, false),
	"it idles likewise on a lent connection, which it never changes, dialing nothing itself": (contract) =>
		lifecycle(contract, true),
	"it takes every host token, falls back to Midnight Tide, and shadows none": async ({ tag }) => {
		using _page = new Page();
		const alone = document.createElement(tag) as EmbedElement;
		const branded = document.createElement(tag) as EmbedElement;
		const host = document.createElement("div");
		const brand = aliases().map(({ alias, token }, index) => ({
			alias,
			token,
			value: token.startsWith("--font") ? `Brand${index}` : `#0000${(index + 16).toString(16)}`,
		}));
		host.style.cssText = brand.map(({ token, value }) => `${token}: ${value}`).join("; ");
		try {
			host.append(branded);
			document.body.append(alone, host);
			// Playing, so styles the player adds count too.
			for (const element of [alone, branded]) {
				element.setAttribute("compact", "");
				scroll(element, true);
			}
			expect(shadowed(alone)).toEqual([]);
			expect(computed(alone)).toEqual(Object.fromEntries(aliases().map(({ alias, fallback }) => [alias, fallback])));
			expect(computed(branded)).toEqual(Object.fromEntries(brand.map(({ alias, value }) => [alias, value])));
		} finally {
			for (const element of [alone, branded]) {
				element.remove();
				element.connection.close();
			}
		}
	},
};

/** Register every {@link embedChecks} check for one demo. Import its `./element` entry first. */
export function testEmbedContract(contract: EmbedContract): void {
	describe(`<${contract.tag}> embed contract`, () => {
		for (const [name, check] of Object.entries(embedChecks)) test(name, () => check(contract));
	});
}
