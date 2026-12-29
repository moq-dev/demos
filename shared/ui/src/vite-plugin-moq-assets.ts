import { existsSync, readdirSync, readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, extname, join } from "node:path";
import type { Plugin } from "vite";

const TYPES: Record<string, string> = {
	".js": "text/javascript",
	".mjs": "text/javascript",
	".wasm": "application/wasm",
};

/** Each package's prebuilt `assets/*` by filename, resolved from `root`. */
export function prebuilt(root: string, packages: string[]): Map<string, Buffer> {
	const require = createRequire(join(root, "package.json"));
	const assets = new Map<string, Buffer>();

	for (const pkg of packages) {
		// The packages don't export their package.json, so start from the entry point beside assets/.
		const dir = join(dirname(require.resolve(pkg)), "assets");
		const files = existsSync(dir) ? readdirSync(dir, { withFileTypes: true }).filter((entry) => entry.isFile()) : [];
		if (files.length === 0) throw new Error(`no prebuilt assets for ${pkg} in ${dir}`);

		for (const { name } of files) {
			const source = readFileSync(join(dir, name));
			const existing = assets.get(name);
			if (existing && !existing.equals(source)) {
				throw new Error(`${pkg} ships a different assets/${name} than another package`);
			}
			assets.set(name, source);
		}
	}

	return assets;
}

/**
 * Serve the packages' prebuilt worklets, workers, and libav fallback at `/assets/` in dev and build.
 * Call each package's `assets("/assets/")` before starting media in the browser.
 */
export function media(...packages: string[]): Plugin {
	let root = "";
	let production = false;

	return {
		name: "moq-assets",

		configResolved(config) {
			root = config.root;
			production = config.command === "build";
		},

		buildStart() {
			// The dev server also runs this hook, but can't emit files.
			if (!production) return;
			for (const [name, source] of prebuilt(root, packages)) {
				this.emitFile({ type: "asset", fileName: `assets/${name}`, source });
			}
		},

		configureServer(server) {
			const assets = prebuilt(server.config.root, packages);
			server.middlewares.use((req, res, next) => {
				const path = req.url?.split("?", 1)[0] ?? "";
				const name = path.startsWith("/assets/") ? path.slice("/assets/".length) : "";
				const source = assets.get(name);
				if (!source) return next();

				res.setHeader("Content-Type", TYPES[extname(name)] ?? "application/octet-stream");
				res.end(source);
			});
		},
	};
}
