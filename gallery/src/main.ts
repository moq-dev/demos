import { assets } from "@moq/watch";
import type { Page } from "./demos.ts";
import { elements } from "./elements.ts";

// Load the worklets the build emits to /assets/ rather than blob: URLs.
assets("/assets/");

const featured = document.querySelector<HTMLElementTagNameMap[Page["tag"]]>(".featured > [url]");
const relay = featured?.getAttribute("url");
const badges = document.querySelector("[data-broadcast]") !== null;

// Load every custom element on the page in parallel so featured and auxiliary
// elements (such as <moq-watch-support>) coexist without serializing imports.
const elementLoads = Object.entries(elements)
	.filter(([tag]) => document.querySelector(tag) !== null)
	.map(([, load]) => load());

if (featured && relay) {
	const [{ Connection, Signals }, { showLive }] = await Promise.all([
		import("@moq/net"),
		import("./live.ts"),
		...elementLoads,
	]);

	const { connection: network } = navigator as { connection?: { saveData?: boolean } };
	const saveData = Boolean(network?.saveData);
	const autoPlay = !saveData && !matchMedia("(prefers-reduced-motion: reduce)").matches;
	// Under saveData, leave the relay idle until the visitor explicitly unpauses the featured demo.
	const wantBadges = badges && !saveData;

	const enabled = new Signals.Signal(false);
	let pageActive = !document.hidden;
	const syncEnabled = () => {
		const featuredActive = !featured.hasAttribute("paused");
		enabled.set(pageActive && (wantBadges || featuredActive));
	};

	// Private connection so disabling closes the socket immediately on hide/pagehide (no 2s linger).
	const connection = new Connection({ url: new URL(relay), enabled, share: false });

	// Register show listeners BEFORE showLive so `enabled` turns true before `showLive` opens a
	// fresh `announced()` watch (a disabled connection reports synced immediately).
	document.addEventListener("visibilitychange", () => {
		if (!document.hidden) {
			pageActive = true;
			syncEnabled();
		}
	});
	window.addEventListener("pageshow", () => {
		pageActive = !document.hidden;
		if (pageActive) syncEnabled();
	});

	if (wantBadges) showLive(connection);

	// Register hide listeners AFTER showLive so `showLive` closes its `announced()` watch in the
	// microtask checkpoint before `enabled` turns false and retracts routes.
	document.addEventListener("visibilitychange", () => {
		if (document.hidden) {
			pageActive = false;
			syncEnabled();
		}
	});
	// A page kept for the back/forward cache is still visible when left; drop the socket immediately.
	window.addEventListener("pagehide", () => {
		pageActive = false;
		syncEnabled();
	});
	new MutationObserver(syncEnabled).observe(featured, {
		attributes: true,
		attributeFilter: ["paused"],
	});

	featured.connection = connection;
	// Otherwise it waits behind its play button.
	if (autoPlay) featured.paused = false;
	syncEnabled();
} else {
	await Promise.all(elementLoads);
}
