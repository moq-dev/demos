import * as Moq from "@moq/net";
import { assets } from "@moq/watch";
import type { Page } from "./demos.ts";
import { elements } from "./elements.ts";
import { showLive } from "./live.ts";

// Load the worklets the build emits to /assets/ rather than blob: URLs.
assets("/assets/");

const featured = document.querySelector<HTMLElementTagNameMap[Page["tag"]]>(".featured > [url]");
const relay = featured?.getAttribute("url");
if (featured && relay) {
	// The index: one connection finds what is running and plays the featured demo.
	const connection = new Moq.Connection({ url: new URL(relay) });
	showLive(connection);

	await elements[featured.localName as Page["tag"]]();
	featured.connection = connection;
	const { connection: network } = navigator as { connection?: { saveData?: boolean } };
	// Otherwise it waits behind its play button.
	if (!network?.saveData && !matchMedia("(prefers-reduced-motion: reduce)").matches) featured.paused = false;
} else {
	for (const [tag, load] of Object.entries(elements)) if (document.querySelector(tag)) await load();
}
