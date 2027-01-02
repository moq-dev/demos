import { afterEach, beforeEach, expect, test } from "bun:test";
import * as Clock from "@moq/clock";
import { Manual } from "@moq/clock/test";
import * as Moq from "@moq/net";
import { Signal } from "@moq/signals";
import Settings from "../settings";
import type { Broadcast } from "./broadcast";
import { Debug, NetworkDebug } from "./debug";

async function flush() {
	for (let i = 0; i < 30; i++) await Promise.resolve();
}

let clock: Manual;
let installed: Clock.Installed;
beforeEach(() => {
	clock = new Manual();
	installed = clock.install();
});
afterEach(() => {
	Settings.debug.tracks.set(false);
	installed.close();
});

// Only what the overlay reads of a local tile, counting each read of the connection.
function tile() {
	const reads = { count: 0 };
	const observed = {
		peek: () => {
			reads.count++;
			return undefined;
		},
		subscribe: () => {
			reads.count++;
			return () => {};
		},
	};
	const broadcast = {
		path: "me/camera.hang",
		source: {
			role: "publish",
			name: new Signal(Moq.Path.from("me/camera.hang")),
			connection: { probe: observed, sample: observed },
			broadcast: { out: { renditions: new Signal(new Map()) } },
		},
		overlay: () => () => {},
	} as unknown as Broadcast;
	return { broadcast, reads };
}

test("a tile observes and draws nothing until Inspect MoQ is on, and again once it is off", async () => {
	const { broadcast, reads } = tile();
	const debug = new Debug(broadcast);
	const idle = async () => {
		const before = reads.count;
		await clock.advance(Clock.Duration.secs(2));
		return reads.count === before;
	};
	try {
		await flush();
		expect(await idle()).toBe(true);
		expect(reads.count).toBe(0);
		expect(document.querySelector("button")).toBeNull();

		Settings.debug.tracks.set(true);
		await flush();
		expect(await idle()).toBe(false);
		expect(document.querySelector("button")).not.toBeNull();

		Settings.debug.tracks.set(false);
		await flush();
		expect(await idle()).toBe(true);
		expect(document.querySelector("button")).toBeNull();
	} finally {
		debug.close();
	}
});

test("the evidence describes the grade and opens without a mouse", async () => {
	Settings.debug.tracks.set(true);
	const debug = new Debug(tile().broadcast);
	try {
		await flush();
		const pill = document.querySelector("button");
		if (!pill) throw new Error("missing grade");
		const list = document.getElementById(pill.getAttribute("aria-describedby") ?? "");
		if (!list) throw new Error("missing evidence");
		expect(pill.textContent).toContain("Your tile health: ");
		expect(list.textContent).toContain("round trip");
		expect(list.hidden).toBe(true);

		pill.click();
		await flush();
		expect(list.hidden).toBe(false);
		expect(pill.ariaExpanded).toBe("true");

		pill.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true }));
		await flush();
		expect(list.hidden).toBe(true);
	} finally {
		debug.close();
	}
});

test("blur or a context menu restores the health control after a drag", async () => {
	Settings.debug.tracks.set(true);
	const debug = new Debug(tile().broadcast);
	try {
		await flush();
		const pill = document.querySelector("button");
		if (!pill?.parentElement) throw new Error("missing health control");
		const wrapper = pill.parentElement;

		for (const event of ["blur", "contextmenu"]) {
			window.dispatchEvent(new MouseEvent("mousedown"));
			expect(wrapper.style.pointerEvents).toBe("none");
			window.dispatchEvent(new Event(event));
			expect(wrapper.style.pointerEvents).toBe("");
		}
	} finally {
		debug.close();
	}
});

const ms = Clock.Duration.millis;

