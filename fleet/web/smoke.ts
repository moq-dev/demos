// Drives a real fleet from headless Chromium: the patched Godot, its GPU encoder, the worker and a
// relay. Run it with `just fleet-smoke`.
import { strict as assert } from "node:assert";
import { mkdir, readFile } from "node:fs/promises";
import { join } from "node:path";
import type { Browser, Page } from "playwright";
import yard from "../sim/yard_layout.json";
import type { FleetAgent } from "./src/schemas.ts";
import { now, openMonitor, openPage, until, withBrowser } from "./test/browser.ts";

type Pose = FleetAgent["pose"];

/** The keys that must move it in each direction. */
const AGENTS = [
	{ id: "car-01", left: ["KeyW", "KeyA"], climbs: false },
	{ id: "robot-01", left: ["KeyA"], climbs: false },
	{ id: "drone-01", left: ["KeyQ"], climbs: true },
] as const;

const distance = (a: Pose, b: Pose) => Math.hypot(a.x - b.x, a.y - b.y, a.z - b.z);
/** How far `to` is ahead of `from`, whose -Z axis points forward. */
const ahead = (from: Pose, to: Pose) => (from.x - to.x) * Math.sin(from.yaw) + (from.z - to.z) * Math.cos(from.yaw);
/** The signed turn, positive to the left. */
const turned = (from: Pose, to: Pose) => Math.atan2(Math.sin(to.yaw - from.yaw), Math.cos(to.yaw - from.yaw));

export const piloted = (agent: FleetAgent) => agent.lease.mode === "piloted";
export const autonomous = (agent: FleetAgent) => agent.lease.mode === "autonomous";
export const patrolling = (agent: FleetAgent) => agent.lease.mode === "autonomous" && agent.pose.speed > 0.5;

export async function openViewer(browser: Browser, site: string, relay: string): Promise<Page> {
	const page = await openPage(browser, site);
	await page.evaluate((relay) => {
		const element = document.querySelector("moq-fleet");
		element?.setAttribute("url", relay);
		element?.removeAttribute("compact");
	}, relay);
	return page;
}

export const hud = (page: Page) => page.locator(".fleet-hud");
export const button = (page: Page, name: string) => page.getByRole("button", { name, exact: true });

export async function select(page: Page, id: string, allowSd = false): Promise<void> {
	await page
		.locator("[data-agent]")
		// The state and speed the card shows follow its kind and ID.
		.and(page.getByRole("button", { name: new RegExp(`^${id.split("-")[0]} ${id} `) }))
		.click();
	await hud(page).locator(".identity").filter({ hasText: id }).waitFor();
	assert.deepEqual(await page.locator(".fleet-actions button").allTextContents(), ["Respawn", "Release"]);
	await hud(page)
		.locator(".rendition")
		.filter({ hasText: allowSd ? /^(HD|SD|LiDAR)$/ : /^(HD|LiDAR)$/ })
		.waitFor();
}

/** The canvas shows a lit scene, not a blank or stalled picture. */
export async function plays(page: Page): Promise<void> {
	await page.waitForFunction(() => {
		const canvas = document
			.querySelector("moq-fleet")
			?.shadowRoot?.querySelector<HTMLCanvasElement>(".fleet-stage > canvas:first-child");
		const pixels = canvas?.getContext("2d")?.getImageData(0, 0, canvas.width, canvas.height).data;
		if (!pixels) return false;
		const colors = new Set<number>();
		for (let i = 0; i < pixels.length; i += 4000)
			colors.add(((pixels[i] ?? 0) << 16) | ((pixels[i + 1] ?? 0) << 8) | (pixels[i + 2] ?? 0));
		const state = window as unknown as { last?: string };
		const last = state.last;
		state.last = [...colors].join();
		return colors.size > 20 && last !== undefined && last !== state.last;
	});
}

