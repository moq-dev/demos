// Build the npm surface independently of the private workspace and standalone Vite app.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { copyFileSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join, posix, resolve } from "node:path";
import { publint } from "publint";
import { formatMessage } from "publint/utils";
import { type ESTree, parseSync, Visitor } from "rolldown/utils";
import { build } from "vite";
import root from "../package.json";

const repo = join(import.meta.dir, "..");

interface Workspace {
	name: string;
	version: string;
	private: boolean;
	scripts: Record<string, string>;
	devDependencies: Record<string, string>;
	dependencies: Record<string, string>;
	peerDependencies?: Record<string, string>;
	exports: Record<string, string>;
	sideEffects: string[];
	type: string;
	keywords: string[];
	homepage: string;
	bugs: { url: string };
	repository: { directory: string; url: string };
	license: string;
	publishConfig: { access: string };
}

export function workspace(directory: string): Workspace {
	return JSON.parse(readFileSync(resolve(repo, directory, "package.json"), "utf8"));
}

function published(deps: Record<string, string>) {
	const versions = { ...deps };
	for (const [name, range] of Object.entries(deps)) {
		if (!range.startsWith("workspace:")) continue;
		const sibling = root.workspaces.map(workspace).find((pkg) => pkg.name === name);
		assert(sibling?.version && (!sibling.private || sibling.scripts["build:pkg"]), `Unpublishable dependency ${name}`);
		versions[name] = `^${sibling.version}`;
	}
	return versions;
}

const js = (file: string) => file.replace(/\.ts$/, ".js");

export function manifest(source: Workspace) {
	const { private: hidden, devDependencies, scripts, ...pkg } = source;
	assert(hidden && scripts["build:pkg"], `Expected a private build:pkg workspace, got ${pkg.name}`);
	const entries: Record<string, string | { types: string; default: string }> = {};
	for (const [key, file] of Object.entries(pkg.exports)) {
		assert(file.endsWith(".css") || file.endsWith(".ts"), `Unsupported export ${file}`);
		entries[key] = file.endsWith(".css") ? key : { types: file.replace(/\.ts$/, ".d.ts"), default: js(file) };
	}
	const css = Object.values(pkg.exports).some((file) => file.endsWith(".css"));
	pkg.sideEffects = pkg.sideEffects.filter((file) => css || !file.endsWith(".css")).map(js);
	pkg.dependencies = published(pkg.dependencies);
	if (pkg.peerDependencies) pkg.peerDependencies = published(pkg.peerDependencies);
	return { ...pkg, exports: entries };
}

function modules(file: string, code: string) {
	const ast = parseSync(file, code);
	assert(!ast.errors.length, `${file}: ${ast.errors.map((error) => error.message).join("\n")}`);
	const imports: ESTree.StringLiteral[] = [];
	const add = ({ source }: { source: ESTree.StringLiteral | null }) => {
		if (source) imports.push(source);
	};
	let dom = false;
	new Visitor({
		ImportDeclaration: add,
		ExportNamedDeclaration: add,
		ExportAllDeclaration: add,
		TSImportType: add,
		ImportExpression({ source }) {
			assert(source.type === "Literal" && typeof source.value === "string", `${file}: nonliteral import`);
			imports.push(source);
		},
		Identifier({ name }) {
			if (["window", "document", "HTMLElement"].includes(name)) dom = true;
		},
	}).visit(ast.program);
	return { imports, dom };
}

// TypeScript's rewriteRelativeImportExtensions only rewrites JS. Keep declaration map
// columns intact by changing just the equally long suffix, including import() types.
function declarations(file: string, code: string) {
	for (const { start, end, value } of modules(file, code).imports) {
		if (value.startsWith(".") && value.endsWith(".ts")) {
			code = code.slice(0, start) + jsSpecifier(code.slice(start, end)) + code.slice(end);
		}
	}
	return code;
}

