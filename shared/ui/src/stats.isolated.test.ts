import { expect, mock, onTestFinished, test } from "bun:test";
import { Duration, timeoutSignal } from "@moq/clock";
import { Manual } from "@moq/clock/test";
import type * as Moq from "@moq/net";
import { Effect, Signal } from "@moq/signals";
import { hideTab, lend, scroll } from "../../test/test-dom.ts";
import { borrow } from "./connection.ts";
import type { MediaStats } from "./stats.ts";

const { NetworkStatsHud } = await import("./stats.ts");

class Counted<T> extends Signal<T> {
	active = 0;
	override subscribe(listener: (value: T) => void) {
		this.active++;
		const stop = super.subscribe(listener);
		return () => {
			this.active--;
			stop();
		};
	}
}

async function mount() {
	const clock = new Manual();
	const installed = clock.install();
	const { connection, origin } = lend();
	const probe = new Counted<Moq.Connection.Probe | undefined>({
		rtt: Duration.millis(12),
		estimatedRecvRate: 12000000,
	});
	const sample = new Counted<Moq.Connection.Sample | undefined>(undefined);
	const status = new Signal<Moq.Connection.Status>("connected");
	const stats = mock(async (): Promise<Moq.Connection.Stats | undefined> => undefined);
	Object.assign(connection, { probe, sample, status, stats });
	const link = borrow(connection);
	expect(Object.isFrozen(link)).toBe(true);
	for (const key of ["transport", "sample", "liveness"] as const) expect("set" in link[key]).toBe(false);
	const effect = new Effect();
	const video = { frames: 0, bytes: 0, late: 2, stalls: 3, stalled: Duration.millis(120) };
	const media = mock((): MediaStats => ({ video }));
	const hud = new NetworkStatsHud(effect, { connection: () => link, media });
	const { element } = hud;
	document.body.append(element);
	const button = element.querySelector("button");
	if (!button) throw new Error("missing pill");
	onTestFinished(() => {
		effect.close();
		element.remove();
		origin.close();
		hideTab(false);
		installed.close();
	});
	const advance = (ms = 0) => clock.advance(Duration.millis(ms));
	scroll(button, true);
	await advance();
	return { hud, button, element, effect, media, video, stats, status, probe, sample, advance, clock };
}

test("one probe subscription at 1 Hz, transport and sparklines only at 4 Hz while open", async () => {
	const { hud, button, element, media, video, stats, probe, sample, advance } = await mount();
	expect(hud.open.peek()).toBe(false);
	const reads = media.mock.calls.length;
	expect([probe.active, sample.active]).toEqual([1, 0]);
	expect(button.textContent).toContain("Relay 12 ms");
	video.bytes += 250000;
	await advance(999);
	expect(media).toHaveBeenCalledTimes(reads);
	await advance(1);
	expect(media).toHaveBeenCalledTimes(reads + 1);
	expect(button.textContent).toContain("2.0 Mbps · QUIC");
	expect(stats).not.toHaveBeenCalled();
	expect(element.querySelector("canvas")).toBeNull();
	button.click();
	await advance();
	expect(hud.open.peek()).toBe(true);
	expect(element.querySelectorAll("canvas")).toHaveLength(3);
	expect([probe.active, sample.active]).toEqual([1, 1]);
	expect(stats).toHaveBeenCalledTimes(1);
	stats.mockResolvedValue({
		estimatedSendRate: 64000,
		creditStalls: 4,
		creditStalled: Duration.millis(75),
		packetsLost: 3,
		bytesLost: 100,
	});
	media.mockReturnValue({ video, controlMs: 23 });
	video.frames += 6;
	await advance(249);
	expect(stats).toHaveBeenCalledTimes(1);
	await advance(1);
	expect(element.textContent).toContain("24.0 fps");
	await advance(750);
	expect(stats).toHaveBeenCalledTimes(5);
	expect(button.textContent).toContain("Control 23 ms");
	for (const value of [
		"Relay hop RTT12 ms",
		"Downlink est.12.0 Mbps",
		"Uplink est.64 kbps",
		"Packets lost3",
		"Bytes lost100",
		"Credit stalls4 · 75 ms",
		"Video stalls3 · 120 ms",
	])
		expect(element.querySelector("dl")?.textContent).toContain(value);
	button.click();
	await advance(1000);
	expect(stats).toHaveBeenCalledTimes(5);
	expect([probe.active, sample.active]).toEqual([1, 0]);
});

