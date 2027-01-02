// Publishes a fake camera from a deployed moq.pub in headless Chromium and plays it back on a deployed moq.watch,
// checking that both pages stay free of errors and load their worklets from `/assets/`.
import { parseArgs } from "node:util";
import * as Playwright from "playwright";
import { chromiumEnvironment } from "../shared/test/chromium.ts";
import { awaitPropagation, retryPropagation } from "../shared/test/propagation.ts";
import { Steps } from "../shared/test/smoke.ts";
import * as Broadcast from "./lib/broadcast.ts";

const usage = `usage: bun smoke.ts <pub-origin> <watch-origin> [options], such as https://new.moq.pub https://new.moq.watch
  --noindex      require X-Robots-Tag: noindex on every response, as staging serves
  --relay <url>  publish to /anon on this relay instead of minting a private broadcast from the try API
  --read-only    publish nothing: load moq.pub and play /demo/bbb.hang, for when the try API is out of reach`;

const { values: options, positionals } = parseArgs({
	allowPositionals: true,
	options: {
		noindex: { type: "boolean", default: false },
		relay: { type: "string" },
		"read-only": { type: "boolean", default: false },
	},
});
if (positionals.length !== 2 || positionals.some((origin) => !URL.canParse(origin))) throw new Error(usage);
const [pubOrigin, watchOrigin] = positionals.map((origin) => new URL(origin));

const TIMEOUT = 30_000;
// The files `assets("/assets/")` points each player at, by their fixed names.
const CAPTURE = "/assets/capture-worklet.js";
const RENDER = "/assets/render-worklet.js";

// @moq/net 0.22.3 registers a listener this Chromium forbids. Delete once a release has moq-dev/moq#14737.
const UNLOAD = "Permissions policy violation: unload is not allowed in this document.";

const steps = new Steps();
const { errors } = steps;
// Each page's recent console output, printed with what it shows when a step fails.
const opened: { name: string; page: Playwright.Page; console: string[] }[] = [];

