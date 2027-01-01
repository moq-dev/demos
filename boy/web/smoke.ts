// Plays a real emulator from headless Chromium through a private relay. Run it with `just boy-smoke`.
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { chromium } from "playwright";
import { createServer } from "vite";
import { chromiumOptions } from "../../shared/test/chromium.ts";
import { testRom } from "../../shared/test/rom.ts";
import { smoke } from "../../shared/test/smoke.ts";

await smoke(async (t) => {
	const dir = mkdtempSync(join(tmpdir(), "boy-smoke-"));
	t.defer(() => rmSync(dir, { recursive: true, force: true }));
	const rom = join(dir, "smoke.gbc");
	writeFileSync(rom, testRom());

	const relay = await t.relay();
	t.producer("moq-boy", "--connect", relay, "--rom", rom);
	process.env.VITE_RELAY_URL = relay;
	const origin = await t.serve((server) =>
		createServer({
			configFile: join(import.meta.dir, "vite.config.ts"),
			root: join(import.meta.dir, "src"),
			server: { middlewareMode: true, open: false, ws: { server } },
		}),
	);
	const browser = await t.open(() => chromium.launch(chromiumOptions()));
	const page = await browser.newPage({ hasTouch: true });
	t.observe("viewer", page);

	/** Wait for several distinct pictures whose stripes are over this color. */
	const plays = (background: "red" | "blue") =>
		page.waitForFunction(
			(background) => {
				const canvas = document.querySelector("moq-boy")?.shadowRoot?.querySelector("canvas");
				if (!canvas?.width || !canvas.height) return false;
				const state = window as unknown as { smokeFrames?: Record<string, Set<string>> };
				const copy = new OffscreenCanvas(160, 144).getContext("2d");
				if (!copy) throw new Error("no 2D context");
				copy.drawImage(canvas, 0, 0, 160, 144);
				const { data } = copy.getImageData(0, 72, 160, 1);
				let white = 0;
				let colored = 0;
				for (let i = 0; i < data.length; i += 4) {
					const [red, green, blue] = data.subarray(i, i + 3);
					if (Math.min(red, green, blue) > 160) white++;
					else if ((background === "red" ? red - blue : blue - red) > 80) colored++;
				}
				if (white < 40 || colored < 40) return false;
				state.smokeFrames ??= {};
				state.smokeFrames[background] ??= new Set();
				state.smokeFrames[background].add(data.join());
				return state.smokeFrames[background].size >= 5;
			},
			background,
			{ polling: 50 },
		);
	/** Wait for the emulator to report exactly these buttons held by this viewer. */
	const holds = (...buttons: string[]) =>
		page.waitForFunction((buttons) => {
			const game = document.querySelector("moq-boy")?.games.peek().get("smoke");
			const viewer = game?.viewerId.peek();
			const held = viewer && game?.status.peek()?.slots?.["0"]?.[viewer];
			return held && held.join() === buttons.join();
		}, buttons);

	await t.step("the viewer discovers the game", async () => {
		await page.goto(origin);
		await page.locator("moq-boy .boy__name", { hasText: /^smoke$/ }).waitFor();
	});
	await t.step("live video decodes", () => plays("red"));
	await t.step("a held key reaches the game and its picture", async () => {
		await page.locator("moq-boy canvas").click();
		await page.locator("moq-boy .boy__card--expanded").waitFor();
		await page.keyboard.down("ArrowRight");
		await Promise.all([holds("right"), plays("blue")]);
	});
	await t.step("releasing it does too", async () => {
		await page.evaluate(() => {
			(window as unknown as { smokeFrames: object }).smokeFrames = {};
		});
		await page.keyboard.up("ArrowRight");
		await Promise.all([holds(), plays("red")]);
	});
	await t.step("network diagnostics receive the control echo and leave the game expanded", async () => {
		const pill = page.locator(".network-pill");
		await pill.filter({ hasText: /Control [0-9.]+ (ms|s)/ }).waitFor();
		await pill.press("Enter");
		await page.locator(".network-panel").filter({ hasText: "Control RTT" }).waitFor();
		await pill.press("Space");
		await page.locator(".network-panel").waitFor({ state: "detached" });
		await pill.press("Space");
		await page.locator(".network-panel").press("Escape");
		await page.locator(".network-panel").waitFor({ state: "detached" });
		await page.locator(".boy__card--expanded").waitFor();
	});
	const clear = async () => {
		const overlap = await page.locator(".network-pill").evaluate((pill) => {
			const rect = pill.getBoundingClientRect();
			const root = pill.getRootNode() as ShadowRoot;
			for (const other of root.querySelectorAll("button, .boy__video")) {
				if (other === pill || !other.getClientRects().length) continue;
				const box = other.getBoundingClientRect();
				if (box.left < rect.right && box.right > rect.left && box.top < rect.bottom && box.bottom > rect.top)
					return other.className;
			}
		});
		if (overlap) throw new Error(`diagnostics cover ${overlap}`);
	};
	await t.step("a phone fits the screen between or above two thumbs", async () => {
		const box = async (selector: string) => {
			const rect = await page.locator(`moq-boy ${selector}`).boundingBox();
			if (!rect) throw new Error(`${selector} is not shown`);
			return { ...rect, right: rect.x + rect.width, bottom: rect.y + rect.height };
		};
		for (const [width, height] of [
			[320, 568],
			[375, 667],
			[667, 375],
		]) {
			await page.setViewportSize({ width, height });
			// The page's own header may scroll away, but the game must then fit.
			await page.locator("moq-boy").evaluate((boy) => boy.scrollIntoView());
			const [screen, dpad, ab] = [await box("canvas"), await box(".boy__dpad"), await box(".boy__ab-buttons")];
			await clear();
			const start = await box('[data-button="start"]');
			const placed =
				width < height
					? screen.bottom <= dpad.y && dpad.right <= ab.x && ab.y < dpad.bottom && dpad.y < ab.bottom
					: dpad.right <= screen.x && screen.right <= ab.x;
			const fits = screen.y >= -1 && Math.max(screen.bottom, dpad.bottom, ab.bottom, start.bottom) <= height;
			if (!placed || !fits || screen.width < width * 0.4 || start.height < 44) {
				throw new Error(`${width}x${height}: ${JSON.stringify({ screen, dpad, ab, start })}`);
			}
		}
	});
	await t.step("compact diagnostics clear the picture, Next game and two-thumb controls", async () => {
		await page.setViewportSize({ width: 400, height: 640 });
		await page.locator("moq-boy").evaluate((el) => {
			el.style.cssText = "flex:none;display:block;width:100%;aspect-ratio:16/9";
			el.setAttribute("compact", "");
		});
		await plays("red");
		for (const width of [400, 390, 320]) {
			await page.setViewportSize({ width, height: 640 });
			for (const hidden of [true, false]) {
				// Simulate the extra switcher when a second game is announced.
				await page.locator(".boy__next").evaluate((el, hidden) => {
					el.toggleAttribute("hidden", hidden);
				}, hidden);
				await clear();
			}
		}
	});
});