// A connection's observable state, reading `stats` on demand as a WebSocket one does.
function network(stats: Moq.Connection.Stats = {}) {
	const connection = {
		status: new Signal<Moq.Connection.Status>("connected"),
		transport: new Signal<Moq.Connection.Transport | undefined>("websocket"),
		liveness: new Signal<Moq.Connection.Liveness | undefined>("live"),
		probe: new Signal<Moq.Connection.Probe | undefined>({ rtt: ms(32), estimatedRecvRate: 5_000_000 }),
		sample: new Signal<Moq.Connection.Sample | undefined>(undefined),
		viewers: new Signal(undefined),
		reads: 0,
		stats: async () => {
			connection.reads++;
			return stats;
		},
	};
	return connection;
}

// Only what the overlay reads of a tile we receive.
function received() {
	const connection = network();
	const video = {
		catalog: new Signal({ renditions: { "video/hd": { codec: "avc1.64", codedWidth: 1280, codedHeight: 720 } } }),
		active: new Signal<string | undefined>("video/hd"),
		error: new Signal<Error | undefined>(undefined),
		stats: new Signal({ frames: 0, bytes: 0, late: 0, stalls: 0, stalled: ms(0) }),
		target: new Signal(undefined),
	};
	const audio = {
		catalog: new Signal(undefined),
		active: new Signal<string | undefined>(undefined),
		error: new Signal<Error | undefined>(undefined),
		stats: new Signal(undefined),
		jitter: new Signal(undefined),
	};
	const broadcast = {
		path: "bob/camera.hang",
		source: {
			role: "watch",
			name: Moq.Path.from("bob/camera.hang"),
			connection,
			delay: new Signal(ms(52)),
			grant: new Signal(undefined),
			user: { name: new Signal(undefined) },
			feedback: () => ({ "video/hd": { frames: 10 } }),
			video,
			audio,
		},
		overlay: () => () => {},
	};
	return { connection, video, debug: new Debug(broadcast as unknown as Broadcast) };
}

test("a remote tile shows its latency and what it receives", async () => {
	Settings.debug.tracks.set(true);
	const { connection, debug } = received();
	try {
		await flush();
		const text = () => document.body.textContent ?? "";
		expect(text()).toContain("buf 52 ms · ~68 ms live");
		expect(text()).toContain("hd avc1 1280x720");
		expect(text()).toContain("bob's tile health: ");

		connection.probe.set({ rtt: ms(100) });
		await clock.advance(ms(250));
		expect(text()).toContain("buf 52 ms · ~102 ms live");
		expect(text()).toContain("late 0 · stalls 0");
	} finally {
		debug.close();
	}
});

test("a remote tile claims no live latency until a round trip is measured, treating 0 ms as valid", async () => {
	Settings.debug.tracks.set(true);
	const { connection, debug } = received();
	try {
		const text = () => document.body.textContent ?? "";
		for (const probe of [undefined, { rtt: undefined }]) {
			connection.probe.set({ rtt: ms(32) });
			await clock.advance(ms(250));
			expect(text()).toContain("buf 52 ms · ~68 ms live");

			connection.probe.set(probe);
			await clock.advance(ms(250));
			expect(text()).toContain("buf 52 ms");
			expect(text()).not.toContain("live");
		}

		connection.probe.set({ rtt: ms(0) });
		await clock.advance(ms(250));
		expect(text()).toContain("buf 52 ms · ~52 ms live");
	} finally {
		debug.close();
	}
});

test("the room's panel treats 0 ms RTT and 0 bps downlink as valid readings", async () => {
	const connection = network();
	connection.probe.set({ rtt: ms(0), estimatedRecvRate: 0 });
	const debug = new NetworkDebug(connection as unknown as Moq.Connection, document.body);
	try {
		Settings.debug.tracks.set(true);
		await flush();
		await clock.advance(ms(250));
		await flush();
		const text = () => document.body.textContent ?? "";
		const rttGraph = [...document.querySelectorAll(".graph")].find((el) =>
			el.textContent?.includes("PROBE round trip"),
		);
		expect(rttGraph?.querySelector(".graph-value")?.textContent).toBe("0 ms");
		expect(text()).toContain("downlink 0 bps");

		connection.probe.set({ rtt: undefined, estimatedRecvRate: undefined });
		await clock.advance(ms(250));
		await flush();
		expect(rttGraph?.querySelector(".graph-value")?.textContent).toBe("-");
		expect(text()).toContain("downlink -");
	} finally {
		debug.close();
	}
});