test("only the open panel observes transport samples when PROBE has no measurement", async () => {
	const { button, probe, sample, clock, stats, advance } = await mount();
	probe.set(undefined);
	sample.set({ at: clock.now(), rtt: Duration.millis(37) });
	await advance(1000);
	expect(button.textContent).toContain("Relay —");
	button.click();
	await advance(250);
	expect(button.textContent).toContain("Relay 37 ms");
	expect(stats).not.toHaveBeenCalled();
	button.click();
	await advance(1000);
	expect(button.textContent).toContain("Relay —");
});

test.each(["off screen", "hidden", "disconnected", "paused/unmounted"])(
	"%s releases polling and subscriptions",
	async (reason) => {
		const { button, effect, media, stats, status, probe, sample, advance, clock } = await mount();
		button.click();
		await advance(250);
		expect(sample.active).toBe(1);
		if (reason === "hidden") hideTab(true);
		else if (reason === "off screen") scroll(button, false);
		else if (reason === "disconnected") status.set("disconnected");
		else effect.close();
		await advance();
		const calls = media.mock.calls.length;
		expect([probe.active, sample.active]).toEqual([0, 0]);
		const next = timeoutSignal(Duration.secs(60));
		await clock.fire();
		expect(next.aborted).toBe(true);
		expect(media).toHaveBeenCalledTimes(calls);
		expect(stats).toHaveBeenCalledTimes(2);
	},
);

test("keyboard stays inside the HUD and a click outside closes it", async () => {
	const { button, element, advance, effect } = await mount();
	const escaped = mock(() => {});
	effect.event(document, "keydown", escaped);
	const press = async (target: Element, key: string) => {
		const native = target.dispatchEvent(new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true }));
		// happy-dom does not synthesize a button's native click.
		if (native && target === button && (key === "Enter" || key === " ")) button.click();
		await advance();
	};
	await press(button, "Enter");
	expect(button.getAttribute("aria-expanded")).toBe("true");
	const panel = element.querySelector("section");
	if (!panel) throw new Error("missing popover");
	await press(panel, "Enter");
	await press(panel, " ");
	await press(panel, "Escape");
	expect(button.getAttribute("aria-expanded")).toBe("false");
	await press(button, " ");
	expect(escaped).not.toHaveBeenCalled();
	expect(button.getAttribute("aria-expanded")).toBe("true");
	document.body.click();
	await advance();
	expect(button.getAttribute("aria-expanded")).toBe("false");
});

/** The value shown beside `key` in the open panel. */
function cell(element: Element, key: string) {
	const dt = [...element.querySelectorAll("dt")].find((dt) => dt.textContent === key);
	return dt?.nextElementSibling;
}

test("a measured round trip of 0 ms is a reading, from PROBE or the transport", async () => {
	const { button, element, probe, stats, advance } = await mount();
	probe.set({ rtt: Duration.ZERO });
	await advance(1000);
	expect(button.textContent).toContain("Relay 0 ms");
	probe.set(undefined);
	stats.mockResolvedValue({ rtt: Duration.ZERO, estimatedSendRate: 64000 });
	button.click();
	await advance(250);
	expect(button.textContent).toContain("Relay 0 ms");
	expect(cell(element, "Relay hop RTT")?.textContent).toBe("0 ms");
});

