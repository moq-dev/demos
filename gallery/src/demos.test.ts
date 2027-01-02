import { expect, test } from "bun:test";
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { build } from "vite";
import root from "../../package.json";
import { demos, local, RELAY } from "./demos.ts";
import { assertMountedModules } from "./plugin.ts";
import { json, render } from "./render.ts";

const REPO = join(import.meta.dir, "../..");

test("every demo in the repository is listed", () => {
	// Each demo's web app is a workspace in the demo's directory. These two are not demos.
	const directories = new Set(root.workspaces.map((path) => path.split("/")[0]));
	directories.delete("shared");
	directories.delete("gallery");
	// Fleet replaced it. Its directory goes once moq.dev stops streaming it.
	directories.delete("carla");
	const listed = new Set([...demos, ...local].map(({ source }) => source));
	expect([...listed].sort()).toEqual([...directories].sort());
});

test("nothing is both live and local", () => {
	const live = new Set(demos.map(({ source }) => source));
	expect(local.filter(({ source }) => live.has(source))).toEqual([]);
});

test("each live demo has its own slug and poster", () => {
	expect(new Set(demos.map(({ slug }) => slug)).size).toBe(demos.length);
	for (const { slug } of demos) expect(existsSync(join(REPO, `gallery/public/posters/${slug}.jpg`))).toBe(true);
});

test("the index links to every demo, and each page mounts its own", () => {
	const files = render("http://relay.test/?a=1&b=2");
	const index = files.get("index.html");
	for (const demo of demos) {
		const html = demo.kind === "page" ? files.get(`${demo.slug}.html`) : undefined;
		expect(index).toContain(`href="${demo.kind === "page" ? `/${demo.slug}` : demo.href}"`);
		if (demo.kind === "page") expect(html).toContain(`<${demo.tag} url="http://relay.test/?a=1&amp;b=2"`);
	}
	expect([...files.keys()].sort()).toEqual(
		["404.html", "index.html", ...demos.filter(({ kind }) => kind === "page").map(({ slug }) => `${slug}.html`)].sort(),
	);
});

test("/demos.json lists them for other sites", () => {
	const list: { title: string; url: string }[] = JSON.parse(json());
	expect(list.map(({ title }) => title)).toEqual(demos.map(({ title }) => title));
	for (const { url } of list) expect(new URL(url).protocol).toBe("https:");
	for (const demo of demos)
		if (demo.kind === "link") expect(list.find(({ title }) => title === demo.title)?.url).toBe(demo.href);
	expect(new URL(RELAY).protocol).toBe("https:");
});

test("the featured demo waits behind its own poster", () => {
	const featured = demos.find(({ kind }) => kind === "page");
	const index = render(RELAY).get("index.html");
	expect(index).toMatch(new RegExp(`paused style="--poster: url\\(/posters/${featured?.slug}\\.jpg\\)"`));
	expect(readFileSync(join(import.meta.dir, "style.css"), "utf8")).not.toContain("/posters/");
});

test("404.html omits the JS entrypoint and gallery ships _headers with CSP and media MIME rules", () => {
	const files = render(RELAY);
	const notFound = files.get("404.html") ?? "";
	expect(notFound).not.toContain("<script");
	expect(notFound).not.toContain("/src/main.ts");
	const headers = readFileSync(join(REPO, "gallery/public/_headers"), "utf8");
	expect(headers).toContain("Content-Security-Policy:");
	expect(headers).toContain("worker-src 'self'");
	expect(headers).toContain("'wasm-unsafe-eval'");
	expect(headers).toContain("X-Content-Type-Options: nosniff");
	expect(headers).toContain("Content-Type: application/wasm");
});

test("assertMountedModules rejects unmounted demos and 3D renderers", () => {
	const mounted = demos.flatMap((demo) =>
		demo.kind === "page" ? [join(REPO, `${demo.source}/web/src/embed.ts`)] : [],
	);
	const valid = [join(REPO, "gallery/src/main.ts"), join(REPO, "shared/ui/src/embed.ts"), ...mounted];
	assertMountedModules(valid, REPO);
	expect(() => assertMountedModules([...valid, join(REPO, "stage/web/src/element.ts")], REPO)).toThrow(
		"unexpected local packages",
	);
	expect(() => assertMountedModules([...valid, join(REPO, "node_modules/three/build/three.module.js")], REPO)).toThrow(
		"forbidden 3D dependencies",
	);
	expect(() => assertMountedModules([...valid, join(REPO, "node_modules/@sparkjsdev/spark/index.js")], REPO)).toThrow(
		"forbidden 3D dependencies",
	);
});

test("the site bundles only the demos it mounts", async () => {
	// Under `just ci`, `just build` runs gallery's real production Vite build right after check-js
	// and executes the same `assertMountedModules` check inside `generateBundle`.
	if (process.env.CI_OVERLAP_BUILD === "1") return;
	const result = await build({ root: join(REPO, "gallery"), logLevel: "error", build: { write: false } });
	if (!("output" in result)) throw new Error("expected one build");
	const files = result.output.flatMap((file) => (file.type === "chunk" ? file.moduleIds : []));
	assertMountedModules(files, REPO);
}, 60_000);