test("a stalled video graphs as zero and a restarted decoder as a gap", async () => {
	Settings.debug.tracks.set(true);
	const { video, debug } = received();
	try {
		await flush();
		const receive = async (frames: number, bytes: number) => {
			video.stats.update((stats) => ({ ...stats, frames, bytes }));
			await clock.advance(ms(250));
			const graph = [...document.querySelectorAll(".graph")].find((graph) => graph.textContent?.includes("Frame rate"));
			return graph?.querySelector(".graph-value")?.textContent;
		};
		expect(await receive(6, 1000)).toBe("24.0 fps");
		expect(await receive(6, 1000)).toBe("0.0 fps");
		expect(await receive(2, 300)).toBe("-");
		expect(await receive(8, 1300)).toBe("24.0 fps");
	} finally {
		debug.close();
	}
});

test("the room's panel counts credit stalls over WebSocket and loss over WebTransport", async () => {
	const connection = network({ creditStalls: 3, creditStalled: ms(120) });
	const debug = new NetworkDebug(connection as unknown as Moq.Connection, document.body);
	try {
		await clock.advance(Clock.Duration.secs(1));
		expect(connection.reads).toBe(0);

		Settings.debug.tracks.set(true);
		await flush();
		await clock.advance(ms(250));
		await flush();
		const text = () => document.body.textContent ?? "";
		expect(text()).toContain("WebSocket / QMux · live · datagram-capable");
		expect(text()).toContain("credit stalls 3 (120 ms)");
		expect(text()).not.toContain("lost");

		connection.liveness.set("stale");
		await flush();
		expect(text()).toContain("WebSocket / QMux · stale · datagram-capable");

		// QMux 00 has neither liveness probes nor datagrams.
		connection.liveness.set(undefined);
		await flush();
		expect(text()).toContain("WebSocket / QMux · no datagrams");

		connection.transport.set("webtransport");
		connection.sample.set({
			at: Clock.now(),
			estimatedSendRate: 2_000_000,
			packetsLost: 7,
			bytesLost: 9_000,
		});
		const { reads } = connection;
		await flush();
		await clock.advance(ms(250));
		await flush();
		expect(text()).toContain("WebTransport / QUIC · datagram-capable");
		expect(text()).toContain("uplink 2.0 Mbps");
		expect(text()).toContain("lost 7 packets · 9 kB");
		expect(text()).not.toContain("credit stalls");
		// A running sample needs no reading of our own.
		expect(connection.reads).toBe(reads);
	} finally {
		debug.close();
	}
});

