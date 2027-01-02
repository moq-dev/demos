/** Lay the fleet out in narrow columns and drive it with two fingers, in Chromium without a GPU host. */
import { strict as assert } from "node:assert";
import { mkdir } from "node:fs/promises";
import { resolve } from "node:path";
import { chromium, type Page } from "playwright";
import { createServer } from "vite";
import { chromiumOptions } from "../../shared/test/chromium.ts";
import type { AgentKind } from "./src/embed.ts";

const shots = process.env.FLEET_SHOTS;
const TOLERANCE = 1;

async function mount(page: Page, width: number, kind: AgentKind, compact: boolean): Promise<void> {
	await page.evaluate(
		async ([width, kind, compact]) => {
			const module = "/test/stage.ts";
			const { mount } = await import(/* @vite-ignore */ module);
			mount(width, kind, compact);
		},
		[width, kind, compact] as const,
	);
	await page.locator(".marker").nth(15).waitFor({ state: "attached" });
	await page.locator(".fleet-stage > canvas:first-child").click({ position: { x: width / 2, y: 60 } });
	await page.locator(`.fleet-touch[data-kind="${kind}"]`).waitFor({ state: "attached" });
}

/** Nothing leaves the element, and nothing covers a control. */
async function check(
	page: Page,
	what: string,
	touch: boolean,
	compact: boolean,
	watching = false,
	layers = false,
): Promise<number[][]> {
	const { host, video, boxes, font } = await page.evaluate((compact) => {
		const root = document.querySelector("moq-fleet")?.shadowRoot;
		const canvas = root?.querySelector(".fleet-stage > canvas:first-child");
		const hud = root?.querySelector(".fleet-hud");
		if (!root || !canvas || !hud) throw new Error("the fleet did not render");
		const rect = (element: Element) => {
			const { left, top, right, bottom } = element.getBoundingClientRect();
			return { left, top, right, bottom };
		};
		const boxes = [...root.querySelectorAll<HTMLElement>("button:not(.marker), .fleet-hud, .hints")]
			.filter((element) => element.getClientRects().length)
			.map((element) => {
				// Scrolling a compact stage would move what it clips.
				if (!compact) element.scrollIntoView({ block: "center" });
				const box = rect(element);
				if (element.scrollWidth > element.clientWidth + 1 || element.scrollHeight > element.clientHeight + 1)
					throw new Error(
						`clipped ${element.className} ${element.textContent} at ${box.right - box.left}×${box.bottom - box.top}`,
					);
				// Every corner, just inside, must reach the element rather than whatever covers it.
				const hit = [
					[box.left + 4, box.top + 4],
					[box.right - 4, box.top + 4],
					[box.left + 4, box.bottom - 4],
					[box.right - 4, box.bottom - 4],
				].every(([x, y]) => element.contains(root.elementFromPoint(x as number, y as number)));
				const group = element.matches(".fleet-hud,.hints")
					? "hud"
					: element.closest(".fleet-touch")
						? "pad"
						: element.closest(".roster")
							? "card"
							: "control";
				const name = `${element.className || group} ${element.textContent}`;
				return { name, group, hit, scroll: window.scrollY, ...box };
			});
		window.scrollTo(0, 0);
		const host = document.querySelector("moq-fleet") as Element;
		return { host: rect(host), video: rect(canvas), boxes, font: Number.parseFloat(getComputedStyle(hud).fontSize) };
	}, compact);
	assert(font >= 12, `${what}: the HUD is ${font}px`);
	for (const box of boxes) {
		const top = box.top + box.scroll;
		const bottom = box.bottom + box.scroll;
		if (box.group === "hud") {
			const over = boxes.find(
				(other) =>
					other !== box &&
					other.left < box.right &&
					other.right > box.left &&
					other.top + other.scroll < bottom &&
					other.bottom + other.scroll > top,
			);
			assert(!over, `${what}: "${over?.name}" overlaps the HUD`);
		} else assert(box.hit, `${what}: something covers "${box.name}"`);
		assert(
			box.left >= host.left - TOLERANCE && box.right <= host.right + TOLERANCE && bottom <= host.bottom + TOLERANCE,
			`${what}: "${box.name}" leaves the element`,
		);
		if (box.group === "card") continue;
		if (!compact && (touch || host.right - host.left <= 576))
			assert(top >= video.bottom - TOLERANCE, `${what}: "${box.name}" covers the video`);
		if (!touch || box.group === "hud") continue;
		const least = box.group === "pad" ? 48 : 44;
		assert(
			box.right - box.left >= least - TOLERANCE && bottom - top >= least - TOLERANCE,
			`${what}: "${box.name}" is too small to touch`,
		);
	}
	assert.equal(
		boxes.some((box) => box.group === "pad"),
		touch && !watching,
		`${what}: touch pads`,
	);
	const hints = !touch && !watching && (!compact || host.right - host.left > 650);
	assert.equal(await page.locator(".hints").isVisible(), hints, what);
	assert.equal(await page.locator(".yard").isVisible(), !compact, what);
	assert.equal(await page.locator(".map-toggle").isVisible(), compact && !layers, what);
	return boxes.filter((box) => box.group === "pad").map((box) => [box.left, box.top + box.scroll]);
}

