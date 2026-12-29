// Reports when a browser drew each picture, for `just fleet-acceptance` to match with its capture.
import { openMonitor, withBrowser } from "./test/browser.ts";

const seconds = Number(process.env.FLEET_SECONDS ?? 10);

await withBrowser(async (browser, site, relay) => {
	const page = await openMonitor(browser, site, relay);
	const agent = await page.evaluate(() => {
		const id = window.monitor.controller.status.peek()?.agents[0]?.id ?? "";
		window.monitor.watch(id);
		return id;
	});
	await page.waitForFunction(() => window.monitor.paints.length > 0);
	// The player settles its buffer first.
	await page.waitForTimeout(3000);
	const paints = await page.evaluate(async (seconds) => {
		window.monitor.paints.length = 0;
		await new Promise((resolve) => setTimeout(resolve, seconds * 1000));
		return window.monitor.paints;
	}, seconds);
	console.log(JSON.stringify({ agent, paints }));
});
