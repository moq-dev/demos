// Build the npm surface independently of the private workspace and standalone Vite app.
import assert from "node:assert/strict";
import { chmodSync, copyFileSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { availableParallelism } from "node:os";
import { join, posix, resolve } from "node:path";
import { publint } from "publint";
import { formatMessage } from "publint/utils";
import { type ESTree, parseSync, transformSync, Visitor } from "rolldown/utils";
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
	sideEffects?: boolean | string[];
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

export function discover() {
	const packages = root.workspaces
		.map((path) => {
			assert(!/[*?[\]{}!]/.test(path), `Unsupported workspace pattern: ${path}`);
			return { path, pkg: workspace(path) };
		})
		.filter(({ pkg }) => {
			if (!pkg.scripts?.["build:pkg"] && !pkg.scripts?.release && !pkg.publishConfig) return false;
			assert(
				pkg.private && pkg.scripts?.["build:pkg"] && pkg.scripts.release,
				`Incomplete release configuration for ${pkg.name}`,
			);
			return true;
		});
	assert(
		packages.length && new Set(packages.map(({ pkg }) => pkg.name)).size === packages.length,
		"Missing or duplicate release packages",
	);
	return packages;
}

export function jobLimit(raw = process.env.JOBS): number {
	if (raw === undefined || raw === "") return Math.max(1, Math.min(availableParallelism(), 12));
	if (!/^[1-9]\d*$/.test(raw)) throw new RangeError(`JOBS must be a positive integer, got ${raw}`);
	return Number(raw);
}

export async function runBounded<T>(limit: number, tasks: { label: string; run: () => Promise<T> }[]): Promise<T[]> {
	if (!Number.isInteger(limit) || limit < 1) throw new RangeError(`limit must be a positive integer, got ${limit}`);
	const results = new Array<PromiseSettledResult<T>>(tasks.length);
	let next = 0;
	const workers = Math.min(limit, tasks.length);
	await Promise.all(
		Array.from({ length: workers }, async () => {
			while (next < tasks.length) {
				const index = next++;
				try {
					results[index] = { status: "fulfilled", value: await tasks[index].run() };
				} catch (reason) {
					results[index] = { status: "rejected", reason };
				}
			}
		}),
	);
	const errors: string[] = [];
	const values: T[] = [];
	for (const [index, result] of results.entries()) {
		if (result.status === "rejected") {
			const message = result.reason instanceof Error ? result.reason.message : String(result.reason);
			const prefix = `[${tasks[index].label}]`;
			errors.push(message.startsWith(prefix) ? message : `${prefix} ${message}`);
		} else {
			values.push(result.value);
		}
	}
	if (errors.length) throw new Error(errors.join("\n\n"));
	return values;
}

async function runCommand(
	label: string,
	cmd: string[],
	cwd: string,
	env: NodeJS.ProcessEnv = process.env,
): Promise<string> {
	const child = Bun.spawn(cmd, { cwd, env, stdin: "ignore", stdout: "pipe", stderr: "pipe" });
	const [stdout, stderr, code] = await Promise.all([
		new Response(child.stdout).text(),
		new Response(child.stderr).text(),
		child.exited,
	]);
	if (code !== 0) {
		const output = [stdout.trim(), stderr.trim()].filter(Boolean).join("\n");
		throw new Error(`[${label}] ${cmd.join(" ")} failed with exit code ${code}${output ? `\n${output}` : ""}`);
	}
	return stdout;
}

export async function pack(packages: ReturnType<typeof discover>, directory: string) {
	const limit = jobLimit();
	const stageSlots = Math.min(2, limit);
	const packageSlots = Math.max(1, Math.floor(limit / stageSlots));
	const childEnv = { ...process.env, JOBS: String(stageSlots) };
	return runBounded(
		packageSlots,
		packages.map(({ path, pkg: source }) => ({
			label: source.name,
			run: async () => {
				const cwd = join(repo, path);
				await runCommand(source.name, ["bun", "run", "build:pkg"], cwd, childEnv);
				const packed = await runCommand(
					source.name,
					["npm", "pack", join(cwd, "pkg"), "--json", "--pack-destination", directory, "--offline", "--ignore-scripts"],
					directory,
				);
				const [result] = JSON.parse(packed) as [
					{ filename: string; name: string; version: string; integrity?: string },
				];
				const pkg = manifest(source);
				assert.equal(result.name, pkg.name);
				assert.equal(result.version, pkg.version);
				assert(result.integrity, `npm pack did not return integrity for ${pkg.name}`);
				return {
					name: result.name,
					version: result.version,
					tarball: join(directory, result.filename),
					integrity: result.integrity,
					path,
					manifest: pkg,
				};
			},
		})),
	);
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
	if (Array.isArray(pkg.sideEffects))
		pkg.sideEffects = pkg.sideEffects.filter((file) => css || !file.endsWith(".css")).map(js);
	pkg.dependencies = published(pkg.dependencies);
	if (pkg.peerDependencies) pkg.peerDependencies = published(pkg.peerDependencies);
	return { ...pkg, exports: entries };
}

function modules(file: string, code: string) {
	const ast = parseSync(file, code);
	assert(!ast.errors.length, `${file}: ${ast.errors.map((error) => error.message).join("\n")}`);
	const imports: ESTree.StringLiteral[] = [];
	const assetUrls: string[] = [];
	const literal = (node?: ESTree.Node) => {
		if (node?.type === "Literal" && typeof node.value === "string") imports.push(node as ESTree.StringLiteral);
	};
	const isImportMetaUrl = (node?: ESTree.Node) =>
		node?.type === "MemberExpression" &&
		!node.computed &&
		node.object.type === "MetaProperty" &&
		node.object.meta.name === "import" &&
		node.object.property.name === "meta" &&
		node.property.type === "Identifier" &&
		node.property.name === "url";
	const add = ({ source }: { source: ESTree.StringLiteral | null }) => {
		if (source) imports.push(source);
	};
	let dom = false;
	const staticKey = (node: ESTree.Node): string | undefined => {
		if (node.type === "Literal" && typeof node.value === "string") return node.value;
		if (node.type === "TemplateLiteral" && node.expressions.length === 0)
			return node.quasis[0]?.value.cooked ?? undefined;
		return undefined;
	};
	const destructure = (target: ESTree.Node, source: ESTree.Node | null) => {
		if (target.type !== "ObjectPattern" || source?.type !== "Identifier" || source.name !== workerGlobal) return;
		for (const prop of target.properties) {
			if (prop.type !== "Property") continue;
			const { key } = prop;
			if (key.type === "Identifier" && !prop.computed && browser.includes(key.name)) dom = true;
			const name = staticKey(key);
			if (name !== undefined && browser.includes(name)) dom = true;
		}
	};
	new Visitor({
		ImportDeclaration: add,
		ExportNamedDeclaration: add,
		ExportAllDeclaration: add,
		TSImportType: add,
		ImportExpression({ source }) {
			assert(source.type === "Literal" && typeof source.value === "string", `${file}: nonliteral import`);
			imports.push(source);
		},
		// Bundlers keep a CommonJS dependency's external as require(), __require() or __require2().
		CallExpression({ callee, arguments: args }) {
			if (callee.type === "Identifier" && /^(?:__)?require\d*$/.test(callee.name)) literal(args[0]);
		},
		NewExpression({ callee, arguments: args }) {
			if (callee.type === "Identifier" && callee.name === "URL" && isImportMetaUrl(args[1])) {
				const target = staticKey(args[0]);
				if (target !== undefined) assetUrls.push(target);
			}
		},
		TSExternalModuleReference({ expression }) {
			literal(expression);
		},
		VariableDeclarator({ id, init }) {
			destructure(id, init);
		},
		AssignmentExpression({ left, right }) {
			destructure(left, right);
		},
		MemberExpression({ object, property, computed }) {
			if (object.type !== "Identifier" || object.name !== workerGlobal) return;
			if (!computed) {
				if (property.type === "Identifier" && browser.includes(property.name)) dom = true;
				return;
			}
			const name = staticKey(property);
			if (name !== undefined && browser.includes(name)) dom = true;
		},
		Identifier({ name }) {
			if (file.endsWith(".d.ts") && domTypes.includes(name)) dom = true;
		},
		TSQualifiedName({ left, right }) {
			if (
				left.type === "Identifier" &&
				(browser.includes(left.name) || (left.name === "globalThis" && browser.includes(right.name)))
			)
				dom = true;
		},
		TSTypeQuery({ exprName }) {
			if (exprName.type === "Identifier" && browser.includes(exprName.name)) dom = true;
		},
	}).visit(ast.program);
	return { imports, assetUrls, dom };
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

const browserPackages = ["@moq/publish", "@moq/watch"];
const browser = [
	"window",
	"document",
	"HTMLElement",
	"localStorage",
	"sessionStorage",
	"customElements",
	"ResizeObserver",
	"IntersectionObserver",
];
const domTypes = ["HTMLElement", "ResizeObserver", "IntersectionObserver"];
const workerGlobal = "__workerGlobalObject__";

function isBrowserPackage(id: string) {
	const pkg = packageName(id);
	return pkg.startsWith("@moq/demo-") || browserPackages.includes(pkg);
}

export function checkWorker(file: string, code: string) {
	let source = code;
	// Rolldown's define resolves lexical scope and leaves property names alone.
	if (!file.endsWith(".d.ts")) {
		const marker = "__forbiddenWorkerGlobal__";
		const names = browser.flatMap((name) => [name, `globalThis.${name}`, `self.${name}`]);
		// Mark the unshadowed global objects for destructuring and computed-member checks too.
		const define = {
			...Object.fromEntries(names.map((name) => [name, marker])),
			globalThis: workerGlobal,
			self: workerGlobal,
		};
		const result = transformSync(file, code, { define });
		assert(!result.errors.length && !result.code.includes(marker), `${file}: DOM in Worker`);
		source = result.code;
	}
	const { imports, dom } = modules(file, source);
	assert(!dom, `${file}: DOM in Worker`);
	for (const { value: id } of imports) {
		assert(!id.startsWith("node:") && !isBrowserPackage(id), `${file}: Node or browser dependency ${id} in Worker`);
	}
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
		assert(!/import\.meta\.(env|glob)\b/.test(code), `${name}: Vite syntax in ${file}`);
		const parsed = modules(file, code);
		for (const url of parsed.assetUrls) {
			assert(
				!/[?&](inline|no-inline|raw|url|worker|sharedworker)(?:[=&]|$)/.test(url),
				`${name}: Vite syntax in ${file}`,
			);
		}
		const edges: string[] = [];
		for (const { value: id } of parsed.imports) {
			assert(
				!/[?&](inline|no-inline|raw|url|worker|sharedworker)(?:[=&]|$)/.test(id),
				`${name}: Vite syntax in ${file}`,
			);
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
	mkdirSync("pkg", { recursive: true });
	const buildJs = () =>
		build({
			configFile: false,
			publicDir: false,
			envDir: false,
			build: {
				outDir: "pkg",
				emptyOutDir: false,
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
	const emitTypes = () => runCommand(pkg.name, ["tsc", "-p", "tsconfig.pkg.json"], process.cwd());
	if (jobLimit() === 1) {
		await buildJs();
		await emitTypes();
	} else {
		await Promise.all([buildJs(), emitTypes()]);
	}
	for (const [key, file] of Object.entries(source.exports)) {
		if (file.endsWith(".css")) copyFileSync(file, join("pkg", key));
	}
	copyFileSync("README.md", "pkg/README.md");
	for (const license of ["LICENSE-MIT", "LICENSE-APACHE"]) copyFileSync(join(repo, license), join("pkg", license));
	writeFileSync("pkg/package.json", `${JSON.stringify(pkg, null, 2)}\n`);

	const files = new Map<string, string>();
	for (const file of new Bun.Glob("**/*").scanSync("pkg")) {
		const path = join("pkg", file);
		// npm includes mode bits in dist.integrity. Normalize staged files even under umask 077.
		chmodSync(path, 0o644);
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
