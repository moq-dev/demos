// Explores a real point cloud from headless Chromium through a private relay. Run it with `just pointcloud-smoke`.
import { strict as assert } from "node:assert";
import { chromium } from "playwright";
import { createServer } from "vite";
import { chromiumOptions } from "../../shared/test/chromium.ts";
import { smoke } from "../../shared/test/smoke.ts";

await smoke(async (t) => {
	const relay = await t.relay();
	t.producer("moq-pointcloud", "--connect", relay);
	const origin = await t.serve((server) =>
		createServer({ root: import.meta.dir, server: { middlewareMode: true, open: false, ws: { server } } }),
	);
	const browser = await t.open(() => chromium.launch(chromiumOptions("--enable-unsafe-swiftshader")));
	const page = await browser.newPage({ viewport: { width: 800, height: 480 } });
	t.observe("viewer", page);
	const viewer = page.locator("moq-pointcloud");
	const hud = async (selector: string, text: RegExp) => {
		const found = viewer.locator(selector, { hasText: text });
		await found.waitFor().catch(async (cause) => {
			const [actual, notice] = await Promise.all([
				viewer.locator(selector).textContent(),
				viewer.locator(".notice").textContent(),
			]);
			throw new Error(`${selector} shows "${actual}", not ${text}. Notice: ${notice?.trim()}`, { cause });
		});
	};

	await t.step("the manifest arrives", async () => {
		await page.goto(`${origin}/?url=${encodeURIComponent(relay)}`);
		await hud("#count", /^\d+ \/ 16$/);
	});

	await t.step("coarse and fine tiles stream live", async () => {
		await hud("#fine", /^[1-9]\d* fine$/);
		await hud("#coarse", /^[1-9]\d* coarse$/);
		await hud("#points", /^[1-9]\d*k pts\/s$/);
		await hud("#rate", /[1-9]/);
		await hud(".live", /^Live$/);
	});

	await t.step("WebGL2 draws a moving scene", async () => {
		// Read right after the viewer draws, before the browser clears the buffer it presented.
		await viewer.locator("canvas").evaluate(async (canvas: HTMLCanvasElement) => {
			const copy = new OffscreenCanvas(160, 90).getContext("2d", { willReadFrequently: true });
			if (!copy) throw new Error("no 2D context");
			const frames = new Set<string>();
			let colors = 0;
			for (const deadline = performance.now() + 20_000; performance.now() < deadline; ) {
				await new Promise(requestAnimationFrame);
				copy.clearRect(0, 0, 160, 90);
				copy.drawImage(canvas, 0, 0, 160, 90);
				const pixels = new Uint32Array(copy.getImageData(0, 0, 160, 90).data.buffer);
				colors = Math.max(colors, new Set(pixels).size);
				// One color is a cleared canvas.
				if (new Set(pixels).size > 100) frames.add(pixels.join());
				if (frames.size >= 5) return;
			}
			throw new Error(`drew ${frames.size} distinct frames of at most ${colors} colors`);
		});
	});

	await t.step("pausing releases the scene", async () => {
		await viewer.evaluate((element) => element.setAttribute("paused", ""));
		assert.equal(await viewer.locator("canvas").count(), 0);
	});
});