/** Draw a real overlay group and check the warnings against the painted UI. */
async function radarVisible(page: Page, what: string, map = false) {
	await page.evaluate(async () => {
		const module = "/test/stage.ts";
		(await import(/* @vite-ignore */ module)).sendRadar();
	});
	const ring = page.locator(map ? ".marker .proximity" : ".fleet-stage .radar");
	await ring.waitFor();
	await ring.evaluate(
		(ring, { what, map }) => {
			const root = ring.getRootNode() as ShadowRoot;
			const box = ring.getBoundingClientRect();
			const parent = root.querySelector(map ? ".fleet-map" : ".fleet-stage")?.getBoundingClientRect();
			if (
				!parent ||
				box.left < parent.left ||
				box.right > parent.right ||
				box.top < parent.top ||
				box.bottom > parent.bottom
			)
				throw new Error(`${what}: cropped radar at ${JSON.stringify(box)} within ${JSON.stringify(parent)}`);
			const others = map
				? ".marker[aria-pressed=true] .badge"
				: ".fleet-tools, .hints, .spectating, .fleet-hud, .fleet-touch-pad";
			for (const other of root.querySelectorAll(others)) {
				const bounds = other.getBoundingClientRect();
				if (
					bounds.width &&
					bounds.height &&
					box.left < bounds.right &&
					box.right > bounds.left &&
					box.top < bounds.bottom &&
					box.bottom > bounds.top
				)
					throw new Error(
						`${what}: ${other.className} overlaps radar ${JSON.stringify(box)} with ${JSON.stringify(bounds)}`,
					);
			}
		},
		{ what, map },
	);
}

/** Hold two pads at once with real touches, lift one, then the other. */
async function drive(page: Page, what: string, names: [string, string]): Promise<void> {
	const pads = names.map((name) => page.locator(".fleet-touch button:visible").filter({ hasText: name }).first());
	const points = await Promise.all(
		pads.map(async (pad, id) => {
			await pad.scrollIntoViewIfNeeded();
			return { pad, id };
		}),
	);
	const at = await Promise.all(
		points.map(async ({ pad, id }) => {
			const box = await pad.boundingBox();
			assert(box, `${what}: missing pad`);
			return { id, x: box.x + box.width / 2, y: box.y + box.height / 2 };
		}),
	);
	const cdp = await page.context().newCDPSession(page);
	const pressed = () => page.locator('.fleet-touch [data-pressed="true"]').allTextContents();
	await cdp.send("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: at });
	assert.deepEqual((await pressed()).sort(), [...names].sort(), `${what}: two fingers`);
	// Claiming the agent enables Release and Respawn, which must fit too.
	const release = page.getByRole("button", { name: "Release", exact: true, includeHidden: true });
	await release.and(page.locator(":enabled")).waitFor();
	await check(page, `${what}, driving`, true, what.startsWith("compact"));
	await cdp.send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: at.slice(0, 1) });
	assert.deepEqual(await pressed(), names.slice(1), `${what}: one finger left`);
	await cdp.send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: at.slice(1) });
	assert.deepEqual(await pressed(), [], `${what}: no finger left`);

	// A second finger gets no click, yet must reach Release, which lets go of the pad.
	const box = await release.boundingBox();
	assert(box, `${what}: missing Release`);
	const [pad, tap] = [at[0], { id: 5, x: box.x + box.width / 2, y: box.y + box.height / 2 }];
	assert(pad);
	await cdp.send("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: [pad] });
	assert.deepEqual(await pressed(), names.slice(0, 1), `${what}: one finger down`);
	await cdp.send("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: [pad, tap] });
	await cdp.send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [tap] });
	assert.deepEqual(await pressed(), [], `${what}: Release under a held pad`);
	await cdp.send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [pad] });
	await release.and(page.locator(":disabled")).waitFor({ state: "attached" });
	await cdp.detach();
}