test("opening and closing the panel between samples leaves the rates alone", async () => {
	const { button, element, video, advance } = await mount();
	video.bytes += 250000;
	video.frames += 30;
	await advance(1000);
	expect(button.textContent).toContain("2.0 Mbps");
	// A toggle in the same instant, then others just after a burst.
	button.click();
	await advance();
	expect(button.textContent).toContain("2.0 Mbps");
	expect(element.textContent).toContain("30.0 fps");
	for (const ms of [5, 10]) {
		await advance(ms);
		video.bytes += 10000;
		video.frames += 1;
		button.click();
		await advance();
		expect(button.textContent).toContain("2.0 Mbps");
	}
	// The burst counts over the whole time since the last sample: 20 kB in 265 ms.
	await advance(250);
	expect(button.getAttribute("aria-expanded")).toBe("true");
	expect(button.textContent).toContain("604 kbps");
	expect(element.textContent).toContain("7.5 fps");
});

test("a stream whose counter starts or resets mid-sample leaves the total unknown, not low", async () => {
	const { button, media, video, advance } = await mount();
	const audio = { bytes: 0, late: 0, stalls: 0, stalled: Duration.ZERO, underruns: 0 };
	media.mockImplementation(() => ({ video, audio }));
	await advance(1000);
	expect(button.textContent).toContain("· — ·");
	const play = async () => {
		video.bytes += 250000;
		audio.bytes += 12500;
		await advance(1000);
	};
	await play();
	expect(button.textContent).toContain("2.1 Mbps");
	video.bytes = 1000;
	audio.bytes += 12500;
	await advance(1000);
	expect(button.textContent).toContain("· — ·");
	await play();
	expect(button.textContent).toContain("2.1 Mbps");
});

test("the panel shows transport counters as soon as they are read", async () => {
	const { button, element, stats, advance } = await mount();
	stats.mockResolvedValue({ packetsLost: 3 });
	button.click();
	await advance();
	expect(stats).toHaveBeenCalledTimes(1);
	expect(cell(element, "Packets lost")?.textContent).toBe("3");
	stats.mockResolvedValue({ packetsLost: 4 });
	await advance(250);
	expect(cell(element, "Packets lost")?.textContent).toBe("4");
});

test.each(["unmounted", "disconnected", "folded"])(
	"transport counters that arrive once %s are dropped",
	async (reason) => {
		const { button, effect, probe, stats, status, advance } = await mount();
		probe.set(undefined);
		const reading = Promise.withResolvers<Moq.Connection.Stats>();
		stats.mockReturnValue(reading.promise);
		button.click();
		await advance();
		if (reason === "unmounted") effect.close();
		else if (reason === "folded") button.click();
		else status.set("disconnected");
		await advance();
		const label = button.textContent;
		reading.resolve({ rtt: Duration.millis(37) });
		await advance();
		expect(button.textContent).toBe(label);
		expect(label).not.toContain("37 ms");
	},
);

test("a stats() read that outlives the open panel leaves the folded pill's newer readings alone", async () => {
	const { button, media, video, stats, advance } = await mount();
	const reading = Promise.withResolvers<Moq.Connection.Stats | undefined>();
	stats.mockReturnValue(reading.promise);
	media.mockReturnValue({ video, controlMs: 23 });
	button.click();
	await advance();
	media.mockReturnValue({ video, controlMs: 41 });
	button.click();
	await advance();
	expect(button.textContent).toContain("Control 41 ms");
	reading.resolve(undefined);
	await advance();
	expect(button.textContent).toContain("Control 41 ms");
});

test("rows update in place and keep their order, so their text can be selected", async () => {
	const { button, element, media, video, stats, advance } = await mount();
	stats.mockResolvedValue({ packetsLost: 3 });
	button.click();
	await advance(250);
	const nodes = () => [...element.querySelectorAll("dl > *")].flatMap((node) => [node, node.firstChild]);
	const before = nodes();
	const late = cell(element, "Video late");
	video.late = 9;
	await advance(250);
	expect(late?.textContent).toBe("9");
	expect(nodes()).toEqual(before);
	for (const [i, node] of nodes().entries()) expect(node).toBe(before[i]);

	const keys = () => [...element.querySelectorAll("dt")].map((dt) => dt.textContent);
	const order = keys();
	media.mockImplementation(() => ({ video, controlMs: 23, extra: { Emulator: "here" } }));
	await advance(250);
	expect(keys()).toEqual(["Control RTT", ...order, "Emulator"]);
	expect(cell(element, "Video late")).toBe(late);
	media.mockImplementation(() => ({ video }));
	await advance(250);
	expect(keys()).toEqual(order);
	expect(cell(element, "Video late")).toBe(late);
});

