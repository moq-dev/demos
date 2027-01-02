import { afterEach, expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { cargo, check, git, imports, npm, python, requirements, snek, submodules } from "./published.ts";

const temporary: string[] = [];
afterEach(() => {
	for (const root of temporary.splice(0)) rmSync(root, { recursive: true });
});

const gitlink = (path: string) => `100644 ${"a".repeat(40)} 0\tREADME.md\n160000 ${"b".repeat(40)} 0\t${path}\n`;
const module = (path: string, url: string) => `[submodule "${path}"]\n\tpath = ${path}\n\turl = ${url}\n`;

test("a moq submodule is refused by its URL or path", () => {
	for (const url of [
		"https://github.com/moq-dev/moq.git",
		"https://github.com/moq-dev/moq/",
		"git@github.com:moq-dev/moq.git",
		"../moq",
	])
		expect(submodules(module("vendor/net", url), "")).toHaveLength(1);
	expect(submodules(module("moq", "https://example.com/fork.git"), "")).toHaveLength(1);
	expect(submodules(module("assets", "https://github.com/moq-dev/moq.dev.git"), gitlink("assets"))).toEqual([]);
});

test("a gitlink is refused when it is moq or nothing says what it is", () => {
	expect(submodules("", gitlink("vendor/moq"))).toHaveLength(1);
	expect(submodules("", gitlink("vendor/net"))).toHaveLength(1);
	expect(submodules("", `100644 ${"a".repeat(40)} 0\tmoq\n`)).toEqual([]);
});

test("package.json may not reach a moq checkout", () => {
	const file = "boy/web/package.json";
	for (const [name, spec] of [
		["@moq/net", "file:../../../moq/js/net"],
		["@moq/net", "link:@moq/net"],
		["@moq/net", "portal:/home/me/moq/js/net"],
		["@moq/net", "../../shared/net"],
		["@moq/net", "workspace:*"],
		["net", "file:../../moq/js/net"],
		["net", "../../../fork"],
		["net", "file:///home/me/fork"],
	])
		for (const where of ["dependencies", "devDependencies", "overrides", "resolutions"])
			expect(npm(file, JSON.stringify({ [where]: { [name]: spec } }))).toHaveLength(1);
	expect(npm(file, JSON.stringify({ overrides: { "@moq/watch": { "@moq/net": "file:../net" } } }))).toHaveLength(1);
	for (const workspaces of [["moq/js/*"], ["../../../moq/js/net"], { packages: ["../../moq/js/net"] }])
		expect(npm(file, JSON.stringify({ workspaces }))).toHaveLength(1);
	expect(npm(file, JSON.stringify({ name: "@moq/net" }))).toHaveLength(1);
	const allowed = { "@moq/net": "^0.22.3", "@moq/demo-boy": "workspace:*", "@moq/demo-ui": "file:../../shared/ui" };
	expect(npm(file, JSON.stringify({ dependencies: allowed, workspaces: ["shared/ui"] }))).toEqual([]);
});

test("Cargo.toml may not reach a moq checkout", () => {
	const file = "boy/rs/Cargo.toml";
	const moq = `moq-net = { path = "../../../moq/rs/moq-net" }`;
	for (const section of [
		"dependencies",
		"dev-dependencies",
		"build-dependencies",
		"workspace.dependencies",
		"target.'cfg(unix)'.dependencies",
		"patch.crates-io",
	])
		expect(cargo(file, `[${section}]\n${moq}`)).toHaveLength(1);
	expect(cargo(file, `[dependencies.moq-net]\nversion = "0.22"\npath = "../../moq/rs/moq-net"`)).toHaveLength(1);
	expect(cargo(file, `[dependencies]\nmoq-net = { path = "../../../fork" }`)).toHaveLength(1);
	expect(cargo(file, `[patch.crates-io]\nmoq-net = { path = "vendor/net" }`)).toHaveLength(1);
	expect(cargo(".cargo/config.toml", `[patch.crates-io]\n${moq}`)).toHaveLength(1);
	expect(
		cargo(
			file,
			`[[bin]]\nname = "moq"\npath = "src/main.rs"\n[dependencies]\nmoq-net = "0.22"\ncommon = { path = "../../shared/rs" }`,
		),
	).toEqual([]);
});

// Split so this file does not contain the paths it tests for.
const internal = (path: string) => `@moq/${path}`;

test("source may not import a package's unexported files", () => {
	for (const line of [
		`import { x } from "${internal("net/src/origin.ts")}";`,
		`import type { X } from '${internal("watch/dist/index.js")}';`,
		`export * from "${internal("net/src")}";`,
		`await import(\`${internal("demo-boy/src/game.ts")}\`);`,
		`import "../../node_modules/${internal("net/dist/index.js")}";`,
		`@import "${internal("watch/dist/ui.css")}";`,
	])
		expect(imports("a.ts", `\n${line}`)).toEqual([expect.stringContaining("a.ts:2:")]);
	expect(imports("a.ts", `import "@moq/watch/element";\nimport "@moq/clock/test";\nimport "./src/net";`)).toEqual([]);
});

test("git stays in the given repository inside a hook, which exports its own", async () => {
	const [hook, root] = ["hook-", "root-"].map((name) => mkdtempSync(join(tmpdir(), name)));
	temporary.push(hook, root);
	await git(hook, "init", "--quiet");
	const outer = { GIT_DIR: process.env.GIT_DIR, GIT_INDEX_FILE: process.env.GIT_INDEX_FILE };
	Object.assign(process.env, { GIT_DIR: join(hook, ".git"), GIT_INDEX_FILE: join(hook, ".git/index") });
	try {
		await git(root, "init", "--quiet");
		await git(root, "update-index", "--add", "--cacheinfo", `160000,${"c".repeat(40)},moq`);
	} finally {
		for (const [name, value] of Object.entries(outer)) {
			if (value === undefined) delete process.env[name];
			else process.env[name] = value;
		}
	}
	expect(await git(hook, "ls-files", "--stage")).toBe("");
	expect(await git(root, "ls-files", "--stage")).toContain("moq");
});

test("the repository passes, and one with each violation reports them all", async () => {
	expect(await check(join(import.meta.dir, "../.."))).toEqual([]);

	const root = mkdtempSync(join(tmpdir(), "invariants-"));
	temporary.push(root);
	for (const [file, text] of Object.entries({
		".gitmodules": module("moq", "https://github.com/moq-dev/moq"),
		"web/package.json": `{ "dependencies": { "@moq/net": "file:../moq/js/net" } }`,
		"rs/Cargo.toml": `[dependencies]\nmoq-net = { path = "../moq/rs/moq-net" }`,
		"snek.toml": `[external.alias]\npath = "../moq"`,
		"py/requirements-dev.txt": `moq-rs @ git+https://example.org/moq.git`,
		"web/index.ts": `import "${internal("net/src/index.ts")}";`,
	})) {
		mkdirSync(dirname(join(root, file)), { recursive: true });
		writeFileSync(join(root, file), text);
	}
	await git(root, "init", "--quiet");
	await git(root, "update-index", "--add", "--cacheinfo", `160000,${"c".repeat(40)},moq`);
	const found = await check(root);
	for (const file of [
		".gitmodules",
		"moq",
		"web/package.json",
		"rs/Cargo.toml",
		"snek.toml",
		"py/requirements-dev.txt",
		"web/index.ts",
	])
		expect(found.filter((line) => line.startsWith(`${file}:`))).toHaveLength(1);
	expect(found).toHaveLength(7);
});

test("npm rejects remote and patched moq, including nested overrides", () => {
	for (const value of [
		"git+https://example.com/fork",
		"github:owner/repo",
		"git@github.com:fork/moq.git",
		"https://example.com/net.tgz",
		"owner/fork",
	]) {
		for (const entry of [{ dependencies: { "@moq/net": value } }, { overrides: { "@moq/net@0.22": { ".": value } } }])
			expect(npm("package.json", JSON.stringify(entry))).toHaveLength(1);
	}
	expect(npm("package.json", JSON.stringify({ patchedDependencies: { "@moq/net@0.22": "fix.patch" } }))).toHaveLength(
		1,
	);
	expect(npm("package.json", JSON.stringify({ dependencies: { net: "github:moq-dev/moq#main" } }))).toHaveLength(1);
});

test("Cargo rejects git, config paths, and local copies under other directories", () => {
	for (const section of ["patch.crates-io", "workspace.dependencies", "dependencies"])
		expect(
			cargo(
				"Cargo.toml",
				`[${section}]
net = { package = "moq-net", git = "https://example.com/fork" }`,
			),
		).toHaveLength(1);
	expect(cargo(".cargo/config.toml", 'paths = ["vendor"]')).toHaveLength(1);
	for (const name of [
		"moq-net",
		"libmoq",
		"hang",
		"hang-cli",
		"kio",
		"web-transport",
		"web-transport-quinn",
		"qmux",
		"moq-boy",
	])
		expect(
			cargo(
				"vendor/crate/Cargo.toml",
				`[package]
name = "${name}"`,
			),
			name,
		).toHaveLength(1);
	for (const dep of ["hang-cli", "kio", "web-transport-quinn", "qmux"])
		expect(cargo("Cargo.toml", `[dependencies]\n${dep} = { path = "vendor/${dep}" }`), dep).toHaveLength(1);
	expect(
		cargo(
			"Cargo.toml",
			`[dependencies]
moq-net = {path = "vendor/net"}`,
		),
	).toHaveLength(1);
	expect(
		cargo(
			"boy/rs/Cargo.toml",
			`[package]
name = "moq-boy"`,
		),
	).toEqual([]);
});

test("Python accepts PyPI ranges but refuses direct requirements and source overrides", () => {
	for (const text of [
		`[project]
dependencies = ["moq-rs @ git+https://example.org/fork"]`,
		`[project.optional-dependencies]
web = ["MOQ_rs[x]@file:///tmp/wheel"]`,
		`[dependency-groups]
test = ["moq @ https://example.org/moq"]`,
		`[tool.uv.sources]
moq-ffi = {path = "../moq"}`,
		`[tool.uv.sources]
moq-rs = { path = "../moq" }`,
		`[tool.poetry.dependencies]
moq = { git = "https://example.org/moq" }`,
	])
		expect(python("pyproject.toml", text)).toHaveLength(1);
	expect(
		python(
			"pyproject.toml",
			`[project]
dependencies = ["moq-rs>=0.22.1,<0.23"]
[project.optional-dependencies]
moq = ["moq-rs>=0.22.1,<0.23"]
[dependency-groups]
moq = ["moq-rs>=0.22.1,<0.23"]`,
		),
	).toEqual([]);
});

test("requirements.txt accepts PyPI pins but refuses direct URLs, editables, and local moq paths", () => {
	for (const text of [
		"moq-rs @ git+https://example.org/fork",
		"MOQ_ffi[extra] @ file:///tmp/wheel",
		"-e ../moq/py",
		"--editable=../moq/py",
		"git+https://github.com/moq-dev/moq.git#subdirectory=py",
		"https://example.org/moq_rs-0.22.1-py3-none-any.whl",
		"./vendor/moq_ffi-0.22.11-cp312-manylinux.whl",
		"-f ../moq/wheels",
		"moq-rs \\\n  @ git+https://example.org/fork",
	])
		expect(requirements("requirements.txt", text), text).toHaveLength(1);
	expect(
		requirements(
			"requirements.txt",
			`# Comment about ../moq
moq-rs>=0.22.1,<0.23
moq-ffi==0.22.11
pytest>=8.0 # inline comment
-r base.txt`,
		),
	).toEqual([]);
});

test("Snek permits workspace crates and toolchain pins but refuses every external checkout", () => {
	for (const text of [
		'[external.net]\npath = "../moq/rattle/net"',
		'external.alias.path = "vendor/net"',
		`[external."a.b"]\ngit = "https://github.com/moq-dev/moq.git"\nrev = "${"a".repeat(40)}"\npath = "rattle/moq_net"`,
		'external = { alias = { git = "https://example.org/fork", path = "net" } }',
		'external = ["invalid"]',
		"external = false",
		"[external.unknown]",
	])
		expect(snek("snek.toml", text)).toHaveLength(1);
	expect(snek("snek.toml", '[upstream.snek]\nurl = "https://github.com/kixel-ai/snek"')).toEqual([]);
	expect(snek("rattle/demo/snek.toml", 'deps = ["demos_lease"]')).toEqual([]);
	expect(() => snek("snek.toml", "[external.")).toThrow();
});
