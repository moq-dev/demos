/**
 * The Cloudflare Worker behind moq.pub and moq.watch: serve the Vite build, and
 * hand every broadcast path to the page that renders it. It only moves
 * legacy links to their path; the browser mints moq.pub's private broadcasts.
 */

import * as Broadcast from "./broadcast";
import { isObs } from "./obs";
import { noindex } from "./robots";
import { redirect } from "./route";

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

	const location = redirect(url);
	if (location) {
		// The query can contain credentials, so redirects must not be cached.
		const headers = { Location: location, "Cache-Control": "no-store" } as Record<string, string>;
		if (obs && isObs(url)) headers["Referrer-Policy"] = "no-referrer";
		return new Response(null, {
			status: 302,
			headers,
		});
	}

	const source = obs && isObs(url) && (url.pathname === "/" || Broadcast.parse(url.pathname) !== undefined);
	// "/" would hit index.html first. Elsewhere let real assets win, including
	// paths that look like broadcasts. A .hang suffix isn't enough to tell.
	if (!source || url.pathname !== "/") {
		const asset = await env.ASSETS.fetch(request);
		if (asset.status !== 404) return asset;
	}

	// Cloudflare redirects *.html to these canonical paths, losing the broadcast.
	const page = new URL(source ? "/obs" : "/", url);
	const asset = await env.ASSETS.fetch(new Request(page, { headers: request.headers }));
	if (!source) return asset;
	const response = new Response(asset.body, asset);
	response.headers.set("Referrer-Policy", "no-referrer");
	return response;
}