test("connecting shows Connecting… without closing an open HUD, while disconnected shows Offline and closes it", async () => {
	const { hud, button, element, status, advance } = await mount();
	button.click();
	await advance();
	expect(hud.open.peek()).toBe(true);
	status.set("connecting");
	await advance();
	expect(button.textContent).toBe("Connecting…");
	expect(button.title).toBe("Connecting…");
	expect(hud.open.peek()).toBe(true);
	expect(element.querySelector("section")).toBeNull();
	status.set("connected");
	await advance();
	expect(hud.open.peek()).toBe(true);
	expect(element.querySelector("section")).not.toBeNull();
	status.set("disconnected");
	await advance();
	expect(button.textContent).toBe("Offline");
	expect(hud.open.peek()).toBe(false);
});

test("closed pill does not swallow Escape, while open pill/panel handles Escape", async () => {
	const { button, advance, effect } = await mount();
	const escaped = mock(() => {});
	effect.event(document, "keydown", escaped);
	const closedEsc = new KeyboardEvent("keydown", { key: "Escape", bubbles: true, cancelable: true });
	button.dispatchEvent(closedEsc);
	await advance();
	expect(escaped).toHaveBeenCalledTimes(1);
	expect(closedEsc.defaultPrevented).toBe(false);

	button.click();
	await advance();
	const openEsc = new KeyboardEvent("keydown", { key: "Escape", bubbles: true, cancelable: true });
	button.dispatchEvent(openEsc);
	await advance();
	expect(escaped).toHaveBeenCalledTimes(1);
	expect(openEsc.defaultPrevented).toBe(true);
	expect(button.getAttribute("aria-expanded")).toBe("false");
});

test("cached stats() fallback clears once link.sample becomes defined", async () => {
	const { button, element, sample, stats, clock, advance } = await mount();
	stats.mockResolvedValue({ packetsLost: 9 });
	button.click();
	await advance();
	expect(cell(element, "Packets lost")?.textContent).toBe("9");

	sample.set({ at: clock.now(), packetsLost: 2 });
	await advance(250);
	expect(cell(element, "Packets lost")?.textContent).toBe("2");

	// When link.sample clears and link.stats() is still pending across the next tick, stale 9 must not reappear.
	const pending = Promise.withResolvers<Moq.Connection.Stats | undefined>();
	stats.mockReturnValue(pending.promise);
	sample.set(undefined);
	await advance(250);
	await advance(250);
	expect(cell(element, "Packets lost")).toBeUndefined();
	pending.resolve(undefined);
	await advance();
});

test("audioOnly uses neutral defaults and supports custom audioLabels", async () => {
	const clock = new Manual();
	const installed = clock.install();
	const { connection, origin } = lend();
	const status = new Signal<Moq.Connection.Status>("connected");
	Object.assign(connection, { status, stats: async () => undefined });
	const link = borrow(connection);
	const effect = new Effect();
	const audio = { bytes: 0, late: 0, stalls: 0, stalled: Duration.ZERO, underruns: 0 };
	let sentAudioBytes = 0;
	const hud = new NetworkStatsHud(effect, {
		connection: () => link,
		media: () => ({ audio, sentAudioBytes }),
		audioOnly: true,
		audioLabels: { sent: "Caller audio", received: "Agent audio" },
	});
	const defaultHud = new NetworkStatsHud(effect, {
		connection: () => link,
		media: () => ({ audio, sentAudioBytes }),
		audioOnly: true,
	});
	document.body.append(hud.element, defaultHud.element);
	onTestFinished(() => {
		effect.close();
		hud.element.remove();
		defaultHud.element.remove();
		origin.close();
		installed.close();
	});
	const b1 = hud.element.querySelector("button");
	const b2 = defaultHud.element.querySelector("button");
	if (!b1 || !b2) throw new Error("missing buttons");
	scroll(b1, true);
	scroll(b2, true);
	await clock.advance(Duration.ZERO);
	b1.click();
	b2.click();
	await clock.advance(Duration.ZERO);
	audio.bytes += 8000;
	sentAudioBytes += 4000;
	await clock.advance(Duration.millis(250));
	expect(cell(hud.element, "Caller audio")?.textContent).toBeDefined();
	expect(cell(hud.element, "Agent audio")?.textContent).toBeDefined();
	expect(cell(defaultHud.element, "Sent audio")?.textContent).toBeDefined();
	expect(cell(defaultHud.element, "Received audio")?.textContent).toBeDefined();
});