/**
 * Exercise exclusive layer demand, then take over without a video track.
 * On a `shared` relay other visitors can keep a sensor active, so only this viewer's displayed rate is checked.
 */
export async function sensors(
	page: Page,
	monitor: Page,
	{ shots, shared = false, overlay = true }: { shots?: string; shared?: boolean; overlay?: boolean } = {},
): Promise<void> {
	const width = page.viewportSize()?.width;
	const capture = async (name: string) => {
		if (!shots) return;
		await mkdir(shots, { recursive: true });
		await page.screenshot({ path: join(shots, `${name}-${width}.png`) });
	};
	const layers = page.locator(".layers-toggle");
	const expand = async () => {
		if (await layers.isVisible()) await layers.click();
	};
	const rgb = button(page, "RGB");
	const lidar = button(page, "LiDAR");
	const live = /[1-9]\d* kbps/;
	await select(page, "car-01", true);
	await plays(page);
	await expand();
	await rgb.filter({ hasText: live }).waitFor();
	assert.match(await lidar.innerText(), /0 kbps/);
	await capture("switcher");
	const projection = button(page, "LiDAR overlay");
	const radar = button(page, "Path/Radar");
	const idle = async (name: string) =>
		page
			.locator(`[data-layer="${name}"] small`)
			.filter({ hasText: /^0 kbps$/ })
			.waitFor({ state: "attached" });
	const painted = async (selector: string) => {
		await page
			.locator(selector === ".sweep" || selector === ".route" ? ".yard" : ".fleet-stage")
			.scrollIntoViewIfNeeded();
		await page.waitForFunction((selector) => {
			const canvas = document.querySelector("moq-fleet")?.shadowRoot?.querySelector<HTMLCanvasElement>(selector);
			if (!canvas || canvas.hidden) return false;
			const pixels = canvas.getContext("2d")?.getImageData(0, 0, canvas.width, canvas.height).data;
			return pixels?.some((byte, i) => i % 4 === 3 && byte > 0);
		}, selector);
	};
	await idle("projection");
	if (overlay) await idle("overlay");
	await projection.click();
	await until(monitor, "car-01", "projected LiDAR", (a) => a.sensors?.find((s) => s.id === "lidar")?.active === true);
	await painted(".projection");
	await painted(".sweep");
	await plays(page);
	await expand();
	await projection.filter({ hasText: live }).waitFor();
	await rgb.filter({ hasText: live }).waitFor();
	if (overlay) {
		await radar.click();
		await until(monitor, "car-01", "started radar", (a) => a.sensors?.find((s) => s.id === "overlay")?.active === true);
		await painted(".radar");
		await expand();
		await radar.filter({ hasText: live }).waitFor();
		await capture("projection");
	} else assert.equal(await radar.count(), 0);
	await projection.click();
	await idle("projection");
	await page.locator(".projection").waitFor({ state: "hidden" });
	if (!shared)
		await until(
			monitor,
			"car-01",
			"stopped projection",
			(a) => a.sensors?.find((s) => s.id === "lidar")?.active === false,
		);
	if (overlay) {
		await painted(".route");
		await expand();
		await radar.click();
		await idle("overlay");
		await page.locator(".radar").waitFor({ state: "hidden" });
		if (!shared)
			await until(
				monitor,
				"car-01",
				"stopped radar",
				(a) => a.sensors?.find((s) => s.id === "overlay")?.active === false,
			);
	}
	await expand();
	await lidar.click();
	await until(monitor, "car-01", "started LiDAR", (a) => a.sensors?.find((s) => s.id === "lidar")?.active === true);
	await page.locator(".cloud").waitFor();
	await expand();
	await lidar.filter({ hasText: live }).waitFor();
	assert.match(await rgb.innerText(), /0 kbps/);
	if (await layers.isVisible()) await layers.click();
	await capture("lidar");
	await expand();
	await rgb.click();
	await idle("lidar");
	if (!shared)
		await until(monitor, "car-01", "stopped LiDAR", (a) => a.sensors?.find((s) => s.id === "lidar")?.active === false);
	await plays(page);
	const cloud = page.locator(".cloud");
	const lose = () =>
		cloud.evaluateHandle(async (canvas) => {
			const gl = (canvas as HTMLCanvasElement).getContext("webgl2");
			if (!gl || gl.getError() !== gl.NO_ERROR) throw new Error("LiDAR WebGL failed");
			const ext = gl.getExtension("WEBGL_lose_context");
			if (!ext) throw new Error("WEBGL_lose_context unavailable");
			const lost = new Promise<Event>((resolve) =>
				canvas.addEventListener("webglcontextlost", resolve, { once: true }),
			);
			ext.loseContext();
			if (!(await lost).defaultPrevented) throw new Error("LiDAR context cannot recover");
			return ext;
		});
	// Lose the existing WebGL context while RGB is active, then switch back before restoration.
	const hidden = await lose();
	await select(page, "robot-04");
	await page.locator(".cloud-message").filter({ hasText: "Restoring" }).waitFor();
	await hidden.evaluate((ext) => ext.restoreContext());
	await hidden.dispose();
	await page.locator(".status").filter({ hasText: "Ready to drive" }).waitFor();
	await until(monitor, "robot-04", "started LiDAR", (a) => a.sensors?.find((s) => s.id === "lidar")?.active === true);
	await expand();
	await page.locator('[data-layer="lidar"]').filter({ hasText: live }).waitFor();
	if (await layers.isVisible()) await layers.click();
	assert.equal(await rgb.count(), 0);
	const ext = await lose();
	await page.locator(".cloud-message").filter({ hasText: "Restoring" }).waitFor();
	await ext.evaluate((ext) => ext.restoreContext());
	await ext.dispose();
	await page.locator(".cloud-message").filter({ hasText: "Restoring" }).waitFor({ state: "hidden" });
	await page.locator(".fleet-stage > canvas:first-child").focus();
	await page.keyboard.down("KeyW");
	await until(
		monitor,
		"robot-04",
		"drove without a camera",
		(a) => a.lease.mode === "piloted" && a.pose.speed > 0.5 && a.lease.cmd_seq !== null,
	);
	await page.locator(".status").filter({ hasText: "Controlling" }).waitFor();
	await capture("driving");
	await page.keyboard.up("KeyW");
	await button(page, "Release").click();
	await until(monitor, "robot-04", "released", autonomous);
	console.log(`Fleet sensors passed at ${width}px`);
}

