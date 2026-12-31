// Drives a real fleet from headless Chromium: the patched Godot, its GPU encoder, the worker and a
// relay. Run it with `just fleet-smoke`.
import { strict as assert } from "node:assert";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import type { Browser, Page } from "playwright";
import type { FleetAgent } from "./src/schemas.ts";
import { now, openMonitor, openPage, until, withBrowser } from "./test/browser.ts";

type Pose = FleetAgent["pose"];

/** Where each kind respawns, and the keys that must move it in each direction. */
const AGENTS = [
	{ id: "car-01", home: [-34, -4], left: ["KeyW", "KeyA"], climbs: false },
	{ id: "robot-01", home: [-15, -18], left: ["KeyA"], climbs: false },
	{ id: "drone-01", home: [-24, -13], left: ["KeyQ"], climbs: true },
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
	await checkNarrowLayout(page);
	await page.evaluate((relay) => {
		const element = document.querySelector("moq-fleet");
		element?.setAttribute("url", relay);
		element?.removeAttribute("compact");
	}, relay);
	return page;
}

/** A 320px embed must stay within its host when the map and HUD are present. */
export async function checkNarrowLayout(page: Page): Promise<void> {
	await page.setViewportSize({ width: 320, height: 640 });
	await page.waitForFunction(() => document.querySelector("moq-fleet")?.shadowRoot?.querySelector(".board"));
	const layout = await page.evaluate(() => {
		const element = document.querySelector("moq-fleet");
		const board = element?.shadowRoot?.querySelector<HTMLElement>(".board");
		return { host: element?.getBoundingClientRect().width ?? 0, board: board?.scrollWidth ?? 0 };
	});
	assert(layout.host >= 300, `fleet host is only ${layout.host}px wide`);
	assert(layout.board <= layout.host + 1, `fleet overflows narrow embed by ${layout.board - layout.host}px`);
	await page.setViewportSize({ width: 1280, height: 720 });
}

export const hud = (page: Page) => page.locator(".fleet-hud");
export const button = (page: Page, name: string) => page.getByRole("button", { name, exact: true });

export async function select(page: Page, id: string, allowSd = false): Promise<void> {
	await page.getByRole("button", { name: new RegExp(` ${id}$`) }).click();
	await hud(page)
		.filter({ hasText: allowSd ? /· (HD|SD) ·/ : "· HD ·" })
		.waitFor();
}

/** The canvas shows a lit scene, not a blank or stalled picture. */
export async function plays(page: Page): Promise<void> {
	await page.waitForFunction(() => {
		const canvas = document.querySelector("moq-fleet")?.shadowRoot?.querySelector("canvas");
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

/** Exercise the reversible control path used by the remote relay smoke. */
export async function takeoverAndRelease(page: Page, monitor: Page, id: string): Promise<void> {
	await page.keyboard.down("KeyW");
	await until(monitor, id, "was taken over", piloted);
	await page.keyboard.up("KeyW");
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
	await hold(pilot, ["KeyW"], 700);
	let to = await rest(monitor, id);
	assert(ahead(from, to) > 0.5, `${id} went ${ahead(from, to)} m forward`);
	from = to;
	await hold(pilot, agent.left, 400);
	to = await rest(monitor, id);
	assert(turned(from, to) > 0.2, `${id} turned ${turned(from, to)} rad left`);
	if (agent.climbs) {
		from = to;
		await hold(pilot, ["ShiftLeft"], 400);
		to = await rest(monitor, id);
		assert(to.y - from.y > 0.5, `${id} climbed ${to.y - from.y} m`);
	}

	// The echo of a command reaches its sender as a round trip.
	const rtt = await hud(pilot)
		.filter({ hasText: /control RTT \d+ ms/ })
		.textContent();
	const echoed = await until(monitor, id, "echoed a command", (agent) => agent.lease.cmd_seq !== null);
	assert.equal(echoed.lease.driver_id, taken.lease.driver_id);

	// The lease is exclusive.
	const rival = await openViewer(browser, site, relay);
	await select(rival, id);
	await hud(rival).filter({ hasText: "spectator" }).waitFor();
	await hold(rival, ["KeyW"], 500);
	const contested = await now(monitor, id);
	assert.equal(contested.lease.driver_id, taken.lease.driver_id, `${id} was stolen`);
	assert(distance(contested.pose, to) < 0.05, `a spectator moved ${id}`);
	await rival.close();

	// Stop at speed, stay stopped with the key still down, then resume.
	await pilot.locator("canvas").focus();
	await pilot.keyboard.down("KeyW");
	await until(monitor, id, "sped up", (agent) => agent.pose.speed > 1);
	await button(pilot, "E-Stop").click();
	await until(monitor, id, "stopped", (agent) => agent.lease.estopped && agent.pose.speed === 0);
	const stopped = (await now(monitor, id)).pose;
	await pilot.waitForTimeout(400);
	assert(distance((await now(monitor, id)).pose, stopped) < 0.01, `${id} moved while stopped`);
	await button(pilot, "Resume").click();
	await until(monitor, id, "resumed", (agent) => !agent.lease.estopped && agent.lease.mode === "piloted");

	// Respawn keeps the pilot, and the agent waits at home for them.
	await pilot.keyboard.up("KeyW");
	await button(pilot, "Respawn").click();
	await pilot.waitForTimeout(400);
	const home = await now(monitor, id);
	assert.equal(home.lease.driver_id, taken.lease.driver_id, `${id} lost its pilot on respawn`);
	const [x, z] = agent.home;
	assert(Math.hypot(home.pose.x - x, home.pose.z - z) < 0.5, `${id} respawned at ${JSON.stringify(home.pose)}`);

	await button(pilot, "Release").click();
	await until(monitor, id, "went back to its patrol", patrolling);

	// A pilot whose page hangs sends no heartbeats, though its session stays open.
	await pilot.locator("canvas").focus();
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

	// Leaving hands it back too.
	await pilot.keyboard.up("KeyW");
	await pilot.locator("canvas").focus();
	await pilot.keyboard.down("KeyW");
	await until(monitor, id, "was taken over a third time", piloted);
	await pilot.close();
	await until(monitor, id, "was handed back on disconnect", patrolling);
	const measured = rtt?.match(/control RTT (\d+ ms)/)?.[1];
	console.log(`${id}: takeover, steering, exclusivity, estop, respawn, release, watchdog (${watchdog.toFixed(0)} ms)`);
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
		await loseWorker(browser, site, relay, monitor);
		await park(browser, site, relay, monitor);
		console.log("Fleet smoke passed");
	});
}

if (import.meta.main) await runLocalSmoke();