test("open HUD shares one getComputedStyle read per tick, reuses label nodes, and coalesces read/draw", async () => {
	const callbacks: ResizeObserverCallback[] = [];
	const OrigRO = globalThis.ResizeObserver;
	globalThis.ResizeObserver = class {
		constructor(cb: ResizeObserverCallback) {
			callbacks.push(cb);
		}
		observe() {}
		unobserve() {}
		disconnect() {}
	} as unknown as typeof ResizeObserver;
	onTestFinished(() => {
		globalThis.ResizeObserver = OrigRO;
	});

	const { button, element, video, stats, advance } = await mount();
	stats.mockResolvedValue({ packetsLost: 1 });
	button.click();
	await advance();

	const labelSpan = button.querySelectorAll("span")[1];
	const initialChildren = [...labelSpan.childNodes];
	let styleCalls = 0;
	const origStyle = globalThis.getComputedStyle;
	globalThis.getComputedStyle = ((...args: Parameters<typeof getComputedStyle>) => {
		styleCalls++;
		// A host's `light-dark()` token: only the computed color is one a canvas can draw.
		return {
			outlineColor: `resolved ${(args[0] as HTMLElement).style.outlineColor}`,
			textDecorationColor: `resolved ${(args[0] as HTMLElement).style.textDecorationColor}`,
			getPropertyValue: () => "light-dark(#111111, #eeeeee)",
		} as unknown as CSSStyleDeclaration;
	}) as typeof getComputedStyle;
	onTestFinished(() => {
		globalThis.getComputedStyle = origStyle;
	});
	let rectCalls = 0;
	const contexts: { strokeStyle: string }[] = [];
	for (const canvas of element.querySelectorAll("canvas")) {
		const ctx = {
			strokeStyle: "",
			fillStyle: "",
			lineWidth: 1,
			lineJoin: "",
			createLinearGradient: () => ({ addColorStop() {} }),
			setTransform() {},
			clearRect() {},
			beginPath() {},
			moveTo() {},
			lineTo() {},
			closePath() {},
			fill() {},
			stroke() {},
		};
		contexts.push(ctx);
		Object.assign(canvas, {
			getContext: () => ctx,
			getBoundingClientRect: () => {
				rectCalls++;
				return { width: 120, height: 32 };
			},
		});
	}
	for (const cb of callbacks) {
		cb(
			[
				{
					contentBoxSize: [{ inlineSize: 120, blockSize: 32 }],
					contentRect: { width: 120, height: 32 },
				} as unknown as ResizeObserverEntry,
			],
			{} as ResizeObserver,
		);
	}
	rectCalls = 0;
	styleCalls = 0;
	// Four ticks (1 second) with link.sample unset: 1 getComputedStyle per tick across 3 graphs = 4 total, 0 forced rects.
	for (let i = 0; i < 4; i++) {
		video.bytes += 10_000;
		video.frames += 15;
		await advance(250);
	}
	expect(styleCalls).toBe(4);
	expect(rectCalls).toBe(0);
	expect(contexts.map((ctx) => ctx.strokeStyle)).toEqual([
		"resolved var(--_accent)",
		"resolved var(--_marker)",
		"resolved var(--_accent)",
	]);
	// Persistent text and <b> nodes are never replaced.
	expect([...labelSpan.childNodes]).toEqual(initialChildren);
});
