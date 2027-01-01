// Just the parts of Playwright used here, which only the packages under test install.
export interface Route {
	request(): { method(): string; resourceType(): string; url(): string };
	continue(): Promise<void>;
	fetch(): Promise<{ status(): number }>;
	// biome-ignore lint/suspicious/noExplicitAny: Playwright's own response type, passed straight back.
	fulfill(options: { response: any }): Promise<void>;
	abort(): Promise<void>;
}
interface Page {
	route(matches: (url: URL) => boolean, handler: (route: Route) => Promise<void>): Promise<unknown>;
}

export const PROPAGATION = 30_000;

/** Return the last response on timeout so callers can report the actual failure. */
export async function retryPropagation<T>(
	fetch: () => Promise<T>,
	ready: (response: T) => boolean | Promise<boolean>,
	timeout = PROPAGATION,
	interval = 500,
): Promise<T> {
	const deadline = performance.now() + timeout;
	for (;;) {
		const response = await fetch();
		if ((await ready(response)) || performance.now() >= deadline) return response;
		await Bun.sleep(interval);
	}
}

const assets = new Set(["document", "script", "stylesheet", "image", "font", "media", "manifest"]);
export function retryable(route: Route) {
	const request = route.request();
	// Chromium can classify worker scripts as "other" and WASM as "fetch".
	return (
		["GET", "HEAD"].includes(request.method()) &&
		(assets.has(request.resourceType()) || new URL(request.url()).pathname.startsWith("/assets/"))
	);
}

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
			if (!retryable(route)) return route.continue();
			try {
				const response = await retryPropagation(
					() => route.fetch(),
					(response) => response.status() !== 404,
					20_000,
					250,
				);
				await route.fulfill({ response });
			} catch {
				// The page closed, or the request failed as it would have without us.
				await route.abort().catch(() => {});
			}
		},
	);
}
