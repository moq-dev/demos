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
		const { name } = JSON.parse(read(posix.join(path, "package.json")));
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