test("Debug.#sent reuses table row nodes across polls and adds or removes renditions cleanly", async () => {
	Settings.debug.tracks.set(true);
	const videoStats = new Signal({ frames: 10, bytes: 20_000, keyframes: 1, skipped: 0, bitrate: 1_000_000 });
	const audioStats = new Signal({ frames: 20, bytes: 4_000, keyframes: undefined, skipped: 0, bitrate: 64_000 });
	const renditions = new Signal(
		new Map([
			["video/hd", { config: new Signal({ enabled: true }), stats: videoStats }],
			["audio/opus", { config: new Signal({ enabled: true }), stats: audioStats }],
		]),
	);
	const { broadcast } = tile();
	(broadcast.source as unknown as { broadcast: { out: { renditions: typeof renditions } } }).broadcast.out.renditions =
		renditions;
	const debug = new Debug(broadcast);
	try {
		await flush();
		const tbody = document.querySelector("tbody");
		if (!tbody) throw new Error("missing sent table body");
		const initialRows = [...tbody.querySelectorAll("tr")];
		expect(initialRows).toHaveLength(2);
		const initialCells = initialRows.map((tr) => [...tr.children]);

		videoStats.set({ frames: 42, bytes: 80_000, keyframes: 2, skipped: 1, bitrate: 1_500_000 });
		await clock.advance(ms(250));
		const afterRows = [...tbody.querySelectorAll("tr")];
		expect(afterRows).toHaveLength(2);
		expect(afterRows[0]).toBe(initialRows[0]);
		expect(afterRows[1]).toBe(initialRows[1]);
		expect([...afterRows[0].children]).toEqual(initialCells[0]);
		expect(afterRows[0].textContent).toContain("42");
		expect(afterRows[0].textContent).toContain("80 kB");

		// Removing a rendition removes only its row while keeping the surviving row node.
		renditions.set(new Map([["video/hd", { config: new Signal({ enabled: true }), stats: videoStats }]]));
		await clock.advance(ms(250));
		expect([...tbody.querySelectorAll("tr")]).toEqual([initialRows[0]]);
	} finally {
		debug.close();
	}
});

test("Debug fit() drops and restores overflowing rows from ResizeObserver entries without offset reads", async () => {
	Settings.debug.tracks.set(true);
	const originalRO = globalThis.ResizeObserver;
	let callback: ResizeObserverCallback | undefined;
	const observed: Element[] = [];
	globalThis.ResizeObserver = class {
		constructor(cb: ResizeObserverCallback) {
			// Capture the panel fit observer (observing root, column, panel, and rows).
			callback = cb;
		}
		observe(el: Element) {
			observed.push(el);
		}
		unobserve() {}
		disconnect() {}
	};
	const { debug } = received();
	try {
		await flush();
		if (!callback) throw new Error("missing ResizeObserver");
		// Find the root container, column, panel, and 6 delivery rows from observed elements.
		const panel = observed.find((el) => el.className.includes("bottom-1 left-1")) as HTMLElement | undefined;
		const root = panel?.parentElement as HTMLElement | undefined;
		const column = root?.firstElementChild as HTMLElement | undefined;
		if (!panel || !root || !column) throw new Error("missing debug overlay structure");
		const rows = Array.from(panel.children) as HTMLElement[];
		expect(rows).toHaveLength(6);

		// Poison offsetHeight/offsetWidth on panel so any interleaved reflow read would fail the test.
		let layoutReads = 0;
		for (const prop of ["offsetHeight", "offsetWidth"] as const) {
			Object.defineProperty(panel, prop, {
				configurable: true,
				get: () => {
					layoutReads++;
					return 0;
				},
			});
		}

		const boxEntry = (target: Element, w: number, h: number) =>
			({
				target,
				contentBoxSize: [{ inlineSize: w, blockSize: h }],
				borderBoxSize: [{ inlineSize: w, blockSize: h }],
				contentRect: { width: w, height: h },
			}) as unknown as ResizeObserverEntry;

		// Initial large tile: all 6 rows fit.
		const rowSizes: [number, number][] = [
			[150, 16],
			[160, 40],
			[160, 40],
			[160, 40],
			[180, 16],
			[190, 16],
		];
		callback(
			[
				boxEntry(root, 600, 400),
				boxEntry(column, 200, 100),
				boxEntry(panel, 206, 200),
				...rows.map((r, i) => boxEntry(r, rowSizes[i][0], rowSizes[i][1])),
			],
			{} as ResizeObserver,
		);
		expect(rows.every((r) => r.style.display === "")).toBe(true);
		expect(panel.style.visibility).toBe("");

		// Shrink tile so only row 0 fits below the column (16 + 100 + 12 <= 150, but row 1 adds 40 -> 168 > 150).
		callback([boxEntry(root, 240, 150)], {} as ResizeObserver);
		expect(rows[0].style.display).toBe("");
		expect(rows.slice(1).every((r) => r.style.display === "none")).toBe(true);
		expect(panel.style.visibility).toBe("");

		// Shrink tile below even row 0 -> panel hidden via visibility: hidden.
		callback([boxEntry(root, 120, 80)], {} as ResizeObserver);
		expect(panel.style.visibility).toBe("hidden");

		// Grow tile back -> all 6 rows restored.
		callback([boxEntry(root, 600, 400)], {} as ResizeObserver);
		expect(panel.style.visibility).toBe("");
		expect(rows.every((r) => r.style.display === "")).toBe(true);
		expect(layoutReads).toBe(0);
	} finally {
		debug.close();
		globalThis.ResizeObserver = originalRO;
	}
});

