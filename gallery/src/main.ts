import * as Moq from "@moq/net";
import { assets } from "@moq/watch";
import type { Page } from "./demos.ts";
import { elements } from "./elements.ts";

// Load the worklets the build emits to /assets/ rather than blob: URLs.
assets("/assets/");

const featured = document.querySelector<HTMLElementTagNameMap[Page["tag"]]>(".featured > [url]");
const relay = featured?.getAttribute("url");
if (featured && relay) {
	// The index: one connection finds what is running and plays the featured demo.
	const connection = new Moq.Connection({ url: new URL(relay) });
	void showLive(connection);

	await elements[featured.localName as Page["tag"]]();
	featured.connection = connection;
	const { connection: network } = navigator as { connection?: { saveData?: boolean } };
	// Otherwise it waits behind its play button.
	if (!network?.saveData && !matchMedia("(prefers-reduced-motion: reduce)").matches) featured.paused = false;
} else {
	for (const [tag, load] of Object.entries(elements)) if (document.querySelector(tag)) await load();
}

/** Show each badge while something is announced at or beneath its path. */
async function showLive(connection: Moq.Connection): Promise<void> {
	const running = [...document.querySelectorAll<HTMLElement>("[data-broadcast]")].map((badge) => ({
		badge,
		prefix: Moq.Path.from(badge.dataset.broadcast ?? ""),
		paths: new Set<string>(),
	}));
	const announced = connection.announced();
	for (;;) {
		const event = await announced.next();
		if (!event) return;
		for (const { badge, prefix, paths } of running) {
			if (Moq.Path.stripPrefix(prefix, event.prefix) === null) continue;
			if (event.kind === "present") paths.add(event.prefix);
			else paths.delete(event.prefix);
			badge.hidden = paths.size === 0;
		}
	}
}