/** The canvas scrolls into view after a selection. A card moving under a
 * stationary mouse must not take the picture back from the clicked agent. */
async function scrollPreview(page: Page) {
	await mount(page, 1280, "car", false);
	// Its name starts with its kind and includes the state and altitude it shows.
	const drone = page
		.locator('[data-agent="drone-01"]')
		.and(page.getByRole("button", { name: /^drone drone-01 \S+ .*m/ }));
	const box = await drone.boundingBox();
	assert(box && box.y + box.height > 720, "drone card must start below the fold");
	await drone.scrollIntoViewIfNeeded();
	const before = await page.evaluate(() => scrollY);
	await drone.click();
	const selection = () =>
		page.locator("moq-fleet").evaluate(async (host) => {
			// Let Chromium deliver boundary events after scrolling and paint their effects.
			await new Promise<void>((resolve) => requestAnimationFrame(() => requestAnimationFrame(() => resolve())));
			const root = host.shadowRoot;
			return {
				stage: root?.querySelector(".identity")?.textContent,
				roster: root?.querySelector('.agent[aria-pressed="true"]')?.getAttribute("data-agent"),
				under: root?.querySelector(".agent:hover")?.getAttribute("data-agent"),
				y: scrollY,
			};
		});
	const clicked = await selection();
	assert(clicked.y < before, "selecting the drone must bring the camera back into view");
	assert(clicked.under && clicked.under !== "drone-01", "focus scroll must move another card under the mouse");
	assert.equal(clicked.stage, "drone-01", "focus scroll previewed another agent");
	assert.equal(clicked.roster, "drone-01");
	// A real move over the card now under the pointer must preview immediately.
	await page.locator(".agent:hover").hover({ position: { x: 20, y: 15 } });
	const preview = await selection();
	assert.equal(preview.stage, clicked.under);
	assert.equal(preview.roster, clicked.under);
	// Scroll exactly one row so a different card lands under that same point.
	const first = await page.locator(".agent").first().boundingBox();
	const hovered = await page.locator(".agent:hover").boundingBox();
	assert(first && hovered);
	await page.evaluate((delta) => window.scrollBy(0, delta), first.y - hovered.y);
	const scrolled = await selection();
	assert(scrolled.under && scrolled.under !== clicked.under, "manual scroll must move another card under the mouse");
	assert.equal(scrolled.stage, "drone-01", "manual scroll previewed another agent");
	assert.equal(scrolled.roster, "drone-01");
}