test("updating an open health evidence list uses cached tile and ResizeObserver bounds without forced layout reads", async () => {
	Settings.debug.tracks.set(true);
	const originalRO = globalThis.ResizeObserver;
	const observers: { cb: ResizeObserverCallback; targets: Element[] }[] = [];
	globalThis.ResizeObserver = class {
		readonly entry: { cb: ResizeObserverCallback; targets: Element[] };
		constructor(cb: ResizeObserverCallback) {
			this.entry = { cb, targets: [] };
			observers.push(this.entry);
		}
		observe(el: Element) {
			this.entry.targets.push(el);
		}
		unobserve() {}
		disconnect() {}
	};
	let placeOverlay: ((tile: DOMRect, area: DOMRect, canvas: DOMRect) => void) | undefined;
	const connection = network();
	const { broadcast } = tile();
	(broadcast as unknown as { overlay: Broadcast["overlay"] }).overlay = (_effect, _root, place) => {
		placeOverlay = place;
		return () => {};
	};
	(broadcast.source as unknown as { connection: typeof connection }).connection = connection;
	const debug = new Debug(broadcast);
	try {
		await flush();
		const pill = document.querySelector("button") as HTMLButtonElement | null;
		if (!pill) throw new Error("missing health pill");
		const list = document.getElementById(pill.getAttribute("aria-describedby") ?? "") as HTMLElement | null;
		if (!list || !placeOverlay) throw new Error("missing health evidence list or overlay hook");

		// Deliver the tile rect and ResizeObserver dimensions for pill and list.
		const tileRect = new DOMRect(100, 80, 400, 300);
		placeOverlay(tileRect, tileRect, new DOMRect(0, 0, 1280, 720));
		const healthObserver = observers.find((o) => o.targets.includes(pill) && o.targets.includes(list));
		if (!healthObserver) throw new Error("missing health ResizeObserver");
		const boxEntry = (target: Element, w: number, h: number) =>
			({
				target,
				borderBoxSize: [{ inlineSize: w, blockSize: h }],
				contentRect: { width: w, height: h },
			}) as unknown as ResizeObserverEntry;
		healthObserver.cb([boxEntry(pill, 84, 24), boxEntry(list, 220, 96)], {} as ResizeObserver);

		// Open the evidence popover and poison layout reads on pill and list.
		pill.click();
		await flush();
		expect(list.hidden).toBe(false);

		let forcedReads = 0;
		pill.getBoundingClientRect = () => {
			forcedReads++;
			return new DOMRect(412, 84, 84, 24);
		};
		for (const prop of ["offsetWidth", "offsetHeight"] as const) {
			Object.defineProperty(list, prop, {
				configurable: true,
				get: () => {
					forcedReads++;
					return 0;
				},
			});
		}

		// Grade refresh writes evidence text and calls place() without a tile argument.
		connection.probe.set({ rtt: ms(180), estimatedRecvRate: 2_000_000 });
		await clock.advance(Clock.Duration.secs(2));
		expect(list.textContent).toContain("180 ms");
		expect(forcedReads).toBe(0);
	} finally {
		debug.close();
		globalThis.ResizeObserver = originalRO;
	}
});
