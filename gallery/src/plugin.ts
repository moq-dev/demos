import { resolve } from "node:path";
import type { Plugin } from "vite";
import { json, render } from "./render.ts";

/** Serve and build the rendered pages as if each were an HTML file in the Vite root. */
export function pages(relay: string): Plugin {
	const files = render(relay);
	const byId = new Map([...files].map(([name, html]) => [resolve(import.meta.dirname, "..", name), html]));

	return {
		name: "gallery-pages",
		config: () => ({ build: { rolldownOptions: { input: [...byId.keys()] } } }),
		resolveId: (id) => (byId.has(id) ? id : undefined),
		load: (id) => byId.get(id),
		configureServer(server) {
			server.middlewares.use(async (request, response, next) => {
				const { pathname } = new URL(request.url ?? "/", "http://localhost");
				if (pathname === "/demos.json") {
					response.setHeader("Content-Type", "application/json");
					response.end(json());
					return;
				}
				// As Cloudflare serves them: `/stage` is stage.html.
				const html = files.get(pathname === "/" ? "index.html" : `${pathname.slice(1)}.html`);
				if (!html) return next();
				try {
					response.setHeader("Content-Type", "text/html");
					response.end(await server.transformIndexHtml(pathname, html));
				} catch (error) {
					next(error);
				}
			});
		},
		generateBundle() {
			this.emitFile({ type: "asset", fileName: "demos.json", source: json() });
		},
	};
}
