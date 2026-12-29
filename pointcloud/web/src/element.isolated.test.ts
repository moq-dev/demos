import { afterEach, expect, mock, test } from "bun:test";
import { yieldNow } from "@moq/clock";
import * as Json from "@moq/json";
import * as Moq from "@moq/net";
import { hideTab, lend, scroll, shadowed, tokens } from "@moq-demos/ui/test-dom";

// happy-dom has no GPU. Run the real controller, view and track reads on a manual display tick.
let repaint: FrameRequestCallback | undefined;
Object.assign(globalThis, {
	requestAnimationFrame: (fn: FrameRequestCallback) => {
		repaint = fn;
		return 1;
	},
	cancelAnimationFrame: () => {
		repaint = undefined;
	},
});
let released = 0;
Object.assign(HTMLCanvasElement.prototype, {
	getContext: () => ({ getExtension: () => ({ loseContext: () => released++ }) }),
});
mock.module("./renderer.ts", () => ({
	SHADING: ["RGB"],
	Renderer: class {
		draw() {}
		close() {}
	},
}));
const { default: PointCloudElement } = await import("@moq/demo-pointcloud/element");

afterEach(() => {
	document.body.replaceChildren();
	hideTab(false);
});

test("registers the element and inherits the site theme with Midnight Tide fallbacks", () => {
	expect(customElements.get("moq-pointcloud")).toBe(PointCloudElement);
	document.body.innerHTML =
		'<moq-pointcloud></moq-pointcloud><div style="--color-bg:#0f172a;--color-accent:#22c55e"><moq-pointcloud></moq-pointcloud></div>';
	const [alone, branded] = document.querySelectorAll("moq-pointcloud");
	expect(shadowed(alone)).toEqual([]);
	expect(tokens(alone)).toMatchObject({ "--color-bg": "#06121f", "--color-accent": "#6de3ff" });
	expect(tokens(branded)).toMatchObject({ "--color-bg": "#0f172a", "--color-accent": "#22c55e" });
});

test("invalid attributes suspend an attached element until repaired", () => {
	const el = new PointCloudElement();
	document.body.append(el);
	expect(el.connection.enabled.peek()).toBe(true);
	expect(() => {
		el.broadcast = "/bad";
	}).toThrow();
	expect(el.connection.enabled.peek()).toBe(false);
	el.broadcast = "valid";
	expect(el.connection.enabled.peek()).toBe(true);
	for (const [name, value] of [
		["broadcast", "/bad"],
		["url", "invalid"],
	]) {
		expect(() => el.attributeChangedCallback(name, null, value)).toThrow();
		expect(el.connection.enabled.peek()).toBe(false);
		el.attributeChangedCallback(name, value, null);
		expect(el.connection.enabled.peek()).toBe(true);
	}
	el.remove();
	expect(el.connection.enabled.peek()).toBe(false);
});

test("a compact stage releases all borrowed demand on pause, scroll, hide, change of path and detach", async () => {
	const { connection, origin } = lend();
	using route = origin.route(Moq.Path.from("pointcloud/warehouse"));
	const info = { timescale: Moq.Time.Timescale.MICRO };
	const track = route.broadcast.createTrack("manifest", info);
	const points = route.broadcast.createTrack("opaque", info);
	if (!track || !points) throw new Error("Cannot create tracks");
	const publisher = new Json.Snapshot.Producer({ track });
	const bounds = { min: [-1, 0, -1], max: [1, 1, 1] };
	const lods = { fine: { track: "opaque", maxPoints: 100 }, coarse: { track: "far", maxPoints: 20 } };
	publisher.update(
		{ version: 1, targetHz: 10, bounds, tiles: [{ id: "1", ...bounds, lods }] },
		Moq.Time.Timestamp.fromMicros(1),
	);
	const el = new PointCloudElement();
	const own = el.connection;
	el.compact = true;
	el.paused = true;
	el.connection = connection;
	el.url = "https://should-not-dial.example.com/";
	document.body.append(el);
	let now = 0;
	const check = async (wanted: boolean) => {
		await yieldNow();
		now += 110;
		repaint?.(now);
		await yieldNow();
		expect(own.enabled.peek()).toBe(false);
		expect(points.demand().wanted.peek()).toBe(wanted);
		expect(track.demand().wanted.peek()).toBe(false);
		expect(connection.url.peek()?.href).toBe("https://relay.example.com/kit");
	};
	try {
		scroll(el, true);
		await check(false);
		el.shadowRoot?.querySelector("button")?.click();
		await check(true);
		const orbit = el.shadowRoot?.querySelector<HTMLButtonElement>("#orbit");
		expect(orbit?.getAttribute("aria-pressed")).toBe("true");
		orbit?.click();
		route.withdraw();
		await check(false);
		route.announce();
		await check(true);
		expect(orbit?.getAttribute("aria-pressed")).toBe("false");
		const before = released;
		hideTab(true);
		expect(released).toBe(before + 1);
		await check(false);
		hideTab(false);
		await check(true);
		scroll(el, false);
		await check(false);
		scroll(el, true);
		await check(true);
		el.paused = true;
		await check(false);
		el.paused = false;
		await check(true);
		el.broadcast = "other";
		await check(false);
		expect(el.shadowRoot?.querySelector("canvas")?.classList.contains("interactive")).toBe(false);
		expect(el.shadowRoot?.querySelector(".notice")?.textContent).toContain("Producer offline");
		el.removeAttribute("broadcast");
		await check(true);
		el.remove();
		await check(false);
		expect(repaint).toBeUndefined();
	} finally {
		el.remove();
		publisher.close();
		origin.close();
	}
});
