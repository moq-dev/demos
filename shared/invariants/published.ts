/**
 * Every demo consumes published `moq-dev/moq` releases. Refuse the ways a checkout can replace them:
 * a submodule, a local dependency path, or an import of a package's unexported files.
 *
 * Run as a script to check this repository. Exits 1 and lists each violation.
 *
 * @module
 */

import { existsSync } from "node:fs";
import { join, posix } from "node:path";

type Table = Record<string, unknown>;

const table = (value: unknown): Table =>
	value && typeof value === "object" && !Array.isArray(value) ? (value as Table) : {};

/** Whether a path or URL names a moq checkout, or anything inside one. */
function inMoq(location: string): boolean {
	return location.split(/[/\\:]/).some((part) => /^moq(\.git)?$/i.test(part));
}

/** Resolve `target` from the manifest `file`, relative to the repository root. */
function locate(file: string, target: string): string {
	return posix.isAbsolute(target) ? target : posix.join(posix.dirname(file), target);
}

/** Whether a local dependency is one of our own packages rather than a checkout beside or inside the repository. */
function ours(location: string): boolean {
	return !/^(\.\.(\/|$)|\/|~|[a-z]:)/i.test(location) && !inMoq(location);
}

/** Submodules that point at moq, and gitlinks `.gitmodules` does not explain. `staged` is `git ls-files --stage`. */
export function submodules(gitmodules: string, staged: string): string[] {
	const found: string[] = [];
	const known = new Set<string>();
	for (const section of gitmodules.split(/^\s*\[submodule\b/im).slice(1)) {
		const read = (key: string) =>
			new RegExp(`^\\s*${key}\\s*=\\s*"?(.*?)"?\\s*$`, "im").exec(section)?.[1].replace(/\/+$/, "") ?? "";
		const path = read("path");
		known.add(path);
		if (inMoq(path) || inMoq(read("url"))) found.push(`.gitmodules: submodule "${path}" points to moq`);
	}
	for (const [, path] of staged.matchAll(/^160000 \S+ \d\t(.+)$/gm)) {
		if (inMoq(path)) found.push(`${path}: gitlink points to moq`);
		else if (!known.has(path)) found.push(`${path}: gitlink has no .gitmodules entry, so its source is unknown`);
	}
	return found;
}

const NPM_TABLES = ["dependencies", "devDependencies", "peerDependencies", "optionalDependencies"];
const NPM_OVERRIDES = ["overrides", "resolutions"];

/** Local moq dependencies and workspaces of a `package.json`. */
export function npm(file: string, text: string): string[] {
	const manifest = table(JSON.parse(text));
	const found: string[] = [];
	if (typeof manifest.name === "string" && /^@moq\/(?!demo-)/.test(manifest.name))
		found.push(`${file}: "${manifest.name}" is a private copy of a published package`);

	const upstream = (name: string) => /@moq\/(?!demo-)/.test(name);
	for (const name of Object.keys(table(manifest.patchedDependencies))) {
		if (upstream(name)) found.push(`${file}: patchedDependencies replaces "${name}"`);
	}
	const spec = (where: string, name: string, value: string) => {
		value = value.trim();
		const remote = /^(?:git(?:\+[^:]+)?|git@[^:]+|github|gitlab|bitbucket|https?|ssh):|^[\w.-]+\/[\w.-]+(?:#|$)/i.test(
			value,
		);
		if (remote && (upstream(name) || inMoq(value.split("#")[0]))) {
			found.push(`${file}: ${where} "${name}" uses "${value}" instead of a published release`);
			return;
		}
		const local =
			/^(?:file:|link:|portal:)(?:\/\/)?(.*)$/.exec(value)?.[1] ?? (/^(\.|\/|~\/)/.test(value) ? value : null);
		// Only a demo may be a workspace: every other @moq package comes from npm.
		const copied = value.startsWith("workspace:") && upstream(name);
		if (copied || (local !== null && (upstream(name) || !ours(locate(file, local)))))
			found.push(`${file}: ${where} "${name}" uses the local "${value}" instead of a published release`);
	};
	const walk = (where: string, entries: Table, parent = "") => {
		for (const [name, value] of Object.entries(entries)) {
			if (typeof value === "string") spec(where, name === "." ? parent : name, value);
			else walk(where, table(value), name);
		}
	};
	for (const where of [...NPM_TABLES, ...NPM_OVERRIDES]) walk(where, table(manifest[where]));

	const { workspaces } = manifest;
	const members = Array.isArray(workspaces) ? workspaces : table(workspaces).packages;
	for (const member of Array.isArray(members) ? members : []) {
		if (typeof member === "string" && !ours(locate(file, member)))
			found.push(`${file}: workspace "${member}" is outside this repository or a moq checkout`);
	}
	return found;
}

// Match both the name and the directory so a vendored crate cannot claim an exemption.
const localCrates = new Map([
	["moq-boy", "boy/rs"],
	["moq-stage-godot", "stage/godot/rs"],
	["moq-fleet-worker", "fleet/worker"],
	["moq-demos-common", "shared/rs"],
]);
const vendored = (name: string, path: string) =>
	/^(?:moq(?:-|$)|libmoq$|hang(?:-|$)|kio$|web-transport(?:-|$)|qmux$)/.test(name) && localCrates.get(name) !== path;

/** Local moq dependencies of a `Cargo.toml` or Cargo config. */
export function cargo(file: string, text: string): string[] {
	const manifest = table(Bun.TOML.parse(text));
	const found: string[] = [];

	const crate = table(manifest.package).name;
	if (typeof crate === "string" && vendored(crate, posix.dirname(file)))
		found.push(`${file}: vendored crate "${crate}"`);
	if (Array.isArray(manifest.paths) && manifest.paths.length)
		found.push(`${file}: Cargo paths can override published crates`);

	const check = (where: string, entries: unknown, override = false) => {
		for (const [name, value] of Object.entries(table(entries))) {
			const { path, git, package: alias } = table(value);
			const dep = typeof alias === "string" ? alias : name;
			if (typeof git === "string" && (vendored(dep, "") || inMoq(git)))
				found.push(`${file}: [${where}] "${name}" uses git "${git}"`);
			// A path in [patch] replaces a registry crate, wherever it is.
			if (typeof path === "string" && (override || !ours(locate(file, path)) || vendored(dep, locate(file, path))))
				found.push(`${file}: [${where}] "${name}" uses the local "${path}" instead of a published release`);
		}
	};
	const dependencies = (prefix: string, scope: Table) => {
		// Cargo still reads the underscore spellings in older editions.
		for (const kind of [
			"dependencies",
			"dev-dependencies",
			"build-dependencies",
			"dev_dependencies",
			"build_dependencies",
		])
			check(prefix + kind, scope[kind]);
	};
	dependencies("", manifest);
	dependencies("workspace.", table(manifest.workspace));
	for (const [target, scope] of Object.entries(table(manifest.target))) dependencies(`target.${target}.`, table(scope));
	for (const [source, entries] of Object.entries(table(manifest.patch))) check(`patch.${source}`, entries, true);
	check("replace", manifest.replace, true);
	return found;
}

/** Snek externals are source checkouts. Until there is a published format,
 * no external is approved, even under an alias or at a pinned revision. */
export function snek(file: string, text: string): string[] {
	const manifest = table(Bun.TOML.parse(text));
	if (!Object.hasOwn(manifest, "external")) return [];
	const external = manifest.external;
	if (!external || typeof external !== "object" || Array.isArray(external))
		return [`${file}: invalid [external] table`];
	return Object.keys(external).map((name) => `${file}: [external.${name}] is not a published dependency`);
}

/** PEP 508 direct references and source overrides can bypass the PyPI release. */
export function python(file: string, text: string): string[] {
	const manifest = table(Bun.TOML.parse(text));
	const found: string[] = [];
	const moq = /^moq(?:[-_.]+(?:rs|ffi))?(?=\s|\[|@|[<>=!~;]|$)/i;
	const inspect = (value: unknown) => {
		if (typeof value === "string") {
			const requirement = value.split(";")[0].trim();
			if (moq.test(requirement) && requirement.includes("@"))
				found.push(`${file}: non-PyPI dependency "${requirement}"`);
		} else if (Array.isArray(value)) {
			for (const entry of value) inspect(entry);
		} else {
			for (const [name, entry] of Object.entries(table(value))) {
				if (moq.test(name) && (typeof entry === "object" || (typeof entry === "string" && /[:/@]/.test(entry))))
					found.push(`${file}: source override for "${name}"`);
				else inspect(entry);
			}
		}
	};
	const project = table(manifest.project);
	const tool = table(manifest.tool);
	for (const section of [
		project.dependencies,
		...Object.values(table(project["optional-dependencies"])),
		...Object.values(table(manifest["dependency-groups"])),
		table(manifest["build-system"]).requires,
		tool.uv,
		tool.poetry,
	])
		inspect(section);
	return found;
}

/** Requirements files (`requirements*.txt`) must also use published PyPI packages. */
export function requirements(file: string, text: string): string[] {
	const found: string[] = [];
	const moqName = /^moq(?:[-_.]+(?:rs|ffi))?(?=\s|\[|@|[<>=!~;]|$)/i;
	const moqRef = /(?:^|[^a-z0-9])moq(?:[-_.]+(?:rs|ffi))?(?:[^a-z0-9]|$)/i;
	const rawLines = text.split(/\r?\n/);
	let logical = "";
	let startLine = 1;
	const flush = () => {
		const line = logical
			.replace(/^\s*#.*$/, "")
			.replace(/\s+#.*$/, "")
			.trim();
		logical = "";
		if (!line) return;
		const findLinks = /^(?:-f|--find-links)(?:\s+|=)(.+)$/.exec(line);
		if (findLinks) {
			const target = findLinks[1].trim();
			if (inMoq(target) || !ours(locate(file, target)))
				found.push(`${file}:${startLine}: non-PyPI find-links "${line}"`);
			return;
		}
		const editable = /^(?:-e|--editable)(?:\s+|=)(.+)$/.exec(line);
		const spec = (editable ? editable[1] : line).split(";")[0].trim();
		if (!spec || spec.startsWith("-")) return;
		if (moqName.test(spec) && spec.includes("@")) {
			found.push(`${file}:${startLine}: non-PyPI dependency "${line}"`);
			return;
		}
		const direct =
			Boolean(editable) ||
			/^(?:(?:git|hg|svn|bzr)\+|https?:|file:|\/|\.\.?\/|~\/)/i.test(spec) ||
			/\.(?:whl|tar\.gz|tgz|zip)(?:[#?].*)?$/i.test(spec);
		if (direct && (inMoq(spec.split("#")[0]) || moqRef.test(spec)))
			found.push(`${file}:${startLine}: non-PyPI dependency "${line}"`);
	};
	for (const [index, raw] of rawLines.entries()) {
		if (!logical) startLine = index + 1;
		if (raw.endsWith("\\")) {
			logical += raw.slice(0, -1);
		} else {
			logical += raw;
			flush();
		}
	}
	if (logical) flush();
	return found;
}

/** Quoted paths into a published package's `src` or `dist`, which its `exports` do not offer. */
export function imports(file: string, text: string): string[] {
	const found: string[] = [];
	for (const [index, line] of text.split("\n").entries()) {
		for (const [, path] of line.matchAll(/["'`]([^"'`\s]*@moq\/[\w.-]+\/(?:src|dist)(?:\/[^"'`\s]*)?)["'`]/g))
			found.push(`${file}:${index + 1}: imports "${path}", which the package does not export`);
	}
	return found;
}

/** Run git in `root`. A hook exports its own repository's location, which would override `-C`. */
export async function git(root: string, ...args: string[]): Promise<string> {
	const run = async (command: string[], env: NodeJS.ProcessEnv) => {
		const child = Bun.spawn(["git", ...command], { env, stdout: "pipe", stderr: "inherit" });
		const output = await new Response(child.stdout).text();
		if ((await child.exited) !== 0) throw new Error(`git ${command.join(" ")} failed`);
		return output;
	};
	const local = new Set((await run(["rev-parse", "--local-env-vars"], process.env)).trim().split("\n"));
	const env = Object.fromEntries(Object.entries(process.env).filter(([name]) => !local.has(name)));
	return run(["-C", root, ...args], env);
}

/** Every violation in the repository at `root`, reading tracked and new files as they are on disk. */
export async function check(root: string): Promise<string[]> {
	const [staged, listed] = await Promise.all([
		git(root, "-c", "core.quotePath=false", "ls-files", "--stage"),
		git(root, "ls-files", "-z", "--cached", "--others", "--exclude-standard"),
	]);
	const modules = Bun.file(join(root, ".gitmodules"));
	const found = submodules((await modules.exists()) ? await modules.text() : "", staged);
	for (const file of new Set(listed.split("\0"))) {
		const rule =
			posix.basename(file) === "snek.toml"
				? snek
				: /(^|\/)package\.json$/.test(file)
					? npm
					: /(^|\/)(Cargo\.toml|\.cargo\/config(\.toml)?)$/.test(file)
						? cargo
						: /(^|\/)pyproject\.toml$/.test(file)
							? python
							: /(^|\/)requirements[^/]*\.txt$/.test(file)
								? requirements
								: /\.([cm]?[jt]sx?|css|html)$/.test(file)
									? imports
									: undefined;
		// A file deleted but not yet staged is still listed.
		if (rule && existsSync(join(root, file))) found.push(...rule(file, await Bun.file(join(root, file)).text()));
	}
	return found;
}

if (import.meta.main) {
	const found = await check(join(import.meta.dir, "../.."));
	for (const violation of found) console.error(violation);
	if (found.length) {
		console.error("Use published moq packages, and add missing public APIs upstream in moq-dev/moq.");
		process.exit(1);
	}
}
