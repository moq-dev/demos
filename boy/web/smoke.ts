// Plays a real emulator from headless Chromium through a private relay. Run it with `just boy-smoke`.
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { chromium } from "playwright";
import { createServer } from "vite";
import { chromiumOptions } from "../../shared/test/chromium.ts";
import { smoke } from "../../shared/test/smoke.ts";

/**
 * A Game Boy Color ROM written for this test: white stripes scroll over red, or over blue while a
 * D-pad button is held. The header's logo area stays blank, since only the skipped boot ROM reads it.
 */
function testRom(): Uint8Array {
	const init = [
		[0xf3], // di
		[0xf0, 0x44, 0xfe, 0x90, 0x20, 0xfa], // wait for LY == 144, the only safe time to turn the LCD off
		[0xaf, 0xe0, 0x40, 0xe0, 0x4f], // LCDC = 0, VRAM bank 0
		[0x21, 0x00, 0x80], // hl = tile data
		[0x06, 0x10, 0x22, 0x05, 0x20, 0xfc], // tile 0: 16 zero bytes, color 0
		[0x06, 0x08, 0x3e, 0xff, 0x22, 0xaf, 0x22, 0x05, 0x20, 0xf8], // tile 1: 8 rows of color 1
		[0x21, 0x00, 0x98], // hl = tile map
		[0x7d, 0xe6, 0x01, 0x22, 0x7c, 0xfe, 0x9c, 0x20, 0xf7], // alternate the tiles until hl == 0x9c00
		[0x3e, 0x91, 0xe0, 0x40], // LCDC = on, with this tile data and background
	].flat();
	const frame = [
		[0xf0, 0x44, 0xfe, 0x90, 0x20, 0xfa], // wait for vblank
		[0xf0, 0x43, 0x3c, 0xe0, 0x43], // scroll right by one
		[0x3e, 0x20, 0xe0, 0x00, 0xf0, 0x00, 0xf0, 0x00], // read the D-pad, twice to let it settle
		[0x2f, 0xe6, 0x0f], // a = held buttons
		[0x11, 0x1f, 0x00, 0x28, 0x03, 0x11, 0x00, 0x7c], // de = held ? blue : red
		[0x3e, 0x80, 0xe0, 0x68], // from background palette 0, color 0
		[0x7b, 0xe0, 0x69, 0x7a, 0xe0, 0x69], // color 0 = de
		[0x3e, 0xff, 0xe0, 0x69, 0x3e, 0x7f, 0xe0, 0x69], // color 1 = white
		[0xf0, 0x44, 0xfe, 0x90, 0x28, 0xfa], // wait for this line to end, so each frame runs once
	].flat();
	const rom = new Uint8Array(32 * 1024);
	rom.set([0x00, 0xc3, 0x50, 0x01], 0x100); // nop; jp 0x150
	rom.set(new TextEncoder().encode("MOQSMOKE"), 0x134);
	rom[0x143] = 0x80; // supports Game Boy Color
	rom[0x14a] = 0x01; // not for Japan
	rom[0x14d] = rom.subarray(0x134, 0x14d).reduce((sum, byte) => (sum - byte - 1) & 0xff, 0);
	rom.set([...init, ...frame, 0x18, -(frame.length + 2) & 0xff], 0x150); // jr frame
	const checksum = rom.reduce((sum, byte) => (sum + byte) & 0xffff, 0);
	rom.set([checksum >> 8, checksum & 0xff], 0x14e);
	return rom;
}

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
	const page = await browser.newPage();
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
});
