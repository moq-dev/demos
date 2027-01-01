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
	const demo = (connection.origin.peek() ?? (await connection.origin.changed()))?.route(Moq.Path.from("bbb.hang"));
	assert(demo);

	const browser = await t.open(() => chromium.launch(chromiumOptions("--enable-unsafe-swiftshader")));
	const open = async (name: string) => {
		const page = await browser.newPage();
		t.observe(name, page);
		await page.goto(origin);
		const badge = (path: string) => page.locator(`[data-broadcast="${path}"]`);
		await Promise.all([badge("bbb.hang").waitFor(), badge("boy").waitFor()]);
		return { page, badge };
	};
	const [parked, watching] = await Promise.all([open("parked"), open("watching")]);
	await t.step("a hidden tab stops watching and keeps its badges", async () => {
		await hide(parked.page, true);
		demo.close();
		await watching.badge("bbb.hang").waitFor({ state: "hidden" });
		// Time for the hidden tab to hear of it too, were it still watching.
		await Bun.sleep(500);
		assert(await parked.badge("bbb.hang").isVisible());
	});
	await t.step("showing it again clears only the stale badge", async () => {
		await hide(parked.page, false);
		await parked.badge("bbb.hang").waitFor({ state: "hidden" });
		assert(await parked.badge("boy").isVisible());
	});
});
