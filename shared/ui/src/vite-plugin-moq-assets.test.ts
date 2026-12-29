import { afterAll, describe, expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { build, createServer } from "vite";
import { media, prebuilt } from "./vite-plugin-moq-assets";

const LIBAV = [/^libav-.*\.wasm\.mjs$/, /^libav-.*\.wasm\.wasm$/];
const sites = [
	{ pkg: "@moq/watch", root: join(import.meta.dir, "../../../sites/watch"), files: [/^render-worklet\.js$/, ...LIBAV] },
	{
		pkg: "@moq/publish",
		root: join(import.meta.dir, "../../../sites/pub"),
		files: [/^capture-worklet\.js$/, /^capture-worker\.js$/, ...LIBAV],
	},
];

const html = (body: Buffer) => /^\s*</.test(body.subarray(0, 64).toString("latin1"));

const temp = mkdtempSync(join(tmpdir(), "moq-assets-"));
afterAll(() => rmSync(temp, { recursive: true, force: true }));

/** A site whose node_modules holds `packages`, each with the given assets, or no assets/ when undefined. */
function fixture(packages: Record<string, Record<string, string> | undefined>): string {
	const root = mkdtempSync(join(temp, "site-"));
	writeFileSync(join(root, "package.json"), "{}");
	writeFileSync(join(root, "main.js"), "console.log(1);");
	for (const [pkg, assets] of Object.entries(packages)) {
		const dir = join(root, "node_modules", pkg);
		mkdirSync(dir, { recursive: true });
		// Like the real packages, export the entry point but not package.json.
		writeFileSync(join(dir, "package.json"), JSON.stringify({ name: pkg, exports: { ".": "./index.js" } }));
		writeFileSync(join(dir, "index.js"), "");
		if (!assets) continue;
		// A nested directory isn't an asset.
		mkdirSync(join(dir, "assets/nested"), { recursive: true });
		for (const [name, body] of Object.entries(assets)) writeFileSync(join(dir, "assets", name), body);
	}
	return root;
}

/** Run a real Vite build and return what it emits to assets/, by filename. */
async function emit(root: string, ...packages: string[]): Promise<Map<string, Buffer>> {
	const result = await build({
		root,
		configFile: false,
		logLevel: "silent",
		plugins: [media(...packages)],
		build: { write: false, rolldownOptions: { input: join(root, "main.js") } },
	});
	if (!("output" in result)) throw new Error("expected a single build output");
	return new Map(
		result.output.flatMap((file) =>
			file.type === "asset" ? [[file.fileName.replace("assets/", ""), Buffer.from(file.source)] as const] : [],
		),
	);
}

describe("prebuilt", () => {
	for (const { pkg, root, files } of sites) {
		test(`finds the files ${pkg} ships`, () => {
			const assets = prebuilt(root, [pkg]);
			for (const file of files) {
				const name = [...assets.keys()].find((name) => file.test(name));
				expect(name, String(file)).toBeDefined();
			}
			for (const [name, body] of assets) {
				expect(body.length, name).toBeGreaterThan(0);
				expect(html(body), name).toBe(false);
			}
		});
	}
});

describe("build", () => {
	test("emits every asset once, byte for byte", async () => {
		const root = fixture({ a: { "a.js": "a", "same.wasm": "\0asm" }, b: { "b.js": "b", "same.wasm": "\0asm" } });
		const assets = await emit(root, "a", "b");
		expect(Object.fromEntries([...assets].map(([name, body]) => [name, body.toString()]))).toEqual({
			"a.js": "a",
			"b.js": "b",
			"same.wasm": "\0asm",
		});
	});

	test("rejects packages that disagree about a file", async () => {
		const root = fixture({ a: { "same.js": "a" }, b: { "same.js": "b" } });
		await expect(emit(root, "a", "b")).rejects.toThrow("b ships a different assets/same.js");
	});

	test("rejects a package without assets", async () => {
		const root = fixture({ missing: undefined, empty: {} });
		await expect(emit(root, "missing")).rejects.toThrow("no prebuilt assets for missing");
		await expect(emit(root, "empty")).rejects.toThrow("no prebuilt assets for empty");
	});
});

describe("dev server", () => {
	for (const { pkg, root } of sites) {
		test(`serves the files ${pkg} ships`, async () => {
			const server = await createServer({
				root,
				configFile: false,
				logLevel: "silent",
				cacheDir: join(temp, "cache", pkg),
				optimizeDeps: { noDiscovery: true },
				plugins: [media(pkg)],
				server: { host: "127.0.0.1", port: 0, ws: false },
			});
			try {
				await server.listen();
				const address = server.httpServer?.address();
				if (!address || typeof address === "string") throw new Error("expected a TCP address");
				const origin = `http://127.0.0.1:${address.port}`;

				for (const [name, body] of prebuilt(root, [pkg])) {
					const response = await fetch(`${origin}/assets/${name}?v=1`);
					expect(response.status).toBe(200);
					expect(response.headers.get("content-type")).toBe(
						name.endsWith(".wasm") ? "application/wasm" : "text/javascript",
					);
					expect(body.equals(Buffer.from(await response.arrayBuffer())), name).toBe(true);
				}

				// Anything else is Vite's to answer, with its SPA fallback for a page.
				const page = await fetch(`${origin}/assets/unknown`, { headers: { accept: "text/html" } });
				expect(page.headers.get("content-type")).toContain("text/html");
			} finally {
				await server.close();
			}
		});
	}
});