/** An idle stage draws nothing, a gamepad plays only the focused one, and a tap acts once. */
async function inputs(page: Page) {
	await page.evaluate(() => {
		const request = window.requestAnimationFrame;
		const pad = { connected: true, index: 0, mapping: "standard", axes: [0, 0, 0, 0], buttons: [] };
		const state = { frames: 0, pads: [] as object[], pad, respawns: 0 };
		Object.assign(window, { state });
		window.requestAnimationFrame = (callback) => {
			state.frames++;
			return request.call(window, callback);
		};
		Object.defineProperty(navigator, "getGamepads", { value: () => state.pads });
	});
	await mount(page, 1080, "car", false);
	await page.evaluate(async () => {
		const module = "/src/controls.ts";
		const { FleetControl } = await import(/* @vite-ignore */ module);
		const { respawn } = FleetControl.prototype;
		FleetControl.prototype.respawn = function () {
			window.state.respawns++;
			return respawn.call(this);
		};
	});
	const canvas = page.locator(".fleet-stage > canvas:first-child");
	await canvas.focus();
	const frames = async () => {
		// Let the last change paint.
		await page.waitForTimeout(200);
		return page.evaluate(async () => {
			const { frames } = window.state;
			await new Promise((resolve) => setTimeout(resolve, 300));
			return window.state.frames - frames;
		});
	};
	assert.equal(await frames(), 0, "an idle stage schedules frames");
	await page.evaluate(() => {
		window.state.pads = [window.state.pad];
		window.dispatchEvent(new Event("gamepadconnected"));
	});
	assert((await frames()) > 1, "a connected gamepad is not polled");
	await page.evaluate(() => {
		window.state.pad.axes[1] = -1;
	});
	await page.locator(".status").filter({ hasText: "Controlling" }).waitFor();
	await page.locator(".agent").first().focus();
	assert.equal(await frames(), 0, "a stage without focus still polls");
	await canvas.focus();
	assert((await frames()) > 1, "a refocused stage does not poll");
	await page.evaluate(() => {
		window.state.pad.connected = false;
		window.dispatchEvent(new Event("gamepaddisconnected"));
		window.state.pads = [];
	});
	assert.equal(await frames(), 0, "a disconnected gamepad is still polled");

	const respawn = page.getByRole("button", { name: "Respawn", exact: true });
	const respawns = () => page.evaluate(() => window.state.respawns);
	await respawn.tap();
	await page.waitForTimeout(400);
	assert.equal(await respawns(), 1, "a tap must respawn once");
	await respawn.press("Enter");
	assert.equal(await respawns(), 2, "a key press must still respawn after a tap");
}

/** 1 Hz layer meters stay idle inside a closed narrow popover, and wake for visible chips or an open HUD. */
async function meters(page: Page) {
	const send = () =>
		page.evaluate(async () => {
			const module = "/test/stage.ts";
			(await import(/* @vite-ignore */ module)).sendRadar();
		});
	const pulse = async () => {
		for (let i = 0; i < 4; i++) {
			await send();
			await page.waitForTimeout(350);
		}
	};
	const live = /[1-9]\d* kbps/;

	await mount(page, 390, "car", false);
	const toggle = page.locator(".layers-toggle");
	const rate = page.locator('[data-layer="overlay"] small');
	await toggle.click();
	await page.locator('[data-layer="overlay"]').click();
	await pulse();
	assert.equal(await rate.textContent(), "0 kbps", "closed narrow popover must not meter");

	await toggle.click();
	await pulse();
	assert.match((await rate.textContent()) ?? "", live, "open narrow popover must meter");
	await toggle.click();

	await page.locator(".network-pill").click();
	await pulse();
	await page
		.locator(".network-panel")
		.filter({ hasText: /Path\/Radar[1-9]\d* kbps/ })
		.waitFor();

	await mount(page, 1300, "car", false);
	await page.locator('[data-layer="overlay"]').click();
	await pulse();
	assert.match((await rate.textContent()) ?? "", live, "desktop chips >= 1250px must meter");
}

declare global {
	interface Window {
		state: { frames: number; pads: object[]; pad: { connected: boolean; axes: number[] }; respawns: number };
	}
}