// CI logs are public, and moq.pub keeps its publish token in the address bar and relay URL.
const redact = (text: string) => text.replace(/jwt=[^&\s"')]+/g, "jwt=[redacted]");

// Fetches `path` until the origin serves it, then checks what every response must have.
async function served(origin: URL, path: string, type: RegExp): Promise<void> {
	const url = new URL(path, origin);
	// A missing file falls back to the page, so check the type as well as the status.
	const ready = (response: Response | Error) =>
		response instanceof Response && response.ok && type.test(response.headers.get("content-type") ?? "");
	const response = await retryPropagation(
		() => fetch(url, { signal: AbortSignal.timeout(TIMEOUT) }).catch((error: Error) => error),
		ready,
	);
	if (response instanceof Error || !ready(response)) {
		const got =
			response instanceof Error ? response.message : `${response.status} ${response.headers.get("content-type")}`;
		throw new Error(`${url.href} answered ${got}, expected ${type}`);
	}
	if (options.noindex && response.headers.get("x-robots-tag") !== "noindex")
		throw new Error(`${url.href} is missing X-Robots-Tag: noindex`);
}

async function open(browser: Playwright.Browser, name: string, url: URL): Promise<Playwright.Page> {
	const page = await browser.newPage({ viewport: { width: 640, height: 480 } });
	page.setDefaultTimeout(TIMEOUT);
	const log: string[] = [];
	opened.push({ name, page, console: log });
	page.on("pageerror", (error) => {
		errors.push(`${name}: ${redact(error.message)}`);
	});
	page.on("console", (message) => {
		const text = redact(message.text());
		const source = message.location().url;
		// Chromium asks for this on a page that names no icon, and Vite has none to serve.
		const icon = URL.canParse(source) && new URL(source).pathname === "/favicon.ico";
		if (message.type() === "error" && text !== UNLOAD && !icon) errors.push(`${name}: ${text} (${redact(source)})`);
		log.push(`${message.type()}: ${text}`);
		if (log.length > 100) log.shift();
	});
	await page.addInitScript(() => {
		// Chromium reports ResizeObserver loops without an exception, so pageerror misses them.
		window.addEventListener("error", (event) => {
			if (event instanceof ErrorEvent && event.error == null) console.error(event.message);
		});

		// Playwright does not report worklet requests, so record what the page loads.
		const loaded: string[] = [];
		Object.assign(window, { smokeWorklets: loaded });
		const addModule = AudioWorklet.prototype.addModule;
		AudioWorklet.prototype.addModule = async function (url, options) {
			await addModule.call(this, url, options);
			loaded.push(new URL(url, location.href).href);
		};
	});
	await awaitPropagation(page, url.origin);
	await page.goto(url.href);
	return page;
}

async function checkPublisher(page: Playwright.Page): Promise<void> {
	const ui = page.locator("moq-publish-ui");
	await ui.hover();
	await ui.getByRole("button", { name: "Settings", exact: true }).click({ trial: true });
	await ui.evaluate((element) => {
		const { x, y, width, height, right, bottom } = element.getBoundingClientRect();
		if (!width || !height || x < 0 || y < 0 || right > innerWidth || bottom > innerHeight) {
			throw new Error(`publisher outside viewport: ${width}×${height} at (${x}, ${y})`);
		}
	});
}

// Waits until the page has loaded its audio worklet from its own origin, not the blob: URL a player falls back to.
async function loads(page: Playwright.Page, worklet: string): Promise<void> {
	await page.waitForFunction(() => (window as unknown as { smokeWorklets: string[] }).smokeWorklets.length > 0);
	const loaded = await page.evaluate(() => (window as unknown as { smokeWorklets: string[] }).smokeWorklets);
	const expected = new URL(worklet, page.url()).href;
	if (loaded.some((url) => url !== expected)) throw new Error(`loaded ${loaded.join(", ")}, expected ${expected}`);
}

// Waits until the page's canvas shows a picture that changes, so a frozen or blank player fails.
async function plays(page: Playwright.Page): Promise<void> {
	await page.locator("canvas").first().waitFor();
	await page.waitForFunction(
		() => {
			const state = window as unknown as {
				smokeProbe?: {
					ctx: OffscreenCanvasRenderingContext2D;
					frames: Uint8ClampedArray[];
				};
			};
			const canvas = document.querySelector("canvas");
			if (!canvas?.width || !canvas.height) return false;
			if (!state.smokeProbe) {
				const ctx = new OffscreenCanvas(32, 18).getContext("2d", { willReadFrequently: true });
				if (!ctx) throw new Error("no 2D context");
				state.smokeProbe = { ctx, frames: [] };
			}
			const { ctx, frames } = state.smokeProbe;
			ctx.drawImage(canvas, 0, 0, 32, 18);
			const { data } = ctx.getImageData(0, 0, 32, 18);
			// A blank canvas is one color.
			let uniform = true;
			for (let i = 4; i < data.length; i += 4) {
				if (data[i] !== data[0] || data[i + 1] !== data[1] || data[i + 2] !== data[2] || data[i + 3] !== data[3]) {
					uniform = false;
					break;
				}
			}
			if (uniform) return false;
			let seen = false;
			for (const prev of frames) {
				let same = true;
				for (let i = 0; i < data.length; i++) {
					if (data[i] !== prev[i]) {
						same = false;
						break;
					}
				}
				if (same) {
					seen = true;
					break;
				}
			}
			if (!seen) frames.push(new Uint8ClampedArray(data));
			return frames.length >= 5;
		},
		undefined,
		{ polling: 100 },
	);
}

console.info(`smoke: ${pubOrigin.href} ${watchOrigin.href}`);
let browser: Playwright.Browser | undefined;
try {
	await steps.step("both origins serve their pages and worklets", async () => {
		const page = /^text\/html/;
		const script = /^(text|application)\/javascript/;
		await Promise.all([
			served(pubOrigin, "/", page),
			served(pubOrigin, "/anon/smoke.hang", page),
			served(pubOrigin, CAPTURE, script),
			served(watchOrigin, "/", page),
			served(watchOrigin, "/anon/smoke.hang", page),
			served(watchOrigin, RENDER, script),
		]);
	});
	await steps.step("OBS pages and canonical redirects suppress referrers", async () => {
		await Promise.all(
			["/obs", "/obs.html", "/index.html", "/anon/smoke.hang"].map(async (path) => {
				const response = await fetch(new URL(`${path}?obs=1`, watchOrigin), {
					method: "HEAD",
					redirect: "manual",
					headers: { Accept: "text/html" },
					signal: AbortSignal.timeout(TIMEOUT),
				});
				if (response.status >= 400 || response.headers.get("referrer-policy") !== "no-referrer")
					throw new Error(
						`${path} answered ${response.status} with Referrer-Policy ${response.headers.get("referrer-policy")}`,
					);
			}),
		);
	});
	const chromium = await steps.step("launch Chromium", () =>
		Playwright.chromium.launch({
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
		}),
	);
	browser = chromium;

	await steps.step("moq.watch explains its URLs on the landing page", async () => {
		const page = await open(chromium, "landing", watchOrigin);
		await page.getByText("Put the project and broadcast in the path").waitFor();
		await page.close();
		opened.pop();
	});

	const url = (origin: URL, path: string, params: Record<string, string> = {}) => {
		const result = new URL(path, origin);
		for (const [key, value] of Object.entries(params)) result.searchParams.set(key, value);
		if (options.relay) result.searchParams.set("relay", options.relay);
		return result;
	};

	await steps.step("moq.pub offers its sources", async () => {
		// Without a source nothing is captured or announced. Wait for a stable, clickable picker.
		const pub = await open(chromium, "idle", url(pubOrigin, `/anon/smoke-${crypto.randomUUID()}.hang`));
		await pub.getByRole("button", { name: "Camera", exact: true }).click({ trial: true });
		await checkPublisher(pub);
	});

	let path = "/demo/bbb.hang";
	if (!options["read-only"]) {
		path = await steps.step("moq.pub publishes a fake camera", async () => {
			// A bare link mints a private broadcast that expires on its own. A relay of our own needs a name.
			const start = options.relay ? `/anon/smoke-${crypto.randomUUID()}.hang` : "/";
			const pub = await open(chromium, "pub", url(pubOrigin, start, { source: "camera" }));
			await pub.locator("moq-publish-ui").waitFor();
			await pub.waitForFunction(
				() => (document.querySelector("moq-publish video") as HTMLVideoElement)?.videoWidth > 0,
			);
			await loads(pub, CAPTURE);
			await checkPublisher(pub);
			if (!options.relay) {
				// Only a private try broadcast has a share link. The QR starts closed at this viewport.
				await pub.getByRole("button", { name: "QR code" }).click();
				await pub.locator("#share-qr").waitFor();
				await checkPublisher(pub);
			}
			const { pathname } = new URL(pub.url());
			if (!Broadcast.parse(pathname)) throw new Error(`moq.pub stayed at ${pathname}`);
			return pathname;
		});
	}
	await steps.step("moq.watch plays it", async () => {
		const watch = await open(chromium, "watch", url(watchOrigin, path));
		await Promise.all([plays(watch), loads(watch, RENDER)]);
	});

	await steps.step("moq.watch plays it on the transparent ?obs=1 page", async () => {
		const obs = await open(chromium, "obs", url(watchOrigin, path, { obs: "1" }));
		await Promise.all([plays(obs), loads(obs, RENDER)]);
		const backgrounds = await obs.evaluate(() =>
			[document.documentElement, document.body].map((element) => getComputedStyle(element).backgroundColor),
		);
		if (backgrounds.some((color) => color !== "rgba(0, 0, 0, 0)")) {
			throw new Error(`the OBS page is not transparent: ${backgrounds.join(", ")}`);
		}
		if (await obs.locator("moq-watch-ui").count()) throw new Error("the OBS page shows player controls");
	});
	console.info("smoke passed");
} catch (error) {
	console.error(`smoke failed at step "${steps.current}"`);
	console.error(redact(error instanceof Error ? (error.stack ?? error.message) : String(error)));
	for (const { name, page, console: log } of opened) {
		console.error(`\n${name} console:\n${log.join("\n")}`);
		console.error(`\n${name} shows:\n${redact(await page.locator("body").ariaSnapshot().catch(String))}`);
	}
	process.exitCode = 1;
} finally {
	await browser?.close();
}