function jsSpecifier(literal: string) {
	return literal.replace(/\.ts(["'])$/, ".js$1");
}

function packageName(id: string) {
	return id
		.split("/")
		.slice(0, id.startsWith("@") ? 2 : 1)
		.join("/");
}

function declared(pkg: ReturnType<typeof manifest>) {
	return new Set([...Object.keys(pkg.dependencies), ...Object.keys(pkg.peerDependencies ?? {})]);
}

export function checkWorker(file: string, code: string) {
	const { dom } = modules(file, code);
	assert(!dom, `${file}: DOM in Worker`);
	assert(
		!/\bnode:([\w/-]+)|@moq\/(demo-ui|publish|watch)\b/.test(code),
		`${file}: Node or browser dependency in Worker`,
	);
}

export function validate(pkg: ReturnType<typeof manifest>, files: Map<string, string>) {
	const { name } = pkg;
	assert(pkg.type === "module" && pkg.keywords?.length && pkg.homepage && pkg.bugs?.url, `${name}: missing metadata`);
	assert(pkg.repository?.directory && pkg.repository.url && pkg.publishConfig?.access === "public", name);
	assert.equal(pkg.license, "(MIT OR Apache-2.0)");
	assert(!JSON.stringify(pkg).includes("workspace:"), `${name}: workspace dependency`);
	assert(!("private" in pkg || "scripts" in pkg || "devDependencies" in pkg), `${name}: workspace metadata`);
	for (const file of ["README.md", "LICENSE-APACHE", "LICENSE-MIT"])
		assert(files.get(file)?.trim(), `${name}: missing ${file}`);
	const readme = files.get("README.md") ?? "";
	assert(!/\]\((?!https?:\/\/|mailto:|#)/.test(readme), `${name}: relative README link`);
	assert(
		!/(?:!\[.*?\]\(|<img[^>]*src=["'])https?:\/\/github\.com\/[^\s]+\/blob\//i.test(readme),
		`${name}: blob image`,
	);
	for (const [key, entry] of Object.entries(pkg.exports)) {
		assert(!key.startsWith("./test"), `${name}: test export`);
		for (const target of typeof entry === "string" ? [entry] : [entry.types, entry.default]) {
			assert(files.has(target.slice(2)), `${name}: missing ${target}`);
		}
	}

	const deps = declared(pkg);
	const graph = new Map<string, string[]>();
	for (const [file, code] of files) {
		assert(!file.endsWith(".ts") || file.endsWith(".d.ts"), `${name}: raw TypeScript ${file}`);
		if (!file.endsWith(".js") && !file.endsWith(".d.ts")) continue;
		assert(!/\?(inline|no-inline|raw)\b|import\.meta\.(env|glob)\b/.test(code), `${name}: Vite syntax in ${file}`);
		const edges: string[] = [];
		for (const { value: id } of modules(file, code).imports) {
			if (id.startsWith(".")) {
				assert(id.endsWith(".js"), `${file}: expected a .js extension on ${id}`);
				const path = posix.join(posix.dirname(file), id);
				const target = file.endsWith(".d.ts") ? path.replace(/\.js$/, ".d.ts") : path;
				assert(files.has(target), `${file}: missing ${target}`);
				edges.push(target);
			} else {
				assert(id.startsWith("node:") || deps.has(packageName(id)), `${file}: undeclared dependency ${id}`);
			}
		}
		graph.set(file, edges);
	}
	const worker = pkg.exports["./worker"];
	if (worker && typeof worker !== "string") {
		const reachable = new Set([worker.default.slice(2), worker.types.slice(2)]);
		for (const file of reachable) {
			checkWorker(file, files.get(file) ?? "");
			for (const target of graph.get(file) ?? []) reachable.add(target);
		}
	}
}

export async function lint(options: Parameters<typeof publint>[0]) {
	const { messages, pkg } = await publint({ ...options, level: "warning" });
	if (messages.length) throw new Error(messages.map((message) => formatMessage(message, pkg)).join("\n"));
}

async function stage() {
	const source = workspace(process.cwd());
	const pkg = manifest(source);
	const deps = declared(pkg);
	const entry: Record<string, string> = {};
	for (const file of Object.values(source.exports)) {
		if (file.endsWith(".ts")) entry[file.slice(2, -3)] = resolve(file);
	}
	rmSync("pkg", { recursive: true, force: true });
	await build({
		configFile: false,
		publicDir: false,
		envDir: false,
		define: {
			"import.meta.env.PUBLIC_VOICE_PROJECT": "undefined",
			"import.meta.env.PUBLIC_VOICE_RELAY_URL": "undefined",
			"import.meta.env.PUBLIC_TURNSTILE_SITE_KEY": "undefined",
		},
		build: {
			outDir: "pkg",
			target: "esnext",
			sourcemap: true,
			lib: { entry, formats: ["es"], fileName: (_, name) => `${name}.js` },
			rolldownOptions: {
				experimental: { attachDebugInfo: "none" },
				output: { preserveModules: true, preserveModulesRoot: process.cwd() },
				external: (id) =>
					!id.endsWith(".css?inline") &&
					(id.startsWith("node:") || id.startsWith("@moq/") || deps.has(packageName(id))),
			},
		},
	});
	execFileSync("tsc", ["-p", "tsconfig.pkg.json"], { stdio: "inherit" });
	for (const [key, file] of Object.entries(source.exports)) {
		if (file.endsWith(".css")) copyFileSync(file, join("pkg", key));
	}
	copyFileSync("README.md", "pkg/README.md");
	for (const license of ["LICENSE-MIT", "LICENSE-APACHE"]) copyFileSync(join(repo, license), join("pkg", license));
	writeFileSync("pkg/package.json", `${JSON.stringify(pkg, null, 2)}\n`);

	const files = new Map<string, string>();
	for (const file of new Bun.Glob("**/*").scanSync("pkg")) {
		const path = join("pkg", file);
		let code = readFileSync(path, "utf8");
		if (file.endsWith(".d.ts")) {
			code = declarations(file, code);
			writeFileSync(path, code);
		}
		files.set(file, code);
	}
	validate(pkg, files);
	await lint({ pkgDir: resolve("pkg"), pack: false });
}

if (import.meta.main) await stage();
