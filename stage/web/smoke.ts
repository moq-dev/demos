import { strict as assert } from "node:assert";
import { chromium } from "playwright";
import { createServer } from "vite";
import { chromiumEnvironment } from "../../shared/test/chromium.ts";

const server = await createServer({ root: import.meta.dir, server: { host: "127.0.0.1", port: 0 } });
await server.listen();
try {
	const browser = await chromium.launch({
		headless: true,
		env: chromiumEnvironment(),
		args: ["--enable-unsafe-swiftshader"],
		...(process.env.CHROME_PATH ? { executablePath: process.env.CHROME_PATH } : { channel: "chromium" }),
	});
	try {
		const page = await browser.newPage({ viewport: { width: 800, height: 480 } });
		const errors: string[] = [];
		page.on("pageerror", (error) => {
			errors.push(error.message);
			console.error(error);
		});
		page.on("console", (message) => {
			if (["warning", "error"].includes(message.type())) console.warn(message.text());
		});
		const address = server.httpServer?.address();
		assert(address && typeof address !== "string");
		await page.goto(`http://127.0.0.1:${address.port}/?fixture`);
		await page.waitForFunction(() => {
			const element = document.querySelector("moq-stage");
			const stage = element?.stage;
			const rate = element?.shadowRoot?.querySelector("#rate")?.textContent;
			return (
				stage?.ready &&
				stage.renderer?.levels.get("panel") === "fine" &&
				stage.renderer.levels.get("bay") === "fine" &&
				stage.renderer.frames > 1 &&
				stage.stats.stateKbps > 0 &&
				Number.parseFloat(rate ?? "") > 0
			);
		});
		// The wrist feed plays on both the monitor and the frustum billboard.
		await page.waitForFunction(() => {
			const stage = document.querySelector("moq-stage")?.stage;
			let surfaces = 0;
			stage?.renderer?.scene.traverse((object) => {
				if ("material" in object && (object.material as { map?: { isCanvasTexture?: boolean } }).map?.isCanvasTexture)
					surfaces++;
			});
			return surfaces === 2 && stage && stage.stats.mediaKbps > 0;
		});
		if (process.env.SMOKE_SCREENSHOT) await page.screenshot({ path: process.env.SMOKE_SCREENSHOT });
		const viewer = page.locator("moq-stage");
		assert.match(await viewer.locator(".hud").innerText(), /6000 kbps/);
		assert.equal(await viewer.locator('[role="status"]').textContent(), "");
		await viewer.locator("select").selectOption("arm/wrist");
		await page.waitForFunction(() => document.querySelector("moq-stage")?.stage?.camera?.activeCamera === "arm/wrist");
		await viewer.getByRole("button", { name: "Free cam" }).click();
		await page.keyboard.down("w");
		await page.waitForFunction(() => (document.querySelector("moq-stage")?.stage?.camera?.view.pos[2] ?? 0) < 0);
		await page.keyboard.up("w");
		await viewer.evaluate((el) => el.setAttribute("paused", ""));
		assert.equal(await viewer.locator("canvas").count(), 0);
		assert.deepEqual(errors, []);
		console.log(
			"Stage fixture rendered both fine assets, live video textures and HUD, wrist and free cameras, and paused.",
		);
	} finally {
		await browser.close();
	}
} finally {
	await server.close();
}
