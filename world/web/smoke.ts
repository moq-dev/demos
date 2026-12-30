// Steers a real world from headless Chromium through a private relay. Run it with `just world-smoke`.
import { strict as assert } from "node:assert";
import { type Browser, chromium, type Page } from "playwright";
import { createServer } from "vite";
import { chromiumOptions } from "../../shared/test/chromium.ts";
import { type Smoke, smoke } from "../../shared/test/smoke.ts";

/** Wait for an element in the viewer's shadow root, which locators see through. */
async function shows(page: Page, selector: string, text: RegExp): Promise<string> {
	const found = page.locator(selector, { hasText: text });
	await found.waitFor().catch(async (cause) => {
		const [actual, status] = await Promise.all([
			page.locator(selector).textContent(),
			page.locator("#status").textContent(),
		]);
		throw new Error(`${selector} shows "${actual}", not ${text}. Viewer status: ${status}`, { cause });
	});
	return (await found.textContent()) ?? "";
}

async function open(t: Smoke, browser: Browser, url: URL): Promise<Page> {
	const page = await browser.newPage();
	t.observe("viewer", page);
	await page.goto(url.href);
	await shows(page, "#status", /^Connected$/);
	return page;
}

/** The picture beneath the marker. */
function scene(page: Page): Promise<number[]> {
	return page.locator("#view").evaluate((canvas: HTMLCanvasElement) => {
		const context = canvas.getContext("2d");
		if (!context) throw new Error("Canvas 2D is unavailable");
		return Array.from(context.getImageData(0, 16, canvas.width, canvas.height - 16).data);
	});
}

/** Whether the scene visibly changed since `before`, beyond the noise of encoding it again. */
async function changed(page: Page, before: number[]): Promise<boolean> {
	const after = await scene(page);
	const different = after.filter((value, index) => Math.abs(value - before[index]) > 32).length;
	return different > after.length / 1000;
}

/** The sequence drawn into the picture, read by the viewer's own code. */
function marker(page: Page): Promise<number | undefined> {
	return page.locator("#view").evaluate(async (canvas: HTMLCanvasElement, module) => {
		const { readMarker, MARKER_WIDTH, MARKER_HEIGHT } = await import(module);
		return readMarker(canvas.getContext("2d")?.getImageData(0, 0, MARKER_WIDTH, MARKER_HEIGHT).data);
	}, "/src/marker.ts");
}

/** Wait for the viewer to measure the input it sent as `sequence`. */
function measured(page: Page, sequence: number): Promise<void> {
	return page.locator(`#latency[data-sequence="${sequence}"]`).waitFor();
}

/** Every stage has a value, and the residual accounts for the rest of the total. */
async function checkPanel(page: Page): Promise<void> {
	await shows(page, "#browser-rtt", /ms$/);
	await shows(page, "#producer-rtt", /ms$/);
	const values = await page.locator("main").evaluate((main) => {
		const outputs = Array.from(main.querySelectorAll("#latency, dd"));
		return outputs.map((output): [string, string] => [output.id, output.textContent ?? ""]);
	});
	for (const [id, value] of values) assert.match(value, /^-?\d+\.\d ms$/, id);
	const [total, ...stages] = values.map(([, value]) => Number.parseFloat(value));
	const sum = stages.reduce((sum, stage) => sum + stage, 0);
	assert(Math.abs(total - sum) <= 0.5, `the stages add up to ${sum} ms of ${total} ms`);
	console.log(values.map(([id, value]) => `${id}=${value}`).join(", "));
}

/** Press, turn, and drag, measuring each. The focus snapshot takes sequence 1. */
async function steer(page: Page, marked: boolean): Promise<void> {
	const info = await shows(page, "#video-info", /\d fps generated$/);
	assert.match(info, /^320 × 180 · 25 fps target · \d+\.\d fps generated$/);
	assert.equal(await marker(page), undefined, "no input is applied yet");

	const view = page.locator("#view");
	const initial = await scene(page);
	await view.focus();
	await page.keyboard.down("w");
	await measured(page, 2);
	await page.keyboard.up("w");
	assert.equal(await marker(page), marked ? 2 : undefined, "the marker holds the applied sequence");
	await checkPanel(page);
	assert(await changed(page, initial), "WASD must move the scene");

	const moved = await scene(page);
	await page.keyboard.down("ArrowRight");
	await measured(page, 4);
	await page.keyboard.up("ArrowRight");
	assert(await changed(page, moved), "the arrow keys must turn the camera");

	await view.hover({ position: { x: 70, y: 45 } });
	const turned = await scene(page);
	await page.mouse.down();
	const bounds = await view.boundingBox();
	assert(bounds);
	await page.mouse.move(bounds.x + 150, bounds.y + 60);
	await measured(page, 6);
	await page.mouse.up();
	assert(await changed(page, turned), "dragging must turn the camera");
	console.log(`WASD, arrow, and drag round trips passed. Latest: ${await page.locator("#latency").textContent()}`);
}

await smoke(async (t) => {
	const relay = await t.relay();
	const connect = ["--connect", relay];
	t.producer("moq-world", ...connect);
	// Its viewers publish beneath the first world's prefix, which must not steer it.
	const plain = ["--broadcast", "world/plain.hang", "--viewer-prefix", "viewer/world/plain", "--no-marker"];
	t.producer("moq-world", ...connect, ...plain);

	const origin = await t.serve((server) =>
		createServer({ root: import.meta.dir, server: { middlewareMode: true, open: false, ws: { server } } }),
	);
	const url = new URL(origin);
	url.searchParams.set("url", relay);
	const plainUrl = new URL(url);
	plainUrl.searchParams.set("broadcast", "world/plain.hang");
	plainUrl.searchParams.set("viewerPrefix", "viewer/world/plain");
	const browser = await t.open(() => chromium.launch(chromiumOptions()));

	const idle = await open(t, browser, url);
	await t.step("steer a world without a marker", async () => {
		const page = await open(t, browser, plainUrl);
		await steer(page, false);
		assert.equal(await marker(idle), undefined, "a nested world's viewer must not steer this one");
		await page.close();
	});
	await t.step("steer the marked world", async () => {
		await steer(idle, true);
		await idle.close();
	});
	await t.step("report unsupported video decoding", async () => {
		const unsupported = await browser.newPage();
		t.observe("unsupported viewer", unsupported);
		await unsupported.addInitScript(() => {
			VideoDecoder.isConfigSupported = async (config) => ({ supported: false, config });
		});
		await unsupported.goto(url.href);
		await shows(unsupported, "#status", /^no supported video renditions$/);
	});
});
