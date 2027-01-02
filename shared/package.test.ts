import { expect, test } from "bun:test";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { checkWorker, jobLimit, manifest, pack, runBounded, validate, workspace } from "./package.ts";

test("only release workspaces may satisfy workspace dependencies", () => {
	const voice = workspace("voice");
	expect(manifest(voice).dependencies["@moq/demo-ui"]).toBe(`^${workspace("shared/ui").version}`);
	voice.dependencies["@moq/demo-carla"] = "workspace:*";
	expect(() => manifest(voice)).toThrow("Unpublishable dependency @moq/demo-carla");
});

// Exercise the same graph checks that inspect the staged package and npm tarball.
const pkg = manifest(workspace("voice"));
function fixture() {
	const files = new Map([
		["README.md", "Voice"],
		["LICENSE-MIT", "MIT"],
		["LICENSE-APACHE", "Apache"],
	]);
	for (const entry of Object.values(pkg.exports)) {
		if (typeof entry === "string") throw new Error("Unexpected CSS export");
		files.set(entry.default.slice(2), "export {};");
		files.set(entry.types.slice(2), "export {};");
	}
	files.set("worker/voice.js", 'export { ticket } from "../src/lib.js";');
	files.set("src/lib.js", 'export const ticket = () => import("../chunk.js");');
	files.set("chunk.js", 'import "@moq/auth";');
	return files;
}

test("Worker isolation follows re-exports, dynamic imports and declaration imports", () => {
	const files = fixture();
	files.set("src/element.js", 'import "@moq/demo-ui/embed"; class Player extends HTMLElement {}');
	validate(pkg, files);
	for (const leak of ['import "node:fs";', 'import "@moq/watch";', "document.title", 'import "./src/element.js";']) {
		files.set("chunk.js", leak);
		expect(() => validate(pkg, files)).toThrow("in Worker");
	}
	files.set("chunk.js", "export {};");
	files.set("worker/voice.d.ts", 'export type C = import("../src/lib.js").C;');
	files.set("src/lib.d.ts", "export type C = HTMLElement;");
	expect(() => validate(pkg, files)).toThrow("DOM in Worker");
});

test("Worker isolation reads real imports, not comments or strings", () => {
	checkWorker("worker.js", '// See node:fs and @moq/watch.\nexport const hint = "use node:fs or @moq/publish";');
	checkWorker("worker.d.ts", '/** Unlike "@moq/watch". */ export type Hint = "node:fs";');
	for (const js of [
		'import "node:fs";',
		'export * from "@moq/publish";',
		'await import("@moq/watch/element");',
		'import "@moq/demo-boy";',
		'import "@moq/demo-fleet/embed";',
		'import "@moq/demo-stage/element";',
		'require("node:fs");',
		'var fs = __require("node:fs");',
		'var fs = __require2("node:fs");',
	])
		expect(() => checkWorker("worker.js", js), js).toThrow("dependency");
	for (const ts of [
		'export type U = import("@moq/demo-ui/embed").U;',
		'export type B = import("@moq/demo-boy/element").B;',
		'import fs = require("node:fs");',
	])
		expect(() => checkWorker("worker.d.ts", ts), ts).toThrow("dependency");
});

test("the package rejects missing files, undeclared types and build-only syntax", () => {
	const files = fixture();
	files.set("src/cat.d.ts", 'export type T = import("@moq/other/types").T;');
	expect(() => validate(pkg, files)).toThrow("undeclared dependency");
	files.set("src/cat.d.ts", "export {};");
	for (const code of [
		'import "./cat.svg?raw";',
		'import "./stage.css?inline";',
		'import "./asset.wasm?url";',
		'import "./worker.js?worker";',
		'import "./worker.js?sharedworker";',
		'import "./worker.js?worker&inline";',
		'new URL("./yard_aerial.webp?inline", import.meta.url);',
		'new URL("./asset.wasm?url", import.meta.url);',
		"import.meta.env.PUBLIC_KEY",
	]) {
		files.set("src/cat.js", code);
		expect(() => validate(pkg, files), code).toThrow("Vite syntax");
	}
	// Plain query strings in code (and regular relative URLs without Vite queries) are not Vite imports.
	files.set("src/cat.js", 'export const query = "?url"; export const plain = new URL("./a.js", import.meta.url);');
	validate(pkg, files);
	files.delete("src/cat.js");
	expect(() => validate(pkg, files)).toThrow("missing ./src/cat.js");
});

test("sideEffects may be boolean or absent", () => {
	for (const sideEffects of [true, false, undefined])
		expect(manifest({ ...workspace("voice"), sideEffects }).sideEffects).toBe(sideEffects);
});

test("worker globals respect lexical scope and member names", () => {
	checkWorker("worker.js", "function read(window){const document = window.document; return {window: document}}");
	checkWorker("worker.js", "function read(self){const { document } = self; return document;}");
	checkWorker("worker.d.ts", "export interface Record { document: string; window: number }");
	for (const js of [
		"function f(window){} window.alert()",
		"globalThis.document",
		"globalThis?.document",
		'globalThis["document"]',
		'self["localStorage"]',
		"globalThis[`window`]",
		"const { document } = globalThis;",
		"const { window: w } = self;",
		"const { [`sessionStorage`]: s } = globalThis;",
		"let el; ({ HTMLElement: el } = globalThis);",
		"const x = {document}",
		"class Player extends HTMLElement {}",
		"localStorage.getItem('k')",
		"sessionStorage.clear()",
		"customElements.get('moq-voice')",
		"new ResizeObserver(() => {})",
		"new IntersectionObserver(() => {})",
	])
		expect(() => checkWorker("worker.js", js), js).toThrow("DOM in Worker");
	for (const ts of ["export type R = ResizeObserver;", "export type I = IntersectionObserver;"])
		expect(() => checkWorker("worker.d.ts", ts), ts).toThrow("DOM in Worker");
});

test("pack fails with readable labeled error when a package fails", async () => {
	const dir = mkdtempSync(join(tmpdir(), "pack-fail-"));
	try {
		await expect(pack([{ path: "does-not-exist", pkg: workspace("voice") }], dir)).rejects.toThrow("[@moq/demo-voice]");
	} finally {
		rmSync(dir, { recursive: true, force: true });
	}
});

test("jobLimit and runBounded enforce JOBS concurrency bounds and drain failures", async () => {
	expect(jobLimit("1")).toBe(1);
	expect(jobLimit("4")).toBe(4);
	expect(jobLimit("")).toBeGreaterThanOrEqual(1);
	expect(jobLimit("")).toBeLessThanOrEqual(12);
	expect(() => jobLimit("0")).toThrow(RangeError);
	expect(() => jobLimit("abc")).toThrow(RangeError);

	for (const cap of [1, 2]) {
		let active = 0;
		let peak = 0;
		const order = await runBounded(
			cap,
			[0, 1, 2, 3, 4].map((n) => ({
				label: `t${n}`,
				run: async () => {
					active++;
					peak = Math.max(peak, active);
					await Bun.sleep(10);
					active--;
					return n;
				},
			})),
		);
		expect(order).toEqual([0, 1, 2, 3, 4]);
		expect(peak).toBeLessThanOrEqual(cap);
	}

	let finished = false;
	await expect(
		runBounded(2, [
			{
				label: "fail-fast",
				run: async () => {
					throw new Error("boom");
				},
			},
			{
				label: "slow-ok",
				run: async () => {
					await Bun.sleep(15);
					finished = true;
					return "ok";
				},
			},
		]),
	).rejects.toThrow("[fail-fast] boom");
	expect(finished).toBe(true);
});
