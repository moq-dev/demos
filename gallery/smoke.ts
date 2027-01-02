// Opens every page of a deployed demo.moq.dev in headless Chromium and checks that each demo starts, reaches the relay
// and raises no error. The sites we link to are unreachable here, so an outage of theirs cannot fail a deploy. Run it
// locally with `just gallery-smoke`, or pass an origin.
import { strict as assert } from "node:assert";
import { extname } from "node:path";
import { prebuilt } from "@moq/demo-ui/vite-plugin-moq-assets";
import { type Browser, chromium, type Page } from "playwright";
import { chromiumOptions } from "../shared/test/chromium.ts";
import { awaitPropagation } from "../shared/test/propagation.ts";
import { type Page as DemoPage, demos } from "./src/demos.ts";
import { json } from "./src/render.ts";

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
const connects = (page: Page, tag: DemoPage["tag"]) =>
	page.waitForFunction((tag) => {
		const element = document.querySelector(tag);
		return element?.shadowRoot && element.connection.status.peek() === "connected";
	}, tag);

async function index(page: Page): Promise<void> {
	const featured = demos.find((demo) => demo.kind === "page");
	assert(featured);
	await connects(page, featured.tag);
	// Featured demo must unpause automatically and render its stage instead of staying behind its play button.
	await page.waitForFunction((tag) => {
		const element = document.querySelector<HTMLElement & { paused?: boolean }>(tag);
		const root = element?.shadowRoot;
		return Boolean(
			element &&
				!element.hasAttribute("paused") &&
				!element.paused &&
				root &&
				!root.querySelector(".embed__play") &&
				root.querySelector("canvas"),
		);
	}, featured.tag);
	// At least one demo is running, so the relay's announcements reach the badges.
	await page.locator(".live:visible").first().waitFor();
	const missing = await page.evaluate(async () => {
		const images = [...document.querySelectorAll<HTMLImageElement>(".card img")];
		for (const image of images) image.loading = "eager";
		await Promise.allSettled(images.map((image) => image.decode()));
		return images.filter((image) => !image.naturalWidth).map((image) => image.src);
	});
	assert.deepEqual(missing, [], "every card shows its poster");
	const hrefs = await page.locator(".card").evaluateAll((cards) => cards.map((card) => card.getAttribute("href")));
	assert.deepEqual(
		hrefs,
		demos.filter((demo) => demo !== featured).map((demo) => (demo.kind === "page" ? `/${demo.slug}` : demo.href)),
		"every card links to its demo",
	);
}

/** MoQ Boy is an empty page unless its prefix matches the games' announcements. */
async function lists(page: Page): Promise<void> {
	await connects(page, "moq-boy");
	await page.locator("moq-boy .boy__name").first().waitFor();
}

/** Fleet renders its POV stage, map, roster, and network stats HUD once active. */
async function fleet(page: Page): Promise<void> {
	await connects(page, "moq-fleet");
	await page.waitForFunction(() => {
		const root = document.querySelector("moq-fleet")?.shadowRoot;
		return Boolean(
			root?.querySelector(".board") && root.querySelector(".fleet-pov canvas") && root.querySelector(".network-stats"),
		);
	});
}

/** Fetch `path` until `valid` accepts the answer, since some Cloudflare machines lack a just-uploaded version. */
async function served(path: string, valid: (response: Response) => Promise<boolean>): Promise<void> {
	const deadline = performance.now() + TIMEOUT;
	for (;;) {
		const response = await fetch(new URL(path, origin), { signal: AbortSignal.timeout(TIMEOUT) });
		if (await valid(response)) break;
		assert(performance.now() < deadline, `${path} still answers ${response.status} with the wrong content`);
		await Bun.sleep(500);
	}
	console.info(`ok: ${path}`);
}

console.info(`smoke: ${origin}`);
const others = demos.flatMap((demo) => (demo.kind === "link" ? [new URL(demo.href).hostname] : []));
const unreachable = [...new Set(others)].map((host) => `MAP ${host} ~NOTFOUND`).join(",");
const browser = await chromium.launch(
	chromiumOptions("--enable-unsafe-swiftshader", `--host-resolver-rules=${unreachable}`),
);
try {
	await visit(browser, "/", index);
	// One at a time, since each may draw 3D on the CPU.
	for (const demo of demos)
		if (demo.kind === "page") {
			const check =
				demo.tag === "moq-boy" ? lists : demo.tag === "moq-fleet" ? fleet : (page: Page) => connects(page, demo.tag);
			await visit(browser, `/${demo.slug}`, check);
		}
	await served("/demos.json", async (r) => r.ok && (await r.text()) === json());
	// Verify every prebuilt @moq/watch worklet and WASM asset serves with its required MIME type.
	const assets = prebuilt(import.meta.dir, ["@moq/watch"]);
	await Promise.all(
		[...assets.keys()].map((name) => {
			const expected = extname(name) === ".wasm" ? /^application\/wasm\b/i : /^(text|application)\/javascript\b/i;
			return served(`/assets/${name}`, async (r) => r.ok && expected.test(r.headers.get("content-type") ?? ""));
		}),
	);
	if (deployed) {
		await served(
			"/",
			async (r) =>
				r.ok &&
				Boolean(r.headers.get("content-security-policy")) &&
				r.headers.get("x-content-type-options") === "nosniff",
		);
		await served("/no-such-demo", async (r) => r.status === 404 && /There is no demo here/.test(await r.text()));
	}
	console.info("smoke passed");
} finally {
	await browser.close();
}
