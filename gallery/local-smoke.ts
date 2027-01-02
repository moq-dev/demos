// Run the deployed-origin smoke against a private dev server, relay and game, then stop a demo behind a hidden tab.
// Run it with `just gallery-smoke`.
import { strict as assert } from "node:assert";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import * as Moq from "@moq/net";
import { chromium, type Page } from "playwright";
import { createServer } from "vite";
import { chromiumOptions } from "../shared/test/chromium.ts";
import { testRom } from "../shared/test/rom.ts";
import { smoke } from "../shared/test/smoke.ts";
import { demos } from "./src/demos.ts";

/** The listed broadcast that this stands in for, then stops. */
const stopped = demos.find(({ slug }) => slug === "watch")?.broadcast;
assert(stopped);

/** Hide or show a tab. Playwright keeps every real one visible. */
const hide = (page: Page, hidden: boolean) =>
	page.evaluate((hidden) => {
		Object.defineProperty(document, "hidden", { value: hidden, configurable: true });
		document.dispatchEvent(new Event("visibilitychange"));
	}, hidden);

await smoke(async (t) => {
	const dir = mkdtempSync(join(tmpdir(), "gallery-smoke-"));
	t.defer(() => rmSync(dir, { recursive: true, force: true }));
	const rom = join(dir, "smoke.gbc");
	writeFileSync(rom, testRom());

	const relay = await t.relay();
	t.producer("moq-boy", "--connect", relay, "--rom", rom, "--prefix-game", "boy", "--prefix-viewer", "viewer/boy");
	process.env.VITE_RELAY_URL = relay;
	const origin = await t.serve((server) =>
		createServer({ root: import.meta.dir, server: { middlewareMode: true, open: false, ws: { server } } }),
	);
	await t.run("bun", "smoke.ts", origin);

	// A demo that stops on cue, since the relay takes seconds to notice that a game exited.
	const connection = new Moq.Connection({ url: new URL(relay), share: false });
	t.defer(() => connection.close());
	const relayOrigin = connection.origin.peek() ?? (await connection.origin.changed());
	assert(relayOrigin);
	const demo = relayOrigin.route(Moq.Path.from(stopped));
	assert(demo);

	const browser = await t.open(() => chromium.launch(chromiumOptions("--enable-unsafe-swiftshader")));
	const open = async (name: string) => {
		const page = await browser.newPage();
		t.observe(name, page);
		await page.goto(origin);
		const badge = (path: string) => page.locator(`[data-broadcast="${path}"]`);
		await Promise.all([badge(stopped).waitFor(), badge("boy").waitFor()]);
		return { page, badge };
	};
	const [parked, watching] = await Promise.all([open("parked"), open("watching")]);
	await t.step("a hidden tab closes its relay socket and keeps its badges", async () => {
		await hide(parked.page, true);
		await parked.page.waitForFunction(() => {
			const el = document.querySelector<
				HTMLElement & { connection?: { enabled: { peek(): boolean }; status: { peek(): string } } }
			>(".featured > [url]");
			return el?.connection?.enabled.peek() === false && el.connection.status.peek() === "disconnected";
		});
		demo.close();
		await watching.badge(stopped).waitFor({ state: "hidden" });
		// Round-trip a fresh announcement through the same relay to prove a hidden tab
		// neither drops stale badges nor receives subsequent announcements.
		const probe = relayOrigin.route(Moq.Path.from("fleet/status"));
		try {
			await watching.badge("fleet/status").waitFor({ state: "visible" });
			await parked.page.evaluate(
				() => new Promise<void>((resolve) => requestAnimationFrame(() => requestAnimationFrame(() => resolve()))),
			);
			const disconnected = await parked.page.evaluate(() => {
				const el = document.querySelector<
					HTMLElement & { connection?: { enabled: { peek(): boolean }; status: { peek(): string } } }
				>(".featured > [url]");
				return el?.connection?.enabled.peek() === false && el.connection.status.peek() === "disconnected";
			});
			assert(disconnected);
			assert(await parked.badge(stopped).isVisible());
			assert(!(await parked.badge("fleet/status").isVisible()));
		} finally {
			probe.close();
		}
		await watching.badge("fleet/status").waitFor({ state: "hidden" });
	});
	await t.step("showing it again reconnects and clears only the stale badge", async () => {
		await hide(parked.page, false);
		await parked.page.waitForFunction(() => {
			const el = document.querySelector<
				HTMLElement & { connection?: { enabled: { peek(): boolean }; status: { peek(): string } } }
			>(".featured > [url]");
			return el?.connection?.enabled.peek() === true && el.connection.status.peek() === "connected";
		});
		await parked.badge(stopped).waitFor({ state: "hidden" });
		assert(await parked.badge("boy").isVisible());
	});
	await t.step("pagehide closes the socket and pageshow reconnects", async () => {
		await parked.page.evaluate(() => window.dispatchEvent(new Event("pagehide")));
		await parked.page.waitForFunction(() => {
			const el = document.querySelector<
				HTMLElement & { connection?: { enabled: { peek(): boolean }; status: { peek(): string } } }
			>(".featured > [url]");
			return el?.connection?.enabled.peek() === false && el.connection.status.peek() === "disconnected";
		});
		await parked.page.evaluate(() => window.dispatchEvent(new Event("pageshow")));
		await parked.page.waitForFunction(() => {
			const el = document.querySelector<
				HTMLElement & { connection?: { enabled: { peek(): boolean }; status: { peek(): string } } }
			>(".featured > [url]");
			return el?.connection?.enabled.peek() === true && el.connection.status.peek() === "connected";
		});
	});
});
