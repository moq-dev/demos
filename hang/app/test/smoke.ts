// Joins a deployed hang.live from two headless Chromium pages with fake cameras and checks that each
// lists the other by name, reading only what the shipped page shows: A starts the room from the landing page and
// B opens its link, as a second tab would. Run locally with `just hang-smoke` or pass a deployed origin.
import assert from "node:assert/strict";
import * as Moq from "@moq/net";
import * as Playwright from "playwright";
import { chromiumEnvironment } from "../../../shared/test/chromium.ts";
import { awaitPropagation, PROPAGATION, retryable, retryPropagation } from "../../../shared/test/propagation.ts";
import { Steps } from "../../../shared/test/smoke.ts";
import { parseWatch } from "../src/protocol";
import { isRenderError } from "./console.ts";

const args = process.argv.slice(2);
const runWatch = args.includes("--watch");
const positional = args.filter((arg) => arg !== "--watch");
const [target, indexPath] = positional;
if (!target || positional.length > 2 || positional.some((arg) => arg.startsWith("-"))) {
	throw new Error("usage: bun test/smoke.ts <origin> [index.html] [--watch], such as https://hang.live");
}
const origin = new URL(target);
// A just-deployed build's exact page, which the single-page fallback serves for the room: while Cloudflare
// propagates a deploy, a page may still come from the previous build, which must not stand in for this one.
const expected = indexPath ? await Bun.file(indexPath).text() : undefined;

// A fresh room under a prefix kept for the smoke, so neither a visitor nor an overlapping run changes who is in it.
// Rooms are not stored and each tab joins as its own `guest/` path, so a run leaves nothing behind.
const room = `hang-smoke-${crypto.randomUUID()}`;
const url = new URL(`/@${room}`, origin);
const TIMEOUT = 30_000;
const steps = new Steps();
const { errors } = steps;
// Each page's recent console output and what it shows, printed when a step fails.
const opened: { name: string; page: Playwright.Page; console: string[] }[] = [];

// Opens `target`, the landing page or a room, as a guest with a known name.
async function open(browser: Playwright.Browser, name: string, target: URL): Promise<Playwright.Page> {
	// SwiftShader draws the full-page canvas on the CPU every frame, so keep it small for a CI runner.
	const page = await browser.newPage({ viewport: { width: 320, height: 240 } });
	page.setDefaultTimeout(TIMEOUT);
	const log: string[] = [];
	opened.push({ name, page, console: log });
	page.on("pageerror", (error) => {
		errors.push(`${name}: ${error.message}`);
		log.push(`pageerror: ${error.message}`);
	});
	page.on("console", (message) => {
		if (isRenderError(message.text())) errors.push(`${name}: ${message.text()}`);
		log.push(`${message.type()}: ${message.text()}`);
		if (log.length > 100) log.shift();
	});
	await page.addInitScript((name) => {
		// A returning guest's saved name, so the other page can tell this one apart.
		localStorage.setItem("settings.account.name", name);
	}, name);
	if (target.searchParams.has("watch")) await page.addInitScript(measureWatch);
	await awaitPropagation(page, target.origin);
	let stale: Error | undefined;
	if (expected !== undefined) {
		// A location can serve either build until the deploy reaches all of its machines, so refetch the page
		// until it is this build's before the browser loads it.
		await page.route(target.href, async (route) => {
			if (!retryable(route)) return route.continue();
			let matched = false;
			const response = await retryPropagation(
				() => route.fetch(),
				async (response) => {
					// Ignore the beacon Cloudflare Web Analytics inserts in served pages.
					const served = (await response.text())
						.split("\n")
						.filter((line) => !line.startsWith('<script type="module" src="https://static.cloudflareinsights.com/'))
						.join("\n");
					matched = served === expected;
					return matched;
				},
			);
			if (matched) return route.fulfill({ response });
			stale = new Error(`${name} was served a page other than ${indexPath} for 30 s`);
			return route.abort();
		});
	}
	await page.goto(target.href, { timeout: PROPAGATION + TIMEOUT }).catch((error) => {
		throw stale ?? error;
	});
	return page;
}

