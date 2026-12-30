import { strict as assert } from "node:assert";
import { chromium } from "playwright";
import { chromiumEnvironment } from "../../shared/test/chromium.ts";

const input = process.argv[2];
if (!input) throw new Error("usage: just stage-remote-smoke <viewer-url>");
const target = new URL(input);
if (!target.searchParams.has("broadcast")) target.searchParams.set("broadcast", "stage/bay");

const browser = await chromium.launch({
	headless: true,
	env: chromiumEnvironment(),
	args: ["--enable-unsafe-swiftshader"],
	...(process.env.CHROME_PATH ? { executablePath: process.env.CHROME_PATH } : { channel: "chromium" }),
});
try {
	const page = await browser.newPage({ viewport: { width: 1024, height: 640 } });
	page.setDefaultTimeout(20_000);
	const errors: string[] = [];
	page.on("pageerror", (error) => errors.push(error.message));
	await page.goto(target.toString(), { waitUntil: "domcontentloaded" });
	const viewer = page.locator("moq-stage");
	await viewer.waitFor();
	await page.waitForFunction(() => {
		const stage = document.querySelector("moq-stage")?.stage;
		return (
			stage?.ready && stage.renderer?.levels.get("panel") === "fine" && stage.renderer.levels.get("bay") === "fine"
		);
	});
	await page.waitForFunction(() => {
		const stage = document.querySelector("moq-stage")?.stage;
		let surfaces = 0;
		stage?.renderer?.scene.traverse((object) => {
			if ("material" in object && (object.material as { map?: { isCanvasTexture?: boolean } }).map?.isCanvasTexture)
				surfaces++;
		});
		return surfaces >= 1 && (stage?.stats.mediaKbps ?? 0) > 0;
	});
	assert.equal(
		await viewer.evaluate((element) => element.shadowRoot?.querySelectorAll("main, footer").length ?? 0),
		0,
		"stage must not duplicate page landmarks in its shadow root",
	);

	const lease = viewer.locator("#lease");
	const button = (name: string) => viewer.getByRole("button", { name, exact: true });
	await viewer.getByLabel("Robot", { exact: true }).selectOption("spare");
	await button("Take control").click();
	await lease.filter({ hasText: "You are piloting" }).waitFor();

	// Pausing tears down the publication, which releases the lease at the relay.
	// Re-enable it and observe the same agent become claimable again.
	await viewer.evaluate((element) => element.setAttribute("paused", ""));
	await page.waitForTimeout(250);
	await viewer.evaluate((element) => element.removeAttribute("paused"));
	await page.waitForFunction(() => document.querySelector("moq-stage")?.stage?.ready === true);
	await viewer.getByLabel("Robot", { exact: true }).selectOption("spare");
	await lease.filter({ hasText: "Free to pilot" }).waitFor();
	assert.deepEqual(errors, []);
	console.log("Remote Stage smoke passed: bay, coarse→fine GLB/SPZ, wrist video, lease release, and embed landmarks.");
} finally {
	await browser.close();
}
