import { afterAll, beforeEach, expect, test } from "bun:test";
import * as Moq from "@moq/net";
import { hideTab } from "../../shared/test/test-dom.ts";
import { showLive } from "./live.ts";

type Listing = ReturnType<Moq.Connection["announced"]>;
type Event = NonNullable<Awaited<ReturnType<Listing["next"]>>>;

/** One watch of a relay that answers only when told to. As in @moq/net, closing it counts as synced. */
class Watch {
	readonly synced = new Moq.Signals.Signal(false);
	closed = false;
	#queue: Event[] = [];
	#wake = Promise.withResolvers<void>();

	send(kind: Event["kind"], path: string): void {
		this.#queue.push({ kind, prefix: Moq.Path.from(path) } as Event);
		this.#wake.resolve();
	}

	close(): void {
		this.closed = true;
		this.synced.set(true);
		this.#wake.resolve();
	}

	async *[Symbol.asyncIterator]() {
		for (;;) {
			for (const event of this.#queue.splice(0)) yield event;
			if (this.closed) return;
			await this.#wake.promise;
			this.#wake = Promise.withResolvers();
		}
	}
}

const watches: Watch[] = [];
const settle = () => Bun.sleep(5);
const open = () => watches.filter(({ closed }) => !closed);
const latest = () => watches[watches.length - 1];
const live = () =>
	[...document.querySelectorAll<HTMLElement>("[data-broadcast]")]
		.filter(({ hidden }) => !hidden)
		.map(({ dataset }) => dataset.broadcast);

const connection = {
	announced: () => {
		const watch = new Watch();
		watches.push(watch);
		return watch as unknown as Listing;
	},
};

document.body.innerHTML = ["boy", "fleet/status", "carla"]
	.map((path) => `<span data-broadcast="${path}" hidden></span>`)
	.join("");
hideTab(true);
showLive(connection);
await settle();
const startedHidden = watches.length;

beforeEach(async () => {
	hideTab(true);
	await settle();
	hideTab(false);
	await settle();
	latest().synced.set(true);
	await settle();
	expect(live()).toEqual([]);
});
afterAll(() => hideTab(true));

test("a tab opened in the background watches nothing until it is shown", () => {
	expect(startedHidden).toBe(0);
	expect(open()).toHaveLength(1);
});

test("a badge shows while anything is announced at or beneath its path", async () => {
	for (const path of ["boy/tetris", "boy/opossum", "fleet/status", "boyish", "fleet"]) latest().send("present", path);
	await settle();
	expect(live()).toEqual(["boy", "fleet/status"]);
	latest().send("absent", "boy/tetris");
	latest().send("absent", "fleet/status");
	await settle();
	expect(live()).toEqual(["boy"]);
	latest().send("absent", "boy/opossum");
	await settle();
	expect(live()).toEqual([]);
});

test("a hidden tab stops watching and keeps its badges", async () => {
	latest().send("present", "boy/tetris");
	await settle();
	hideTab(true);
	await settle();
	expect(open()).toEqual([]);
	expect(live()).toEqual(["boy"]);
});

test("a shown tab hides what stopped meanwhile, once the relay has listed everything", async () => {
	latest().send("present", "boy/tetris");
	latest().send("present", "fleet/status");
	await settle();
	hideTab(true);
	await settle();
	hideTab(false);
	await settle();
	expect(open()).toHaveLength(1);

	latest().send("present", "carla/town");
	latest().send("present", "fleet/status");
	await settle();
	expect(live()).toEqual(["boy", "fleet/status", "carla"]);
	latest().synced.set(true);
	await settle();
	expect(live()).toEqual(["fleet/status", "carla"]);
});

test("hiding again before the relay has answered clears nothing", async () => {
	latest().send("present", "boy/tetris");
	await settle();
	for (const hidden of [true, false, true]) {
		hideTab(hidden);
		await settle();
	}
	expect(open()).toEqual([]);
	expect(live()).toEqual(["boy"]);
});

test("a page kept for the back button watches again when it returns", async () => {
	latest().send("present", "boy/tetris");
	await settle();
	window.dispatchEvent(new Event("pagehide"));
	await settle();
	expect(open()).toEqual([]);
	window.dispatchEvent(new Event("pageshow"));
	await settle();
	expect(open()).toHaveLength(1);
	expect(live()).toEqual(["boy"]);
	latest().synced.set(true);
	await settle();
	expect(live()).toEqual([]);
});

test("retracting routes after showLive's hide listener does not clear badges (microtask checkpoint)", async () => {
	latest().send("present", "boy/tetris");
	await settle();
	expect(live()).toEqual(["boy"]);

	// Simulate real browser listener ordering when gallery/src/main.ts registers hide listeners AFTER showLive:
	// showLive's visibilitychange listener runs, microtasks drain (closing the watch), THEN connection disables
	// and retracts routes.
	const watch = latest();
	hideTab(true);
	await settle();
	watch.send("absent", "boy/tetris");
	await settle();
	expect(live()).toEqual(["boy"]);
});
