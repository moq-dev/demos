// Just the parts of Playwright used here, which only the packages under test install.
interface Route {
	fetch(): Promise<{ status(): number }>;
	// biome-ignore lint/suspicious/noExplicitAny: Playwright's own response type, passed straight back.
	fulfill(options: { response: any }): Promise<void>;
	abort(): Promise<void>;
}
interface Page {
	route(matches: (url: URL) => boolean, handler: (route: Route) => Promise<void>): Promise<unknown>;
}

const PROPAGATION = 20_000;

/**
 * Refetch what `origin` answers with a 404. Our Workers fall back to a page, so on a just-uploaded version's preview
 * URL a 404 comes from a Cloudflare machine that does not have the version yet, even after others served it.
 */
export async function awaitPropagation(page: Page, origin: string): Promise<void> {
	// Local dev servers are plain HTTP. Skip them, since Chromium keeps an intercepted page from reaching a loopback relay.
	if (!origin.startsWith("https:")) return;
	await page.route(
		// Vite has no icon to serve, and none is worth the wait.
		(url) => url.origin === origin && url.pathname !== "/favicon.ico",
		async (route) => {
			const deadline = performance.now() + PROPAGATION;
			try {
				for (;;) {
					const response = await route.fetch();
					if (response.status() !== 404 || performance.now() > deadline) return await route.fulfill({ response });
					await Bun.sleep(250);
				}
			} catch {
				// The page closed, or the request failed as it would have without us.
				await route.abort().catch(() => {});
			}
		},
	);
}
