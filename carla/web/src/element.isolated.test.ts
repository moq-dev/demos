import { afterEach, beforeEach, expect, mock, test } from "bun:test";
import { type Installed, yieldNow } from "@moq/clock";
import { Manual } from "@moq/clock/test";
import * as Json from "@moq/json";
import * as Moq from "@moq/net";
import { hideTab, lend, scroll } from "../../../shared/test/test-dom.ts";
import type { TruckStatus } from "./schemas.ts";

// Vite's `import.meta.glob` finds the baked maps, which these tests do not draw.
mock.module("./maps/index.ts", () => ({ preloadAerials: () => {}, loadRoadMap: async () => undefined }));
await import("./element.ts");

let installed: Installed;
let originalMatchMedia: typeof window.matchMedia;
beforeEach(() => {
	installed = new Manual().install();
	originalMatchMedia = window.matchMedia;
});
afterEach(() => {
	window.matchMedia = originalMatchMedia;
	document.body.replaceChildren();
	window.location.hash = "";
	hideTab(false);
	installed.close();
});

const settled = async () => {
	for (let i = 0; i < 5; i++) await yieldNow();
};

function publishStatus(route: Moq.Origin.Route, patch: Partial<TruckStatus> = {}) {
	const track = route.broadcast.createTrack("status", { compression: "deflate" });
	if (!track) throw new Error("the status track already exists");
	const producer = new Json.Snapshot.Producer<TruckStatus>({ track });
	producer.update(
		{
			accepted: { steering: 0, throttle: 0, brake: 0, gear: "forward" },
			measured: { steering: 0, throttle: 0, brake: 0, gear: "forward" },
			autonomy: "autonomous",
			drivers: {},
			estopped: false,
			media_pipeline: {},
			...patch,
		},
		Moq.Time.Timestamp.unscaled(0n),
	);
	route.announce();
}

/** Drive the `(pointer: coarse)` query, which happy-dom cannot answer. */
function mockCoarsePointer() {
	const media = Object.assign(new EventTarget(), { matches: true });
	window.matchMedia = () => media as unknown as MediaQueryList;
	return {
		set(matches: boolean) {
			media.matches = matches;
			media.dispatchEvent(Object.assign(new Event("change"), { matches }));
		},
	};
}

/** A page with its own input beside a compact player on a lent relay with these trucks. */
async function compact(...trucks: string[]) {
	const { connection, origin } = lend();
	const routes = trucks.map((truck) => origin.route(Moq.Path.from(`carla/${truck}/front.hang`)));
	document.body.innerHTML = "<input><moq-carla compact></moq-carla>";
	const el = document.querySelector("moq-carla");
	const input = document.querySelector("input");
	if (!el || !input) throw new Error("the page did not render");
	el.connection = connection;
	const card = () => el.shadowRoot?.querySelector<HTMLElement>('.truck[data-focused="true"] > .card') ?? undefined;
	return { el, input, routes, card };
}

test("a compact player opens on the first truck without touching the page", async () => {
	const { el, input, routes, card } = await compact("truck1", "truck2");
	input.focus();
	await settled();
	expect(card()).toBeUndefined();

	scroll(el, true);
	await settled();
	expect(card()?.getAttribute("aria-label")).toBe("truck1/front");
	expect(card()?.getAttribute("role")).toBe("region");
	expect(document.activeElement).toBe(input);
	expect(window.location.hash).toBe("");

	// The stage moves on when its truck leaves.
	routes[0].close();
	await settled();
	expect(card()?.getAttribute("aria-label")).toBe("truck2/front");

	// Back to the map is the viewer's choice, which another truck must not undo.
	card()?.querySelector<HTMLElement>(".close-btn")?.click();
	await settled();
	expect(card()).toBeUndefined();
	expect(window.location.hash).toBe("");

	scroll(el, false);
	expect(el.shadowRoot?.querySelector(".map-panel")).toBeNull();
});

test("a compact player leaves the page's keys alone", async () => {
	const { el, input, card } = await compact("truck1");
	scroll(el, true);
	await settled();
	const press = (target: Element, key: string) => {
		const event = new KeyboardEvent("keydown", { key, bubbles: true, composed: true, cancelable: true });
		target.dispatchEvent(event);
		return event.defaultPrevented;
	};
	for (const target of [input, document.body]) {
		expect(press(target, " ")).toBe(false);
		expect(press(target, "w")).toBe(false);
	}
	const target = card();
	if (!target) throw new Error("no truck is on stage");
	expect(press(target, "w")).toBe(true);
	// Tab leaves the stage like any other part of the page.
	expect(press(target, "Tab")).toBe(false);
});

