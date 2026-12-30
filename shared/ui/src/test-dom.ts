/**
 * A DOM for `bun test --isolate`, so tests mount real elements with their real stylesheets.
 *
 * Import this first, then the element with a dynamic `import()`: a static one resolves before this
 * installs the globals the element extends and the loader for its stylesheet.
 *
 * @module
 */

import { readFileSync } from "node:fs";
import { dirname } from "node:path";
import { GlobalRegistrator } from "@happy-dom/global-registrator";
import * as Moq from "@moq/net";
import type { BorrowedConnection } from "./embed.ts";
import { findShadowedTokens } from "./theme.ts";

export { type EmbedContract, embedChecks, testEmbedContract } from "./embed-contract.ts";

GlobalRegistrator.register();

/** A stylesheet with its `@import`s in place, as Vite's `?inline` gives it. */
function inline(path: string): string {
	return readFileSync(path, "utf8").replace(/@import "([^"]+)";/g, (_, source: string) =>
		inline(Bun.resolveSync(source, dirname(path))),
	);
}

// Vite's import queries, which Bun does not know.
await Bun.plugin({
	name: "vite-queries",
	setup(build) {
		build.onResolve({ filter: /\?(inline|raw|no-inline)$/ }, ({ path, importer }) => {
			const [file, query] = path.split("?");
			return { path: Bun.resolveSync(file, dirname(importer)), namespace: `vite-${query}` };
		});
		const text = (contents: string) => ({
			contents: `export default ${JSON.stringify(contents)};`,
			loader: "js" as const,
		});
		build.onLoad({ filter: /.*/, namespace: "vite-inline" }, ({ path }) => text(inline(path)));
		build.onLoad({ filter: /.*/, namespace: "vite-raw" }, ({ path }) => text(readFileSync(path, "utf8")));
		build.onLoad({ filter: /.*/, namespace: "vite-no-inline" }, ({ path }) => text(path));
	},
});

const observers = new Set<Observer>();

/** An `IntersectionObserver` driven by {@link scroll}, since happy-dom lays nothing out. */
class Observer {
	readonly targets = new Set<Element>();
	readonly callback: IntersectionObserverCallback;

	constructor(callback: IntersectionObserverCallback) {
		this.callback = callback;
		observers.add(this);
	}

	observe(target: Element): void {
		this.targets.add(target);
	}

	unobserve(target: Element): void {
		this.targets.delete(target);
	}

	disconnect(): void {
		observers.delete(this);
	}

	takeRecords(): IntersectionObserverEntry[] {
		return [];
	}
}
Object.assign(globalThis, { IntersectionObserver: Observer });

/** Scroll `target` on or off screen. */
export function scroll(target: Element, isIntersecting: boolean): void {
	for (const observer of observers) {
		if (!observer.targets.has(target)) continue;
		const entry: Partial<IntersectionObserverEntry> = { target, isIntersecting };
		observer.callback([entry as IntersectionObserverEntry], observer as unknown as IntersectionObserver);
	}
}

/** Hide or show the tab. */
export function hideTab(hidden: boolean): void {
	Object.defineProperty(document, "hidden", { value: hidden, configurable: true });
	document.dispatchEvent(new Event("visibilitychange"));
}

/** The tokens each demo styles with, as computed inside `element`'s shadow root. */
export function tokens(element: Element): Record<string, string> {
	const root = element.shadowRoot;
	if (!root) throw new Error("the element has not rendered");
	const probe = document.createElement("div");
	probe.style.cssText = "background-color: var(--_bg); color: var(--_accent); font-family: var(--_font-sans)";
	root.append(probe);
	const { backgroundColor, color, fontFamily } = getComputedStyle(probe);
	const computed = { "--color-bg": backgroundColor, "--color-accent": color, "--font-sans": fontFamily };
	probe.remove();
	return computed;
}

/**
 * Every custom property a shadow root's stylesheet declares that belongs to the host page.
 *
 * Declaring one on `:host` replaces the value the page passes down, so there must be none.
 */
export function shadowed(element: Element): string[] {
	const css = [...(element.shadowRoot?.querySelectorAll("style") ?? [])].map((style) => style.textContent).join("\n");
	if (!css.includes("--_bg:")) throw new Error("the element does not style with the shared theme");
	return findShadowedTokens(css);
}

/** A page's connection to lend an element: connected, with `origin` standing in for the relay. */
export function lend(): { connection: Moq.Connection; origin: Moq.Origin.Producer } {
	const origin = new Moq.Origin.Producer();
	const forbidden = () => {
		throw new Error("The player tried to control the page's connection");
	};
	const url = new Moq.Signals.Signal<URL | undefined>(new URL("https://relay.example.com/kit"));
	const connection: BorrowedConnection & Pick<Moq.Connection, "url" | "enabled" | "close"> = {
		origin: new Moq.Signals.Signal<Moq.Origin.Table | undefined>(origin),
		status: new Moq.Signals.Signal<Moq.Connection.Status>("connected"),
		error: new Moq.Signals.Signal<Error | undefined>(undefined),
		probe: new Moq.Signals.Signal(undefined),
		viewers: new Moq.Signals.Signal(undefined),
		allocator: new Moq.Signals.Signal(undefined),
		url: Object.assign(url, { set: forbidden }),
		enabled: Object.assign(new Moq.Signals.Signal(true), { set: forbidden }),
		close: forbidden,
		announced: (prefix, options) => origin.announced(prefix, options),
	};
	return { connection: connection as Moq.Connection, origin };
}
