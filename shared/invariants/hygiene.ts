import { existsSync, readFileSync } from "node:fs";
import { join, posix } from "node:path";
import { parseSync, Visitor } from "rolldown/utils";
import { git } from "./published.ts";

function inspectTest(file: string, text: string) {
	const { program, errors } = parseSync(file, text);
	if (errors.length) throw new Error(`${file}: ${errors[0].message}`);
	let isolated = false;
	let contract = false;
	const testDom = (source: unknown) => {
		if (typeof source === "string" && /(^|\/)test-dom(?:\.[jt]s)?$/.test(source)) isolated = true;
	};
	new Visitor({
		ImportDeclaration({ source }) {
			testDom(source.value);
		},
		ExportNamedDeclaration({ source }) {
			testDom(source?.value);
		},
		ExportAllDeclaration({ source }) {
			testDom(source.value);
		},
		ImportExpression({ source }) {
			if (source.type === "Literal") testDom(source.value);
		},
		Identifier({ name }) {
			if (name === "GlobalRegistrator") isolated = true;
		},
		MemberExpression({ object, property, computed }) {
			const key =
				property.type === "Literal"
					? property.value
					: !computed && property.type === "Identifier"
						? property.name
						: undefined;
			if (object.type === "Identifier" && object.name === "mock" && key === "module") isolated = true;
			if (
				key === "define" &&
				((object.type === "Identifier" && object.name === "customElements") ||
					(object.type === "MemberExpression" &&
						object.property.type === "Identifier" &&
						object.property.name === "customElements"))
			)
				isolated = true;
		},
		CallExpression({ callee, arguments: args }) {
			if (callee.type !== "Identifier") return;
			if (callee.name === "testEmbedContract") contract = true;
			if (callee.name === "require" && args[0]?.type === "Literal") testDom(args[0].value);
		},
	}).visit(program);
	return { isolated, contract };
}

/** Resolve chained `bun run <script>` invocations in `scripts.test` into leaf shell commands. */
function expandTestCommands(scripts: Record<string, string> | undefined): string[] {
	const commands: string[] = [];
	const visit = (script: string, seen: Set<string>) => {
		for (const part of script.split(/\s*(?:&&|\|\||;)\s*/)) {
			const trimmed = part.trim();
			if (!trimmed) continue;
			const run = /^bun\s+run\s+([\w:.-]+)(?:\s+(.*))?$/.exec(trimmed);
			if (run && scripts?.[run[1]] && !seen.has(run[1])) {
				const target = run[2] ? `${scripts[run[1]]} ${run[2]}` : scripts[run[1]];
				visit(target, new Set([...seen, run[1]]));
			} else {
				commands.push(trimmed);
			}
		}
	};
	if (typeof scripts?.test === "string") visit(scripts.test, new Set(["test"]));
	return commands;
}

/** Verify a workspace's `test` script runs `*.isolated.test.*` files with `--isolate` and excludes them from shared runs. */
function isolatesTests(scripts: Record<string, string> | undefined): boolean {
	const bunTests = expandTestCommands(scripts).filter((cmd) => /^bun\s+test(?:\s|$)/.test(cmd));
	if (!bunTests.length) return false;
	let coversIsolated = false;
	for (const cmd of bunTests) {
		const isolated = /(?:^|\s)--isolate(?:\s|$)/.test(cmd);
		if (isolated) {
			// Either runs all tests isolated (no positional filter) or explicitly selects `.isolated.test.`.
			const tokens = cmd
				.replace(/^bun\s+test\b/, "")
				.trim()
				.split(/\s+/)
				.filter(Boolean);
			const positionals = tokens.filter((token, i) => {
				if (token.startsWith("-")) return false;
				const prev = tokens[i - 1];
				return prev !== "--preload" && prev !== "--conditions" && prev !== "--path-ignore-patterns";
			});
			if (positionals.length === 0 || positionals.some((arg) => arg.includes("isolated.test"))) coversIsolated = true;
		} else {
			// Any shared `bun test` run must ignore `*.isolated.test.*` so isolated tests never execute in the shared runtime.
			if (!/--path-ignore-patterns(?:=|\s+)\S*isolated/.test(cmd)) return false;
		}
	}
	return coversIsolated;
}

export async function hygiene(root: string) {
	const files = new Set(
		(await git(root, "ls-files", "-z", "--cached", "--others", "--exclude-standard"))
			.split("\0")
			.filter((file) => file && existsSync(join(root, file))),
	);
	const read = (file: string) => readFileSync(join(root, file), "utf8");
	const found: string[] = [];
	for (const file of files) {
		if (posix.basename(file) === "AGENTS.md") {
			const sibling = posix.join(posix.dirname(file), "CLAUDE.md");
			if (!files.has(sibling) || !/^\s*@AGENTS\.md\s*$/m.test(read(sibling)))
				found.push(`${file}: add @AGENTS.md to ${sibling}`);
		}
		if (posix.basename(file) === "CLAUDE.md") {
			const sibling = posix.join(posix.dirname(file), "AGENTS.md");
			if (!files.has(sibling)) found.push(`${file}: orphan CLAUDE.md without sibling ${sibling}`);
		}
		// Nix builds one crate from every member's manifest without the other members' sources, so Cargo
		// cannot search for a target's file there.
		if (posix.basename(file) === "Cargo.toml") {
			const manifest = Bun.TOML.parse(read(file)) as Record<string, unknown>;
			for (const kind of ["bin", "example", "test", "bench"]) {
				for (const target of (manifest[kind] ?? []) as { name?: string; path?: string }[]) {
					if (!target.path) found.push(`${file}: add a path to [[${kind}]] ${target.name}`);
				}
			}
		}
		if (
			/\.test\.tsx?$/.test(file) &&
			!/\.isolated\.test\.tsx?$/.test(file) &&
			!/^hang\/app\/.*\.dom\.test\.tsx?$/.test(file) &&
			inspectTest(file, read(file)).isolated
		) {
			found.push(
				`${file}: shared Bun runtime would leak mocks or DOM globals. Use *.isolated.test.ts(x) or *.dom.test.ts(x) for Hang DOM tests.`,
			);
		}
	}
	for (const path of JSON.parse(read("package.json")).workspaces) {
		const pkgPath = posix.join(path, "package.json");
		const { name, scripts } = JSON.parse(read(pkgPath)) as { name: string; scripts?: Record<string, string> };
		const prefix = `${path}/`;
		const hasIsolated = [...files].some((file) => file.startsWith(prefix) && /\.isolated\.test\.[^/]+$/.test(file));
		if (hasIsolated && !isolatesTests(scripts))
			found.push(`${pkgPath}: workspace has *.isolated.test.* files; invoke --isolate on them in scripts.test`);
		if (!name.startsWith("@moq/demo-") || name === "@moq/demo-ui") continue;
		const file = posix.join(path, "src/contract.isolated.test.ts");
		if (!files.has(file) || !inspectTest(file, read(file)).contract)
			found.push(`${name}: call testEmbedContract in ${file}`);
	}
	return found;
}

if (import.meta.main) {
	const found = await hygiene(join(import.meta.dir, "../.."));
	for (const violation of found) console.error(violation);
	if (found.length) process.exit(1);
}