/** Exercise the reversible control path used by the remote relay smoke. */
export async function takeoverAndRelease(page: Page, monitor: Page, id: string): Promise<void> {
	await page.keyboard.down("KeyW");
	await until(monitor, id, "was taken over", piloted);
	await page.keyboard.up("KeyW");
	await page
		.locator(".network-pill")
		.filter({ hasText: /Control \d+ ms/ })
		.waitFor();
	await button(page, "Release").click();
	await until(monitor, id, "returned to autonomy", autonomous);
}

async function hold(page: Page, keys: readonly string[], ms: number): Promise<void> {
	for (const key of keys) await page.keyboard.down(key);
	await page.waitForTimeout(ms);
	for (const key of keys) await page.keyboard.up(key);
}

/** Let go, then read where the agent came to rest. */
async function rest(monitor: Page, id: string): Promise<Pose> {
	return (await until(monitor, id, "came to rest", (agent) => agent.pose.speed < 0.01)).pose;
}

async function drive(browser: Browser, site: string, relay: string, monitor: Page, agent: (typeof AGENTS)[number]) {
	const { id } = agent;
	const pilot = await openViewer(browser, site, relay);
	await select(pilot, id);
	await plays(pilot);
	assert.equal((await now(monitor, id)).lease.mode, "autonomous", "watching must not take control");

	// Takeover, and commands with the signs of the wire contract.
	await pilot.keyboard.down("KeyW");
	const taken = await until(monitor, id, "was taken over", piloted);
	await pilot.keyboard.up("KeyW");
	let from = await rest(monitor, id);
	await hold(pilot, ["KeyW"], 850);
	let to = await rest(monitor, id);
	assert(ahead(from, to) > 0.75, `${id} went ${ahead(from, to)} m forward`);
	from = to;
	await hold(pilot, agent.left, 850);
	to = await rest(monitor, id);
	assert(turned(from, to) > 0.25, `${id} turned ${turned(from, to)} rad left`);
	if (agent.climbs) {
		from = to;
		await hold(pilot, ["ShiftLeft"], 700);
		to = await rest(monitor, id);
		assert(to.y - from.y > 0.75, `${id} climbed ${to.y - from.y} m`);
	}

	// The echo of a command reaches its sender as a round trip.
	const rtt = await pilot
		.locator(".network-pill")
		.filter({ hasText: /Control \d+ ms/ })
		.textContent();
	const echoed = await until(monitor, id, "echoed a command", (agent) => agent.lease.cmd_seq !== null);
	assert.equal(echoed.lease.driver_id, taken.lease.driver_id);

	// The lease is exclusive.
	const rival = await openViewer(browser, site, relay);
	await select(rival, id);
	await rival
		.locator(".spectating")
		.filter({ hasText: /Spectating live driver · Pilot #[a-f0-9]{4}/ })
		.waitFor();
	await hold(rival, ["KeyW"], 500);
	const contested = await now(monitor, id);
	assert.equal(contested.lease.driver_id, taken.lease.driver_id, `${id} was stolen`);
	assert(distance(contested.pose, to) < 0.05, `a spectator moved ${id}`);
	await rival.close();

	// Respawn keeps the pilot, and the agent waits at home for them.
	await button(pilot, "Respawn").click();
	await pilot.waitForTimeout(400);
	const home = await now(monitor, id);
	assert.equal(home.lease.driver_id, taken.lease.driver_id, `${id} lost its pilot on respawn`);
	const [x, , z] = yard.agents[id].home;
	// Only car-01 shares its lane. When a truck crosses home, the first clear
	// candidates are three metres either way along this straight.
	const offsets = id === "car-01" ? [0, -3, 3] : [0];
	assert(
		offsets.some((dx) => Math.hypot(home.pose.x - x - dx, home.pose.z - z) < 0.5),
		`${id} respawned at ${JSON.stringify(home.pose)}`,
	);

	await button(pilot, "Release").click();
	await until(monitor, id, "went back to its patrol", patrolling);

	// A pilot whose page hangs sends no heartbeats, though its session stays open.
	await pilot.locator(".fleet-stage > canvas:first-child").focus();
	await pilot.keyboard.down("KeyW");
	await until(monitor, id, "was taken over again", piloted);
	await pilot.waitForTimeout(300);
	const hung = performance.now();
	const hang = pilot.evaluate(() => {
		const end = performance.now() + 2500;
		while (performance.now() < end);
	});
	await until(monitor, id, "was handed back by the watchdog", autonomous, 2400);
	const watchdog = performance.now() - hung;
	assert(watchdog > 600 && watchdog < 1800, `the watchdog took ${watchdog} ms`);
	await hang;
	// Only the monitor saw the handback while the pilot was hung. Let the pilot
	// retire its old control track before asking it to claim the agent again.
	await button(pilot, "Release").and(pilot.locator(":disabled")).waitFor();

	// Leaving hands it back too.
	await pilot.keyboard.up("KeyW");
	await pilot.locator(".fleet-stage > canvas:first-child").focus();
	await pilot.keyboard.down("KeyW");
	await until(monitor, id, "was taken over a third time", piloted);
	await pilot.close();
	await until(monitor, id, "was handed back on disconnect", patrolling);
	const measured = rtt?.match(/Control (\d+ ms)/)?.[1];
	console.log(`${id}: takeover, steering, exclusivity, respawn, release, watchdog (${watchdog.toFixed(0)} ms)`);
	console.log(`${id}: and disconnect passed. Control RTT ${measured}`);
}

/** Kill the worker under a pilot holding the brake. The simulator must release the car itself. */
async function loseWorker(browser: Browser, site: string, relay: string, monitor: Page): Promise<void> {
	const runtime = process.env.FLEET_RUNTIME;
	assert(runtime, "FLEET_RUNTIME is missing");
	const worker = async () => Number(await readFile(join(runtime, "worker.pid"), "utf8"));
	const pilot = await openViewer(browser, site, relay);
	await select(pilot, "car-01");
	await pilot.keyboard.down("Space");
	await until(monitor, "car-01", "braked for its pilot", (a) => a.lease.mode === "piloted" && a.pose.speed === 0);
	const held = (await now(monitor, "car-01")).pose;
	const killed = await worker();
	// The page would claim the car again as soon as the next worker appears.
	const closed = pilot.close();
	process.kill(killed, "SIGKILL");
	await closed;
	await until(monitor, "car-01", "drove off after its worker died", patrolling, 15_000);
	assert.notEqual(await worker(), killed, "the worker was not restarted");
	const pose = (await now(monitor, "car-01")).pose;
	assert(distance(pose, held) < 30, "the simulator restarted too");
	console.log("A killed worker released its car, and the next one picked the fleet up.");
}

/** With no viewers the simulation stops, and the next viewer starts it again. */
async function park(browser: Browser, site: string, relay: string, monitor: Page): Promise<void> {
	const time = (page: Page) => page.evaluate(() => window.monitor.seen.at(-1)?.timestamp_us ?? 0);
	const before = await time(monitor);
	await monitor.close();
	await Bun.sleep(5000);
	const next = await openMonitor(browser, site, relay);
	const first = await next.evaluate(() => window.monitor.seen[0]);
	assert(first?.parked, "the last word of an unwatched fleet must say it is parked");
	const ran = (first.timestamp_us - before) / 1e6;
	assert(ran < 2, `the fleet ran for ${ran} s with nobody watching`);
	await next.waitForFunction((from) => {
		const status = window.monitor.controller.status.peek();
		return status && !status.parked && status.timestamp_us > from + 500_000;
	}, first.timestamp_us);
	await next.close();
	console.log(`An unwatched fleet parked after ${Math.max(ran, 0).toFixed(1)} s and woke for a viewer.`);
}

export async function runLocalSmoke(): Promise<void> {
	await withBrowser(async (browser, site, relay) => {
		const monitor = await openMonitor(browser, site, relay);
		const kinds = await monitor.evaluate(() => window.monitor.controller.status.peek()?.agents.map((a) => a.kind));
		assert.equal(kinds?.length, 16);
		// Different agents, so the pilots do not disturb each other.
		await Promise.all(AGENTS.map((agent) => drive(browser, site, relay, monitor, agent)));
		for (const width of [1280, 390]) {
			const context = await browser.newContext({
				viewport: { width, height: width === 390 ? 844 : 800 },
				hasTouch: width === 390,
				isMobile: width === 390,
			});
			try {
				const pilot = await context.newPage();
				pilot.setDefaultTimeout(15000);
				pilot.on("pageerror", (e) => console.error(e));
				await pilot.goto(`${site}?url=${encodeURIComponent(relay)}`);
				await sensors(pilot, monitor, { shots: process.env.FLEET_SHOTS });
			} finally {
				await context.close();
			}
		}
		await loseWorker(browser, site, relay, monitor);
		await park(browser, site, relay, monitor);
		console.log("Fleet smoke passed");
	});
}

if (import.meta.main) await runLocalSmoke();
