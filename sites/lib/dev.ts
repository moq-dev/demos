/**
 * Teach the Vite dev server the routing that the Worker does in production, so
 * `/anon/foo.hang` loads the page locally instead of 404ing.
 */
import type { Plugin } from "vite";
import { route } from "./route";

export function routing({ obs = false }: { obs?: boolean } = {}): Plugin {
	return {
		name: "moq-routing",
		configureServer(server) {
			server.middlewares.use((req, res, next) => {
				// Only navigations are ours. Module and asset requests have to reach
				// Vite untouched, or `/logo.svg` gets mistaken for a broadcast path and
				// redirected. In production that split is `run_worker_first`.
				if (!req.headers.accept?.includes("text/html")) return next();

				const url = new URL(req.url ?? "/", "http://localhost");

				const { source, headers, status } = route(url, obs, req.method);
				for (const [key, value] of Object.entries(headers)) res.setHeader(key, value);
				if (status) {
					res.writeHead(status);
					res.end();
					return;
				}

				// The browser keeps the real URL, which is what the page reads.
				req.url = source ? "/obs.html" : "/";
				next();
			});
		},
	};
}
