import { strict as assert } from "node:assert";
import { readFileSync } from "node:fs";
import { now } from "@moq/clock";
import type { Browser } from "playwright";

declare global {
	interface Window {
		/** Animation frames that ran since the page loaded, whoever asked for them. */
		animationFrames: number;
		/** Callbacks that shared an animation frame with another one. */
		sharedFrames: number;
		fixture: { paint(): void; move(distance: number): void; revise(): void };
	}
}

/** Prove that a stage at rest draws nothing, and that each kind of change still reaches the screen. */
export async function checkRedraws(browser: Browser, address: string) {
	const page = await browser.newPage({ viewport: { width: 800, height: 480 } });
	page.setDefaultTimeout(10_000);
	const errors: string[] = [];
	page.on("pageerror", (error) => errors.push(error.stack || error.message));
	await page.addInitScript(() => {
		window.animationFrames = 0;
		window.sharedFrames = 0;
		let last = -1;
		const request = window.requestAnimationFrame.bind(window);
		window.requestAnimationFrame = (callback) =>
			request((time) => {
				window.animationFrames++;
				if (time === last) window.sharedFrames++;
				last = time;
				callback(time);
			});
	});
	// Its producer keeps sending keyframes and empty deltas, as real ones do while their robots rest.
	await page.goto(`${address}/?fixture=still`);
	await page.waitForFunction(
		() => {
			const stage = document.querySelector("moq-stage")?.stage;
			return (
				stage?.ready &&
				stage.renderer?.levels.get("panel") === "fine" &&
				stage.renderer.levels.get("bay") === "fine" &&
				stage.renderer.scene.children.some((object) => "activeSplats" in object && object.activeSplats === 2)
			);
		},
		undefined,
		// Playwright polls on animation frames by default, which would count as the page's own.
		{ polling: 50 },
	);

	/** Animation frames and draws within a period. */
	const count = async (ms: number) => {
		const total = () =>
			page.evaluate(() => [
				window.animationFrames,
				document.querySelector("moq-stage")?.stage?.renderer?.frames ?? Number.NaN,
			]);
		const before = await total();
		await page.waitForTimeout(ms);
		const after = await total();
		return { frames: after[0] - before[0], draws: after[1] - before[1] };
	};
	const settle = async (label: string) => {
		for (const started = now(); (await count(150)).frames; )
			assert(now().since(started).asMillis() < 5000, `${label} never came to rest`);
	};
	const rest = async (label: string, ms = 400) => {
		await settle(label);
		assert.deepEqual(await count(ms), { frames: 0, draws: 0 }, `${label} kept drawing`);
	};
	// Compare the composited canvas alone. Transparent controls still take clicks.
	await page.evaluate(() => {
		const style = document.createElement("style");
		style.textContent = ".toolbar, .hud, .teleop { opacity: 0 !important }";
		document.querySelector("moq-stage")?.shadowRoot?.append(style);
	});
	const picture = async () =>
		(await page.screenshot({ clip: { x: 0, y: 0, width: 800, height: 450 } })).toString("base64");
	/** The picture becomes, or stops being, a known one. */
	const shows = async (label: string, check: (picture: string) => boolean) => {
		for (const started = now(); !check(await picture()); await page.waitForTimeout(50))
			assert(now().since(started).asMillis() < 5000, `${label} never reached the screen`);
	};

	// Long enough for a keyframe, thirty deltas and every interface refresh.
	await rest("a loaded stage", 1200);
	const original = await picture();

	// Resizing clears the canvas, so an undrawn one is blank.
	await page.setViewportSize({ width: 700, height: 420 });
	await shows("a smaller canvas", (now) => now !== original);
	await page.setViewportSize({ width: 800, height: 480 });
	await shows("the original size", (now) => now === original);
	await rest("a resized stage");

	await page.evaluate(() => window.fixture.move(-2));
	await shows("a pose update", (now) => now !== original);
	await settle("a moved robot");
	const rover = () =>
		page.evaluate(() => document.querySelector("moq-stage")?.stage?.renderer?.entityObject(4)?.position.z);
	assert.equal(await rover(), -1, "interpolation stopped short of the latest pose");
	await page.evaluate(() => window.fixture.move(2));
	await shows("the original pose", (now) => now === original);
	await rest("a robot back in place");

	// Load splats long after everything else settled. Each needs a draw to sort and another to show the order.
	for (const [level, splats] of [
		["coarse", 1],
		["fine", 2],
	] as const) {
		const bytes = Array.from(readFileSync(new URL(`../fixtures/${level}.spz`, import.meta.url)));
		const before = await picture();
		await page.evaluate(
			async ({ level, bytes }) => {
				const renderer = document.querySelector("moq-stage")?.stage?.renderer;
				const ref = renderer?.controller.manifest.assets.bay.lods[level];
				if (!renderer || !ref) throw new Error("missing splats");
				await renderer.setAsset("bay", { level, ref, bytes: new Uint8Array(bytes) });
			},
			{ level, bytes },
		);
		await shows(`a late ${level} splat load`, (now) => (level === "fine" ? now === original : now !== before));
		const active = await page.evaluate(() => {
			const scene = document.querySelector("moq-stage")?.stage?.renderer?.scene;
			return scene?.children.flatMap((object) => ("activeSplats" in object ? [object.activeSplats] : []));
		});
		assert.deepEqual(active, [splats]);
		await rest(`a stage with ${level} splats`);
	}

	const extension = await page.evaluateHandle(() => {
		const canvas = document.querySelector("moq-stage")?.stage?.renderer?.canvas;
		const extension = canvas?.getContext("webgl2")?.getExtension("WEBGL_lose_context");
		if (!extension) throw new Error("WEBGL_lose_context unavailable");
		extension.loseContext();
		return extension;
	});
	await shows("a lost context", (now) => now !== original);
	await rest("a lost context");
	await page.evaluate((extension) => extension.restoreContext(), extension);
	await shows("a restored context", (now) => now === original);
	await rest("a restored context");

	await page.evaluate(() => window.fixture.revise());
	await page.waitForFunction(() => document.querySelector("moq-stage")?.stage?.manifest?.revision === 2, undefined, {
		polling: 50,
	});
	await shows("a new manifest", (now) => now === original);
	await rest("a new manifest");

	const viewer = page.locator("moq-stage");
	await viewer.getByLabel("Robot", { exact: true }).selectOption("arm");
	await shows("the arm's target", (now) => now !== original);
	await rest("an arm's target");
	await viewer.getByLabel("Robot", { exact: true }).selectOption("");
	await shows("a dropped target", (now) => now === original);

	await viewer.getByLabel("Camera", { exact: true }).selectOption("rover/front");
	await shows("another camera", (now) => now !== original);
	await viewer.getByLabel("Camera", { exact: true }).selectOption("");
	await shows("the director", (now) => now === original);

	await viewer.getByRole("button", { name: "Free cam" }).click();
	await page.mouse.move(400, 200);
	await page.mouse.down();
	await page.mouse.move(460, 200, { steps: 4 });
	await page.mouse.up();
	await shows("an orbit", (now) => now !== original);
	await rest("a free camera");
	const view = () =>
		page.evaluate(() => [...(document.querySelector("moq-stage")?.stage?.camera?.view.pos ?? [])] as number[]);
	const from = await view();
	await page.keyboard.down("w");
	await page.waitForTimeout(300);
	const flown = await count(300);
	assert(flown.draws > 3, "flight stopped while its key was held");
	await page.keyboard.up("w");
	assert.notDeepEqual(await view(), from);
	await rest("a landed camera");
	await viewer.getByRole("button", { name: "Free cam" }).click();
	await shows("the director after flight", (now) => now === original);
	await rest("the director after flight");

	// From here the encoder repeats its last picture a few times a second, and the stage draws each one.
	await page.evaluate(() => window.fixture.paint());
	await shows("the first video frame", (now) => now !== original);
	const first = await picture();
	await page.evaluate(() => {
		for (let i = 0; i < 10; i++) window.fixture.paint();
	});
	await shows("a later video frame", (now) => now !== first);
	const live = await count(1000);
	assert(live.frames < 20, `a quiet camera cost ${live.frames} animation frames a second`);

	assert.equal(await page.evaluate(() => window.sharedFrames), 0, "two loops drew at once");
	assert.deepEqual(errors, []);
	await page.close();
}