test("the full player still opens the truck its page's URL names", async () => {
	const { connection, origin } = lend();
	origin.route(Moq.Path.from("carla/truck1/front.hang"));
	origin.route(Moq.Path.from("carla/truck2/front.hang"));
	window.location.hash = "#truck=truck2%2Ffront";
	document.body.innerHTML = "<moq-carla></moq-carla>";
	const el = document.querySelector("moq-carla");
	if (!el) throw new Error("the element did not render");
	el.connection = connection;
	await settled();
	const card = el.shadowRoot?.querySelector('.truck[data-focused="true"] > .card');
	expect(card?.getAttribute("aria-label")).toBe("truck2/front");
	expect(card?.getAttribute("role")).toBe("dialog");
});

test("the element leaves the page's landmarks to its host", () => {
	document.body.innerHTML = "<moq-carla></moq-carla>";
	const root = document.querySelector("moq-carla")?.shadowRoot;
	expect(root?.querySelector(".map-panel")).not.toBeNull();
	expect(root?.querySelector("main, header, footer, [role=main], [role=banner], [role=contentinfo]")).toBeNull();
});

/** The full player open on one truck, whose controls are held by touch. */
async function touch(patch: Partial<TruckStatus> = {}) {
	const { connection, origin } = lend();
	publishStatus(origin.route(Moq.Path.from("carla/truck1/front.hang")), patch);
	window.location.hash = "#truck=truck1%2Ffront";
	document.body.innerHTML = "<moq-carla></moq-carla>";
	const el = document.querySelector("moq-carla");
	if (!el) throw new Error("the element did not render");
	el.connection = connection;
	const find = <T extends HTMLElement = HTMLButtonElement>(selector: string) => {
		const found = el.shadowRoot?.querySelector<T>(`.truck[data-focused="true"] > .card ${selector}`);
		if (!found) throw new Error(`missing ${selector}`);
		return found;
	};
	await settled();
	while (find(".mode").textContent === "No status") await yieldNow();
	const gas = find(".touch-gas");
	const pointer = async (type: string) => {
		gas.dispatchEvent(new PointerEvent(type, { bubbles: true, cancelable: true, pointerId: 1, pointerType: "touch" }));
		await settled();
	};
	const held = () => gas.getAttribute("aria-pressed") === "true";
	return { find, gas, pointer, held, control: find(".control-btn"), hint: () => find(".hint").textContent };
}

test("holding a touch control takes over, and letting go keeps control until it is released", async () => {
	mockCoarsePointer();
	const { gas, pointer, held, control, hint } = await touch();
	expect(gas.disabled).toBe(false);
	expect(control.textContent).toBe("Take control");
	expect(hint()).toContain("Tap Take control");

	await pointer("pointerdown");
	expect(held()).toBe(true);
	expect(control.textContent).toBe("Release control");

	await pointer("pointerup");
	expect(held()).toBe(false);
	expect(control.textContent).toBe("Release control");

	// Releasing under a thumb that is still down must not leave its pedal held.
	await pointer("pointerdown");
	control.click();
	await settled();
	expect(held()).toBe(false);
	expect(control.textContent).toBe("Take control");
});

test("hiding the page lets go of the touch controls", async () => {
	mockCoarsePointer();
	const { pointer, held } = await touch();
	await pointer("pointerdown");
	expect(held()).toBe(true);
	hideTab(true);
	expect(held()).toBe(false);
});

test("a truck that cannot be driven is watch-only by touch", async () => {
	mockCoarsePointer();
	const { gas, pointer, held, control } = await touch({ estopped: true });
	expect(gas.disabled).toBe(true);
	expect(control.disabled).toBe(true);
	await pointer("pointerdown");
	expect(held()).toBe(false);
	expect(control.textContent).toBe("Take control");
});

test("the hint follows the pointer in use", async () => {
	const coarse = mockCoarsePointer();
	const { hint } = await touch();
	expect(hint()).not.toContain("W forward");
	coarse.set(false);
	await settled();
	expect(hint()).toContain("W forward");
});
