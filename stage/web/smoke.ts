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
		page.setDefaultTimeout(10_000);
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
		await viewer.getByLabel("Camera", { exact: true }).selectOption("arm/wrist");
		await page.waitForFunction(() => document.querySelector("moq-stage")?.stage?.camera?.activeCamera === "arm/wrist");
		await viewer.getByRole("button", { name: "Free cam" }).click();
		await page.keyboard.down("w");
		await page.waitForFunction(() => (document.querySelector("moq-stage")?.stage?.camera?.view.pos[2] ?? 0) < 0);
		await page.keyboard.up("w");
		await page.waitForFunction(() => document.querySelector("moq-stage")?.stage?.status);
		type Sent = { type: string; linear?: number; x?: number; y?: number };
		const sent = () => page.evaluate(() => (window as unknown as { fixtureCommands: Sent[] }).fixtureCommands);
		const until = async (label: string, check: (commands: Sent[]) => boolean) => {
			for (const deadline = Date.now() + 5000; ; await page.waitForTimeout(50)) {
				if (check(await sent())) return;
				assert(Date.now() < deadline, `timed out waiting for ${label}`);
			}
		};
		const lease = viewer.locator("#lease");
		const button = (name: string) => viewer.getByRole("button", { name, exact: true });
		const piloting = () => lease.filter({ hasText: "You are piloting" }).waitFor();

		await viewer.getByLabel("Robot", { exact: true }).selectOption("rover");
		await lease.filter({ hasText: "bob is piloting" }).waitFor();
		assert.equal(await button("Take control").isVisible(), false);

		// Drive with W while the free camera stays put, and mouse drag still orbits.
		await viewer.getByLabel("Robot", { exact: true }).selectOption("spare");
		await button("Take control").click();
		await piloting();
		const view = () => page.evaluate(() => [...(document.querySelector("moq-stage")?.stage?.camera?.view.pos ?? [])]);
		const before = await view();
		await page.keyboard.down("w");
		await until("forward drive", (all) => all.at(-1)?.linear === 1);
		assert.deepEqual(await view(), before);
		await page.keyboard.up("w");
		await until("neutral drive", (all) => all.at(-1)?.linear === 0);
		await page.mouse.move(300, 300);
		await page.mouse.down();
		await page.mouse.move(360, 300, { steps: 4 });
		await page.mouse.up();
		assert.notDeepEqual(await view(), before);
		assert.match((await viewer.locator("#rtt").textContent()) ?? "", /ms$/);
		await button("E-Stop").click();
		await viewer.locator("#alert").filter({ hasText: "E-stopped" }).waitFor();
		if (process.env.SCREENSHOTS) await page.screenshot({ path: `${process.env.SCREENSHOTS}/stage-drive.png` });
		await button("Resume").click();
		await until("reset", (all) => all.some(({ type }) => type === "reset_estop"));

		// Drag the arm's target from the fixed director view.
		await button("Free cam").click();
		await viewer.getByLabel("Camera", { exact: true }).selectOption("director");
		const project = (entity?: number) =>
			page.evaluate((id) => {
				const stage = document.querySelector("moq-stage")?.stage;
				const renderer = stage?.renderer;
				const pos = id === undefined ? stage?.teleop.target : stage?.camera?.worldTransform(id).pos;
				if (!pos || !renderer?.canvas) throw new Error("nothing to point at");
				const rect = renderer.canvas.getBoundingClientRect();
				const point = renderer.camera.position
					.clone()
					.set(...pos)
					.project(renderer.camera);
				return { x: rect.x + ((point.x + 1) / 2) * rect.width, y: rect.y + ((1 - point.y) / 2) * rect.height };
			}, entity);
		await viewer.getByLabel("Robot", { exact: true }).selectOption("arm");
		await page.waitForTimeout(200);
		const arm = await project();
		await page.mouse.move(arm.x, arm.y);
		await page.mouse.down();
		await page.mouse.move(arm.x - 30, arm.y - 40, { steps: 5 });
		await page.mouse.up();
		await piloting();
		const targets = (await sent()).filter(({ type }) => type === "ik_target");
		assert(new Set(targets.map(({ x, y }) => `${x},${y}`)).size > 1, "the gizmo sent no movement");
		if (process.env.SCREENSHOTS) await page.screenshot({ path: `${process.env.SCREENSHOTS}/stage-arm.png` });

		// Clicking another robot selects it and gives up the arm.
		const spare = await project(65537);
		await page.mouse.click(spare.x, spare.y - 5);
		await lease.filter({ hasText: "Free to pilot" }).waitFor();
		assert.equal(await viewer.getByLabel("Robot", { exact: true }).inputValue(), "spare");
		await button("Take control").click();
		await piloting();

		await viewer.evaluate((el) => el.setAttribute("paused", ""));
		const parked = (await sent()).length;
		await page.waitForTimeout(600);
		assert.equal((await sent()).length, parked, "heartbeats survived a pause");
		assert.equal(await viewer.locator("canvas").count(), 0);
		assert.deepEqual(errors, []);
		console.log(
			"Stage fixture rendered both fine assets, live video textures and HUD, wrist and free cameras, drove and stopped a robot, dragged an arm target, and paused.",
		);
	} finally {
		await browser.close();
	}
} finally {
	await server.close();
}
