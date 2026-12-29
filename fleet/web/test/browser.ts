import { strict as assert } from "node:assert";
import { resolve } from "node:path";
import { type Browser, chromium, type Page } from "playwright";
import { createServer } from "vite";
import { chromiumEnvironment } from "../../../shared/test/chromium.ts";
import type { FleetAgent } from "../src/schemas.ts";

/** Serve the viewer and run `body` in Chromium. `just fleet-smoke` sets the environment. */
export async function withBrowser(body: (browser: Browser, site: string, relay: string) => Promise<void>) {
	const relay = process.env.FLEET_URL;
	assert(relay, "run this against a fleet: `just fleet-smoke`");
	const web = await createServer({
		root: resolve(import.meta.dir, ".."),
		server: { host: "127.0.0.1", port: 0 },
		logLevel: "error",
	});
	await web.listen();
	try {
		const site = web.resolvedUrls?.local[0];
		assert(site, "Vite did not report a local URL");
		const executablePath = process.env.CHROME_PATH;
		const browser = await chromium.launch({
			env: chromiumEnvironment(),
			...(executablePath ? { executablePath } : { channel: "chromium" }),
		});
		try {
			await body(browser, site, relay);
		} finally {
			await browser.close();
		}
	} finally {
		await web.close();
	}
}

export async function openPage(browser: Browser, url: string): Promise<Page> {
	const page = await browser.newPage({ viewport: { width: 1280, height: 720 } });
	page.setDefaultTimeout(15_000);
	page.on("pageerror", (error) => console.error(error));
	await page.goto(url);
	return page;
}

/** A page following `fleet/status` through the package's headless controller. */
export async function openMonitor(browser: Browser, site: string, relay: string): Promise<Page> {
	const page = await openPage(browser, new URL("test/blank.html", site).href);
	await page.evaluate(async (relay) => {
		const module = "/test/monitor.ts";
		const { Monitor } = await import(/* @vite-ignore */ module);
		window.monitor = new Monitor(relay);
	}, relay);
	await page.waitForFunction(() => window.monitor.seen.length > 0);
	return page;
}

/** The first snapshot of `id` from now on that satisfies `accept`, which runs in the page. */
export async function until(
	monitor: Page,
	id: string,
	what: string,
	accept: (agent: FleetAgent) => boolean,
	timeout = 8000,
): Promise<FleetAgent> {
	const handle = await monitor
		.waitForFunction(
			({ id, source }) => {
				// Playwright serializes arguments, so the predicate travels as source.
				const accept = new Function(`return (${source})`)() as (agent: FleetAgent) => boolean;
				const agent = window.monitor.controller.status.peek()?.agents.find((agent) => agent.id === id);
				return agent && accept(agent) ? agent : undefined;
			},
			{ id, source: accept.toString() },
			{ polling: 20, timeout },
		)
		.catch(async (cause) => {
			const last = await now(monitor, id).catch(() => undefined);
			throw new Error(`${id} never ${what}. Last seen: ${JSON.stringify(last)}`, { cause });
		});
	return (await handle.jsonValue()) as FleetAgent;
}

export async function now(monitor: Page, id: string): Promise<FleetAgent> {
	const agent = await monitor.evaluate(
		(id) => window.monitor.controller.status.peek()?.agents.find((agent) => agent.id === id),
		id,
	);
	assert(agent, `no ${id} in the fleet`);
	return agent;
}