const web = await createServer({
	root: import.meta.dir,
	server: { host: "127.0.0.1", port: 0, headers: { "Content-Security-Policy": "img-src 'none'" } },
	logLevel: "error",
});
await web.listen();
const site = web.resolvedUrls?.local[0];
assert(site, "Vite did not report a local URL");
const browser = await chromium.launch(chromiumOptions());
try {
	const short = await browser.newPage({ viewport: { width: 1280, height: 720 } });
	short.on("pageerror", (error) => {
		throw error;
	});
	await short.goto(new URL("test/blank.html", site).href);
	// Even with a rejected decode, all lanes, markers and selection must work.
	await short.evaluate(() => {
		window.createImageBitmap = async () => {
			throw new Error("WebP unavailable");
		};
	});
	await scrollPreview(short);
	assert.equal(await short.locator(".yard .aerial").count(), 0);
	assert.equal(await short.locator(".yard .road").count(), 2);
	assert.equal(await short.locator(".yard .aisle").count(), 5);
	assert.equal(await short.locator(".yard .marker").count(), 16);
	await short.close();
	const touched = await browser.newPage({ viewport: { width: 1100, height: 900 }, hasTouch: true });
	await touched.goto(new URL("test/blank.html", site).href);
	await inputs(touched);
	await touched.close();
	const wide = await browser.newPage({ viewport: { width: 1400, height: 900 } });
	wide.on("pageerror", (error) => {
		throw error;
	});
	await wide.goto(new URL("test/blank.html", site).href);
	await meters(wide);
	await wide.close();
	if (shots) await mkdir(shots, { recursive: true });
	for (const touch of [true, false]) {
		// The page stays wide, so only the element's own width can narrow the layout.
		const context = await browser.newContext({
			viewport: { width: 1100, height: 900 },
			hasTouch: touch,
			isMobile: touch,
		});
		const page = await context.newPage();
		page.setDefaultTimeout(15_000);
		page.on("pageerror", (error) => {
			throw error;
		});
		await page.goto(new URL("test/blank.html", site).href);
		for (const compact of [false, true])
			for (const width of touch ? [320, 390, 700] : [390, 700, 1080])
				for (const kind of ["car", "robot", "drone"] as const) {
					const what = `${compact ? "compact" : "full"} ${width}px ${kind}${touch ? "" : ", mouse"}`;
					await mount(page, width, kind, compact);
					if (compact) assert.equal(await page.locator(".yard .aerial").count(), 0);
					else await page.locator(".yard .aerial").waitFor();
					const pads = await check(page, what, touch, compact);
					const toggle = page.locator(".layers-toggle");
					if (compact || width <= 390) {
						const demand = () =>
							page.evaluate(async () => {
								const module = "/test/stage.ts";
								return (await import(/* @vite-ignore */ module)).sensorDemand();
							});
						const layer = async (name: string, lidar: boolean, radar: boolean) => {
							await toggle.click();
							if (name !== "rgb") await check(page, `${what} Layers`, touch, compact, false, true);
							await page.locator(`[data-layer="${name}"]`).click();
							assert.deepEqual(await demand(), [lidar, radar], `${what} after ${name}`);
						};
						await layer("overlay", false, true);
						if (kind !== "drone") {
							await layer("projection", true, true);
							await layer("overlay", true, false);
							await layer("projection", false, false);
							await layer("lidar", true, false);
							await page.locator(".cloud").waitFor();
							await layer("rgb", false, false);
							await page.locator(".cloud").waitFor({ state: "hidden" });
						} else await layer("overlay", false, false);
					}
					await page.locator(`.identity [data-icon="${kind}"] svg`).waitFor();
					if (!compact) {
						assert.equal(await page.locator(".agent .pill:visible").count(), 16);
						assert.equal(await page.locator(".agent--spectator .pill").textContent(), "Live pilot");
						assert.equal(await page.locator(".agent .availability:visible").count(), 4);
					}

					const capture = async (suffix: string) => {
						if (shots && kind === "drone")
							await page
								.locator("moq-fleet")
								.screenshot({ path: resolve(shots, `${what.replaceAll(/[ ,]+/g, "-")}-${suffix}.png`) });
					};
					await capture("auto");
					if (!compact && !touch) {
						for (const selector of [".marker.agent--spectator", ".agent.agent--spectator"]) {
							const target = page.locator(selector);
							await target.scrollIntoViewIfNeeded();
							const before = await target.boundingBox();
							await target.hover({ position: { x: 8, y: 4 } });
							await page.locator(".spectating").waitFor();
							assert.deepEqual(await target.boundingBox(), before, `${what}: preview moved ${selector}`);
							await page.mouse.move(0, 0);
							await page.locator(".spectating").waitFor({ state: "hidden" });
						}
					}
					if (touch) await drive(page, what, kind === "drone" ? ["Left", "Up"] : ["Left", "Forward"]);
					const canvas = page.locator(".fleet-stage > canvas:first-child");
					await canvas.focus();
					if (compact) {
						await toggle.click();
						await page.locator('[data-layer="overlay"]').click();
						await radarVisible(page, what);
					}
					await page.keyboard.down("KeyW");
					await page.locator(".status").filter({ hasText: "Controlling" }).waitFor();
					assert.deepEqual(await check(page, `${what} controlling`, touch, compact), pads, `${what}: pads moved`);
					assert.equal(await page.locator(".hints kbd.held").textContent(), "W");
					if (!compact) assert.equal(await page.locator(".agent--piloted .pill").textContent(), "You");
					if (compact) await radarVisible(page, `${what} controlling`);
					await capture("controlling");
					await page.keyboard.up("KeyW");
					await page.getByRole("button", { name: "Release", exact: true }).click();
					await page.locator(".status").filter({ hasText: "Ready to drive" }).waitFor();
					await page.evaluate(async () => {
						const module = "/test/stage.ts";
						(await import(/* @vite-ignore */ module)).spectate();
					});
					await page
						.locator(".spectating")
						.filter({ hasText: /Spectating live driver · Pilot #[0-9a-f]{4}/ })
						.waitFor();
					await check(page, `${what} spectating`, touch, compact, true);
					if (compact) await radarVisible(page, `${what} spectating`);
					await capture("spectating");
					if (compact) await page.locator(".map-toggle").click();
					await page.locator(".yard .aerial").waitFor();
					assert.equal(await page.locator(".marker:visible").count(), 16);
					assert.equal(await page.locator(".marker.agent--spectator").count(), 2);
					assert.equal(await page.locator(".count").textContent(), "2 live pilots");
					const yard = await page.locator(".yard").boundingBox();
					assert.deepEqual(await page.locator(".yard .aerial").boundingBox(), yard, `${what}: aerial misaligned`);
					assert(yard && Math.abs(yard.width / yard.height - 1.4) < 0.01, what);
					const cropped = await page.locator(".yard").evaluate((yard) => {
						const area = yard.closest(".fleet-map")?.getBoundingClientRect();
						if (!area) return true;
						return [...yard.querySelectorAll(".marker,.badge:not(:empty)")].some((marker) => {
							const box = marker.getBoundingClientRect();
							return box.left < area.left || box.right > area.right || box.top < area.top || box.bottom > area.bottom;
						});
					});
					assert(!cropped, `${what}: cropped markers`);
					if (compact) {
						await radarVisible(page, `${what} map`, true);
						await capture("map");
						await page.locator(".map-close").click();
					}
					await page.locator(".jump").click();
					await page.locator(".status").filter({ hasText: "Ready to drive" }).waitFor();
					const pill = page.locator(".network-pill").and(page.getByRole("button", { name: /^Network stats/ }));
					// Its name includes the readings wherever there is room to show them.
					if (await pill.locator("span + span").isVisible())
						await pill.and(page.getByRole("button", { name: /^Network stats \S/ })).waitFor();
					// The stage's own button reset must stay in a layer below the shared pill's styles.
					assert.equal(await pill.evaluate((element) => getComputedStyle(element).fontSize), "12px", what);
					await pill.click();
					const panel = page.locator(".network-panel");
					await panel.filter({ hasText: "HD encoders" }).waitFor();
					assert.equal(await panel.locator("canvas").count(), 3);
					const host = await page.locator("moq-fleet").boundingBox();
					const box = await panel.boundingBox();
					assert(host && box && box.x >= host.x && box.x + box.width <= host.x + host.width + TOLERANCE, what);
					if (compact) assert(box.y + box.height <= host.y + host.height + TOLERANCE, what);

					await pill.press("Escape");
					await panel.waitFor({ state: "detached" });
					if (touch) {
						if (compact) await page.locator(".map-toggle").click();
						else await page.locator(".yard").scrollIntoViewIfNeeded();
						const edge = page.locator(".marker").nth(3);
						const edgeId = await edge.getAttribute("data-marker");
						assert(edgeId);
						const box = await edge.boundingBox();
						assert(box);
						// A tap just outside the silhouette still selects the closest centre.
						if (compact) await page.touchscreen.tap(box.x + box.width / 2 + 17, box.y + box.height / 2);
						else await edge.tap();
						if (compact) await page.locator(".yard").waitFor({ state: "hidden" });
						assert.equal(await page.locator(".identity").textContent(), edgeId);

						// Safari/WebKit fires click as a plain MouseEvent without pointerType.
						await page.locator('.fleet-switcher button[aria-label="next agent"]').click();
						const otherId = await page.locator(".identity").textContent();
						assert.notEqual(otherId, edgeId);
						if (compact) await page.locator(".map-toggle").click();
						else await page.locator(".yard").scrollIntoViewIfNeeded();
						// Mouse clicks outside a marker must not trigger touch assist.
						await edge.evaluate((marker) => {
							const yard = marker.closest(".yard");
							if (!yard) throw new Error("missing yard");
							const rect = marker.getBoundingClientRect();
							const clientX = rect.left + rect.width / 2 + 17;
							const clientY = rect.top + rect.height / 2;
							yard.dispatchEvent(
								new PointerEvent("pointerdown", {
									bubbles: true,
									pointerId: 8,
									pointerType: "mouse",
									clientX,
									clientY,
								}),
							);
							yard.dispatchEvent(
								new MouseEvent("click", { bubbles: true, cancelable: true, detail: 1, clientX, clientY }),
							);
						});
						assert.equal(
							await page.locator(".identity").textContent(),
							otherId,
							`${what}: mouse triggered touch assist`,
						);
						await edge.evaluate((marker) => {
							const yard = marker.closest(".yard");
							if (!yard) throw new Error("missing yard");
							const rect = marker.getBoundingClientRect();
							const clientX = rect.left + rect.width / 2 + 17;
							const clientY = rect.top + rect.height / 2;
							yard.dispatchEvent(
								new PointerEvent("pointerdown", {
									bubbles: true,
									pointerId: 9,
									pointerType: "touch",
									clientX,
									clientY,
								}),
							);
							yard.dispatchEvent(
								new PointerEvent("pointerup", { bubbles: true, pointerId: 9, pointerType: "touch", clientX, clientY }),
							);
							yard.dispatchEvent(
								new MouseEvent("click", { bubbles: true, cancelable: true, detail: 1, clientX, clientY }),
							);
						});
						if (compact) await page.locator(".yard").waitFor({ state: "hidden" });
						assert.equal(
							await page.locator(".identity").textContent(),
							edgeId,
							`${what}: Safari MouseEvent touch assist`,
						);
					}
				}
		if (!touch) {
			await page.locator("moq-fleet").evaluate((element) => element.setAttribute("paused", ""));
			const play = page.locator(".embed__play");
			const colors = () =>
				play.evaluate((element) => {
					const { color, backgroundColor } = getComputedStyle(element);
					return { color, backgroundColor };
				});
			const { color } = await colors();
			await play.hover();
			assert.equal((await colors()).color, color, "hovering hides the play icon");
			await page.mouse.move(0, 0);
			await play.focus();
			assert.equal((await colors()).color, color, "focusing hides the play icon");
		}
		await context.close();
	}
	console.log("fleet layout passed");
} finally {
	await browser.close();
	await web.close();
}
