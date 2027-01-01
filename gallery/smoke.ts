// Opens every page of a deployed demo.moq.dev in headless Chromium and checks that each demo starts, reaches the relay
// and raises no error, and that every link to another site works. Run locally with `just gallery-smoke` or pass an origin.
import { strict as assert } from "node:assert";
import { type Browser, chromium, type Page } from "playwright";
import { chromiumOptions } from "../shared/test/chromium.ts";
import { awaitPropagation } from "../shared/test/propagation.ts";
import { type Demo, demos } from "./src/demos.ts";

const input = process.argv[2];
if (!input || !URL.canParse(input)) throw new Error("usage: bun smoke.ts <origin>, such as https://demo.moq.dev");
const { origin } = new URL(input);
const deployed = origin.startsWith("https:");

const TIMEOUT = 30_000;

/** Run `check` on a page of its own, then fail on any error the page raised meanwhile. */
async function visit(browser: Browser, path: string, check: (page: Page) => Promise<unknown>): Promise<void> {
	const start = performance.now();
	const page = await browser.newPage({ viewport: { width: 800, height: 600 } });
	page.setDefaultTimeout(TIMEOUT);
	const errors: string[] = [];
	page.on("pageerror", (error) => errors.push(error.message));
	try {
		await awaitPropagation(page, origin);
		await page.goto(new URL(path, origin).href);
		await check(page);
		assert.deepEqual(errors, []);
	} catch (error) {
		throw new Error(`${path} failed${errors.length ? ` after page errors: ${errors.join("; ")}` : ""}`, {
			cause: error,
		});
	} finally {
		await page.close();
	}
	console.info(`ok: ${path} (${Math.round(performance.now() - start)} ms)`);
}

/** Wait for a demo's element to register and its connection to reach the relay. */
const connects = (page: Page, tag: string) =>
	page.waitForFunction((tag) => {
		const element = document.querySelector(tag as "moq-stage");
		return element?.shadowRoot && element.connection.status.peek() === "connected";
	}, tag);

async function index(page: Page): Promise<void> {
	await connects(page, "moq-stage");
	// At least one demo is running, so the relay's announcements reach the badges.
	await page.locator(".live:visible").first().waitFor();
	const missing = await page.evaluate(async () => {
		const images = [...document.querySelectorAll<HTMLImageElement>(".card img")];
		for (const image of images) image.loading = "eager";
		await Promise.allSettled(images.map((image) => image.decode()));
		return images.filter((image) => !image.naturalWidth).map((image) => image.src);
	});
	assert.deepEqual(missing, [], "every card shows its poster");
}

async function links(list: readonly Demo[]): Promise<void> {
	await Promise.all(
		list.map(async (demo) => {
			if (demo.kind !== "link") return;
			const response = await fetch(demo.href, { signal: AbortSignal.timeout(TIMEOUT) });
			assert(response.ok, `${demo.href} answered ${response.status}`);
		}),
	);
	console.info("ok: every link to another site works");
}

console.info(`smoke: ${origin}`);
const browser = await chromium.launch(chromiumOptions("--enable-unsafe-swiftshader"));
try {
	await visit(browser, "/", index);
	// One at a time, since each may draw 3D on the CPU.
	for (const demo of demos)
		if (demo.kind === "page") await visit(browser, `/${demo.slug}`, (page) => connects(page, demo.tag));
	if (deployed) {
		const missing = await fetch(new URL("/no-such-demo", origin));
		assert.equal(missing.status, 404);
		assert.match(await missing.text(), /There is no demo here/);
		const list = await fetch(new URL("/demos.json", origin));
		assert.equal(((await list.json()) as unknown[]).length, demos.length);
		await links(demos);
	}
	console.info("smoke passed");
} finally {
	await browser.close();
}