// Both entry paths start with capture off, even on the narrow toolbar.
async function captureOff(page: Playwright.Page): Promise<void> {
	for (const kind of ["camera", "microphone"]) {
		if (
			(await page.getByRole("switch", { name: `Toggle ${kind}`, exact: true }).getAttribute("aria-checked")) !== "false"
		) {
			throw new Error(`${kind} was already enabled on entry`);
		}
	}
}

async function enableCamera(page: Playwright.Page): Promise<void> {
	await page.getByRole("switch", { name: "Toggle camera", exact: true }).click();
	await page.locator('[role="switch"][aria-label="Toggle camera"][data-state="live"]').waitFor();
}

// Waits until the room's screen-reader list names `other` and nobody else.
async function lists(page: Playwright.Page, other: string): Promise<void> {
	const others = page.getByRole("list", { name: "Others in this hang", exact: true }).getByRole("listitem");
	await others.and(page.getByText(other, { exact: true })).waitFor();
	const names = await others.allTextContents();
	if (names.length !== 1) throw new Error(`expected only ${other} in the room, got ${names.join(", ")}`);
}

const browsers: Playwright.Browser[] = [];

// Each page gets its own Chromium: pages of one browser share its one GPU process, where SwiftShader queues
// B's synchronous WebGL setup behind A's frames for long enough to time out B's first steps.
async function launch(): Promise<Playwright.Browser> {
	const browser = await Playwright.chromium.launch({
		channel: "chromium",
		headless: true,
		env: chromiumEnvironment(),
		args: [
			"--use-fake-device-for-media-stream",
			"--use-fake-ui-for-media-stream",
			"--autoplay-policy=no-user-gesture-required",
			"--use-angle=swiftshader",
			"--enable-unsafe-swiftshader",
		],
	});
	browsers.push(browser);
	return browser;
}

declare global {
	interface Window {
		watchFrames: { audio: number; video: number; capture: number };
	}
}

// Count decoded output, so a catalog or a queued encoded chunk alone cannot pass the smoke.
function measureWatch() {
	const frames = { audio: 0, video: 0, capture: 0 };
	window.watchFrames = frames;
	window.VideoDecoder = class extends VideoDecoder {
		constructor(init: VideoDecoderInit) {
			super({
				...init,
				output(frame) {
					frames.video++;
					init.output(frame);
				},
			});
		}
	};
	window.AudioDecoder = class extends AudioDecoder {
		constructor(init: AudioDecoderInit) {
			super({
				...init,
				output(frame) {
					frames.audio++;
					init.output(frame);
				},
			});
		}
	};
	const capture = async () => {
		frames.capture++;
		throw new Error("Spectator attempted capture");
	};
	navigator.mediaDevices.getUserMedia = capture;
	navigator.mediaDevices.getDisplayMedia = capture;
}

