/** Move legacy links into the explicit /<project>/<broadcast> URL scheme. */
import * as Broadcast from "./broadcast";
import { isObs } from "./obs";

export function redirect(url: URL): string | undefined {
	if (Broadcast.parse(url.pathname)) return undefined;
	const params = new URLSearchParams(url.search);
	const project = params.get("project");
	const name = params.get("name");
	if (!project || !name) return undefined;
	const path = Broadcast.path({ project, name });
	if (!Broadcast.parse(path)) return undefined;
	params.delete("name");
	params.delete("project");
	const query = params.toString();
	return path + (query ? `?${query}` : "");
}

/** Shared response policy for Worker requests and Vite navigations. */
export function route(url: URL, obs: boolean, method = "GET") {
	const source = obs && isObs(url);
	const headers: Record<string, string> = {};
	if (source) headers["Referrer-Policy"] = "no-referrer";
	if (method !== "GET" && method !== "HEAD") {
		headers.Allow = "GET, HEAD";
		return { source, headers, status: 405 };
	}
	const location = redirect(url);
	if (location) {
		// Legacy links can carry credentials.
		headers.Location = location;
		headers["Cache-Control"] = "no-store";
		return { source, headers, status: 302 };
	}
	return { source, headers };
}
