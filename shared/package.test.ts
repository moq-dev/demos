import { expect, test } from "bun:test";
import { manifest, validate, workspace } from "./package.ts";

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

test("the package rejects missing files, undeclared types and build-only syntax", () => {
	const files = fixture();
	files.set("src/cat.d.ts", 'export type T = import("@moq/other/types").T;');
	expect(() => validate(pkg, files)).toThrow("undeclared dependency");
	files.set("src/cat.d.ts", "export {};");
	for (const code of ['import "./cat.svg?raw";', 'import "./stage.css?inline";', "import.meta.env.PUBLIC_KEY"]) {
		files.set("src/index.js", code);
		expect(() => validate(pkg, files)).toThrow("Vite syntax");
	}
	files.delete("src/index.js");
	expect(() => validate(pkg, files)).toThrow("missing ./src/index.js");
});