async function watch(a: Playwright.Page, b: Playwright.Page) {
	await a.context().grantPermissions(["clipboard-read", "clipboard-write"]);
	// The live region must already be in the accessibility tree before its text changes.
	const notice = a.locator("nav").getByRole("status");
	assert.equal(await notice.count(), 1);
	await a.getByRole("button", { name: "Copy watch link" }).click();
	await notice.filter({ hasText: /Viewers won’t appear/ }).waitFor();
	assert.equal(await a.evaluate(() => navigator.clipboard.readText()), new URL("?watch", url).href);
	await a.getByRole("switch", { name: "Toggle microphone", exact: true }).click();
	await a.locator('[aria-label="Toggle microphone"][data-state="live"]').waitFor();
	const response = await fetch(new URL(`/room/${room}/watch`, origin), { method: "POST" });
	if (!response.ok) throw new Error(`/room/${room}/watch failed: ${response.status} ${await response.text()}`);
	const { relay, token } = parseWatch(await response.json());
	const observer = await Moq.Connection.connect({ url: new URL(relay), tokens: [token] });
	const listing = observer.announced();
	const paths = new Set<string>();
	let collectError: unknown;
	const collect = (async () => {
		for await (const event of listing) if (event.kind === "present") paths.add(event.prefix);
	})().catch((error) => {
		collectError = error;
	});
	let page: Playwright.Page | undefined;
	try {
		page = await open(await launch(), "Spectator", new URL("?watch", url));
		await page.getByText("Watching", { exact: true }).waitFor();
		await page.waitForFunction(() => window.watchFrames.video >= 5 && window.watchFrames.audio >= 5);
		assert.equal(await page.evaluate(() => window.watchFrames.capture), 0);
		assert.equal(await page.locator("#chat, moq-publish-support").count(), 0);
		await Promise.all([lists(a, "Smoke B"), lists(b, "Smoke A")]);
		const peers = page.getByRole("list", { name: "Others in this hang" }).getByRole("listitem");
		await peers.and(page.getByText("Smoke A", { exact: true })).waitFor();
		await peers.and(page.getByText("Smoke B", { exact: true })).waitFor();
		await page.getByRole("link", { name: "Join call" }).click();
		await page.waitForURL(url.href);
		await captureOff(page);
		await page.getByRole("button", { name: "Join muted", exact: true }).waitFor();
	} finally {
		listing.close();
		await collect;
		observer.abort();
	}
	if (collectError !== undefined) throw collectError;
	assert.equal(paths.size, 2, `expected only the two cameras, saw ${[...paths]}`);
	assert(page);
	await page.getByRole("button", { name: "Join muted", exact: true }).click();
	await page.getByRole("textbox", { name: "Chat message", exact: true }).waitFor();
	await captureOff(page);
	assert.equal(await page.evaluate(() => window.watchFrames.capture), 0);
	await a
		.getByRole("list", { name: "Others in this hang", exact: true })
		.getByRole("listitem")
		.and(a.getByText("Spectator", { exact: true }))
		.waitFor();
}

console.info(`smoke: ${url.href}`);
try {
	const chromiumA = await steps.step("launch A's Chromium", launch);
	const a = await steps.step("A opens the landing page", () => open(chromiumA, "Smoke A", new URL("/", origin)));
	await steps.step("A joins muted and enables its camera in the room", async () => {
		await a.getByRole("textbox", { name: "Room name", exact: true }).fill(room);
		await a.getByRole("button", { name: "Join", exact: true }).click();
		await a.waitForURL(url.href);
		await captureOff(a);
		await a.getByRole("button", { name: "Join muted", exact: true }).click();
		await a.getByRole("textbox", { name: "Chat message", exact: true }).waitFor();
		await captureOff(a);
		await enableCamera(a);
	});
	const chromiumB = await steps.step("launch B's Chromium", launch);
	const b = await steps.step("B opens the room's link", () => open(chromiumB, "Smoke B", url));
	await steps.step("B previews its camera and joins with only that device enabled", async () => {
		await captureOff(b);
		await enableCamera(b);
		await b.getByLabel("Camera preview").waitFor();
		await b.getByRole("button", { name: "Join room", exact: true }).click();
		await b.getByRole("textbox", { name: "Chat message", exact: true }).waitFor();
		await b.locator('[role="switch"][aria-label="Toggle camera"][data-state="live"]').waitFor();
		await b.locator('[role="switch"][aria-label="Toggle microphone"][aria-checked="false"]').waitFor();
	});
	await steps.step("A and B each list the other by name", async () => {
		await Promise.all([lists(a, "Smoke B"), lists(b, "Smoke A")]);
	});
	if (runWatch)
		await steps.step("a spectator decodes live audio and video without publishing, then joins muted", () =>
			watch(a, b),
		);
	console.info("smoke passed");
} catch (error) {
	console.error(`smoke failed at step "${steps.current}" on ${url.href}`);
	console.error(error);
	for (const { name, page, console: log } of opened) {
		console.error(`\n${name} console:\n${log.join("\n")}`);
		console.error(`\n${name} shows:\n${await page.locator("body").ariaSnapshot().catch(String)}`);
	}
	process.exitCode = 1;
} finally {
	await Promise.all(browsers.map((browser) => browser.close()));
}
