import assert from "node:assert/strict";
import { relative, resolve } from "node:path";
import type { Plugin } from "vite";
import { demos } from "./demos.ts";
import { json, render } from "./render.ts";

const REPO = resolve(import.meta.dirname, "../..");

/** Ensure production gallery bundles contain only mounted demos and never pull Stage's 3D stack. */
export function assertMountedModules(moduleIds: readonly string[], repoRoot = REPO): void {
	const local = moduleIds.map((id) => relative(repoRoot, id)).filter((path) => !/^\0|^\.\.|node_modules/.test(path));
	const mounted = demos.flatMap((demo) => (demo.kind === "page" ? [demo.source] : []));
	const expected = ["gallery", "shared", ...mounted].sort();
	const actual = [...new Set(local.map((path) => path.split("/")[0]))].sort();
	assert.deepEqual(actual, expected, `gallery bundled unexpected local packages: ${actual.join(", ")}`);
	// Stage's renderer, several times the size of everything else here.
	const forbidden = moduleIds.filter((id) => /node_modules\/(three|@sparkjsdev)\//.test(id));
	assert.deepEqual(forbidden, [], `gallery bundled forbidden 3D dependencies: ${forbidden.join(", ")}`);
}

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
				// As Cloudflare serves them: `/fleet` is fleet.html.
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
		generateBundle(_options, bundle) {
			const moduleIds = Object.values(bundle).flatMap((file) => (file.type === "chunk" ? file.moduleIds : []));
			assertMountedModules(moduleIds);
			this.emitFile({ type: "asset", fileName: "demos.json", source: json() });
		},
	};
}
