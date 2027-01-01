import { expect, test } from "bun:test";
import { existsSync } from "node:fs";
import { join } from "node:path";
import root from "../../package.json";
import { demos, local, RELAY } from "./demos.ts";
import { json, render } from "./render.ts";

const REPO = join(import.meta.dir, "../..");

test("every demo in the repository is listed", () => {
	// Each demo's web app is a workspace in the demo's directory. These two are not demos.
	const directories = new Set(root.workspaces.map((path) => path.split("/")[0]));
	directories.delete("shared");
	directories.delete("gallery");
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
	expect(new URL(RELAY).protocol).toBe("https:");
});
