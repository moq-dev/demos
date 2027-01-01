/**
 * The Cloudflare Worker behind moq.pub and moq.watch: serve the Vite build, and
 * hand every broadcast path to the page that renders it. It only moves
 * legacy links to their path; the browser mints moq.pub's private broadcasts.
 */

import { noindex } from "./robots";
import { route } from "./route";

interface Env {
	ASSETS: { fetch: (request: Request) => Promise<Response> };
	/** Set by the staging env in each site's wrangler.jsonc. */
	NOINDEX?: boolean;
}

export function createWorker({ obs = false }: { obs?: boolean } = {}) {
	return {
		async fetch(request: Request, env: Env): Promise<Response> {
			return noindex(await serve(request, env, obs), env);
		},
	};
}

// moq.pub uses the shared entrypoint directly.
export default createWorker();

async function serve(request: Request, env: Env, obs: boolean): Promise<Response> {
	const url = new URL(request.url);

	const { source, headers, status } = route(url, obs, request.method);
	if (status) return new Response(null, { status, headers });

	// The asset binding may return immutable headers or a canonical redirect.
	const asset = await page(request, env, url, source);
	const head = request.method === "HEAD";
	if (!source && !head) return asset;
	const response = new Response(head ? null : asset.body, asset);
	for (const [key, value] of Object.entries(headers)) response.headers.set(key, value);
	return response;
}

async function page(request: Request, env: Env, url: URL, source: boolean): Promise<Response> {
	// "/" would hit index.html first. Elsewhere let real assets win, including
	// paths that look like broadcasts. A .hang suffix isn't enough to tell.
	if (!source || url.pathname !== "/") {
		const asset = await env.ASSETS.fetch(request);
		if (asset.status !== 404) return asset;
	}

	// Cloudflare redirects *.html to these canonical paths, losing the broadcast.
	const path = new URL(source ? "/obs" : "/", url);
	return env.ASSETS.fetch(new Request(path, { method: request.method, headers: request.headers }));
}
