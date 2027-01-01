import { expect, mock, onTestFinished, test } from "bun:test";
import { Duration, timeoutSignal } from "@moq/clock";
import { Manual } from "@moq/clock/test";
import type * as Moq from "@moq/net";
import { Effect, Signal } from "@moq/signals";
import { hideTab, lend, scroll } from "../../test/test-dom.ts";
import { borrow } from "./connection.ts";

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
	const media = mock(() => ({ video, controlMs: undefined as number | undefined }));
	const { element } = new NetworkStatsHud(effect, { connection: () => link, media });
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
	return { button, element, effect, media, video, stats, status, probe, sample, advance, clock };
}

test("one probe subscription at 1 Hz, transport and sparklines only at 4 Hz while open", async () => {
	const { button, element, media, video, stats, probe, sample, advance } = await mount();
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
