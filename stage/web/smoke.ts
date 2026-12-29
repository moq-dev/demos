import { chromium } from "playwright";

const server = Bun.spawn(["bun", "--bun", "vite", "--host", "127.0.0.1", "--port", "4173"], {
	stdout: "ignore",
	stderr: "inherit",
});
try {
	await new Promise((resolve) => setTimeout(resolve, 750));
	const browser = await chromium.launch({ headless: true });
	try {
		const page = await browser.newPage();
		await page.goto("http://127.0.0.1:4173", { waitUntil: "networkidle" });
		await page.locator("moq-stage").waitFor();
		if (!(await page.locator("moq-stage").evaluate((element) => !!element.shadowRoot?.querySelector("canvas"))))
			throw new Error("stage canvas did not mount");
	} finally {
		await browser.close();
	}
} finally {
	server.kill();
}
