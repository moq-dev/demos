// Verify a live Fleet relay without touching its supervisor or stopping its yard.
// This checks only read and reversible control paths on the running service.
import { strict as assert } from "node:assert";
import { openViewer, plays, select, sensors, takeoverAndRelease } from "./smoke.ts";
import { now, openMonitor, withBrowser } from "./test/browser.ts";

await withBrowser(async (browser, site, relay) => {
	const monitor = await openMonitor(browser, site, relay);
	try {
		const status = await monitor.evaluate(() => window.monitor.controller.status.peek());
		assert(status, "fleet/status did not produce a snapshot");
		assert.equal(status.agents.length, 16, "live Fleet must publish all 16 agents");
		assert(
			status.agents.every((agent) => agent.id && agent.pose && agent.lease),
			"fleet/status is incomplete",
		);
		const candidate = status.agents.find(
			(agent) =>
				agent.lease.mode === "autonomous" && agent.cameras.some((camera) => camera.video_state !== "unavailable"),
		);
		assert(candidate, "live Fleet has no autonomous agent with an available camera");
		const id = candidate.id;

		const pilot = await openViewer(browser, site, relay);
		try {
			await select(pilot, id, true);
			await plays(pilot);
			assert.equal(await pilot.locator("[data-marker]").count(), status.agents.length);
			await pilot
				.locator(".latency")
				.filter({ hasText: /video latency \d+ ms/ })
				.waitFor();
			await pilot
				.locator(".network-pill")
				.filter({ hasText: /QUIC|QMux/ })
				.waitFor();
			assert.equal((await now(monitor, id)).lease.mode, "autonomous");

			await takeoverAndRelease(pilot, monitor, id);
			const sensorsOffered = status.agents.find((a) => a.id === "car-01")?.sensors;
			if (sensorsOffered?.some((s) => s.id === "lidar")) {
				for (const name of ["car-01", "robot-04"]) assert.equal((await now(monitor, name)).lease.mode, "autonomous");
				await sensors(pilot, monitor, { shared: true, overlay: sensorsOffered.some((s) => s.id === "overlay") });
			} else assert.equal(await pilot.locator(".fleet-layers:visible").count(), 0);
		} finally {
			await pilot.close();
		}
		console.log("Fleet remote smoke passed: status, camera playback, takeover and release");
	} finally {
		await monitor.close();
	}
});
