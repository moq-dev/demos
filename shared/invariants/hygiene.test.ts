import { expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { hygiene } from "./hygiene.ts";
import { git } from "./published.ts";

test("new files need scoped guide imports, isolated global tests, and real embed contract calls", async () => {
	const root = mkdtempSync(join(tmpdir(), "hygiene-"));
	const write = (file: string, text: string) => writeFileSync(join(root, file), text);
	try {
		await git(root, "init", "--quiet");
		mkdirSync(join(root, "web/src"), { recursive: true });
		mkdirSync(join(root, "ui"));
		write("package.json", '{"workspaces":["web","ui"]}');
		write(
			"web/package.json",
			JSON.stringify({
				name: "@moq/demo-new",
				scripts: {
					test: "bun test --path-ignore-patterns='**/*.isolated.test.*' && bun test --isolate .isolated.test.",
				},
			}),
		);
		write("ui/package.json", '{"name":"@moq/demo-ui"}');
		write("web/AGENTS.md", "test");
		expect(await hygiene(root)).toHaveLength(2);
		write("web/CLAUDE.md", "missing import");
		write("web/src/contract.isolated.test.ts", "// testEmbedContract();");
		expect(await hygiene(root)).toHaveLength(2);
		write("web/CLAUDE.md", "@AGENTS.md\n");
		write("web/src/contract.isolated.test.ts", "testEmbedContract({});");
		write("ok.test.ts", '// mock.module()\nconst msg="customElements.define";');
		const leaks = [
			'mock.module("x", fn);',
			'import "./test-dom.ts";',
			'await import("./test-dom");',
			"GlobalRegistrator.register();",
			'customElements.define("x",ctor);',
			'window.customElements.define("x",ctor);',
		];
		mkdirSync(join(root, "hang/app"), { recursive: true });
		write("hang/app/ok.dom.test.tsx", leaks.join("\n"));
		write("ok.isolated.test.ts", leaks.join("\n"));
		expect(await hygiene(root)).toEqual([]);
		for (const [i, code] of leaks.entries()) write(`bad${i}.test.${i % 2 ? "ts" : "tsx"}`, code);
		write("web/src/leak.dom.test.ts", leaks[0]);
		const failed = await hygiene(root);
		expect(failed).toHaveLength(leaks.length + 1);
		for (const error of failed) expect(error).toContain(".isolated.test.ts");
	} finally {
		rmSync(root, { recursive: true });
	}
});

test("Cargo targets need an explicit path, which a build without that member's sources cannot infer", async () => {
	const root = mkdtempSync(join(tmpdir(), "hygiene-"));
	try {
		await git(root, "init", "--quiet");
		writeFileSync(join(root, "package.json"), '{"workspaces":[]}');
		const manifest = (path: string) =>
			["bin", "example", "test", "bench"].map((kind) => `[[${kind}]]\nname = "${kind}-target"\n${path}`).join("\n");
		writeFileSync(join(root, "Cargo.toml"), manifest('path = "src/target.rs"\n'));
		expect(await hygiene(root)).toEqual([]);
		writeFileSync(join(root, "Cargo.toml"), manifest(""));
		expect(await hygiene(root)).toEqual([
			"Cargo.toml: add a path to [[bin]] bin-target",
			"Cargo.toml: add a path to [[example]] example-target",
			"Cargo.toml: add a path to [[test]] test-target",
			"Cargo.toml: add a path to [[bench]] bench-target",
		]);
	} finally {
		rmSync(root, { recursive: true });
	}
});

test("orphan CLAUDE.md files and workspaces with unisolated *.isolated.test.* scripts are refused", async () => {
	const root = mkdtempSync(join(tmpdir(), "hygiene-"));
	const write = (file: string, text: string) => writeFileSync(join(root, file), text);
	try {
		await git(root, "init", "--quiet");
		mkdirSync(join(root, "pkg/src"), { recursive: true });
		mkdirSync(join(root, "orphan"));
		write("package.json", '{"workspaces":["pkg"]}');
		write("pkg/src/a.isolated.test.ts", "export {};");
		write("orphan/CLAUDE.md", "@AGENTS.md\n");

		// Missing test script + orphan CLAUDE.md.
		write("pkg/package.json", '{"name":"pkg"}');
		const initial = await hygiene(root);
		expect(initial).toEqual(
			expect.arrayContaining([
				expect.stringContaining("orphan/CLAUDE.md: orphan CLAUDE.md"),
				expect.stringContaining("pkg/package.json: workspace has *.isolated.test.*"),
			]),
		);

		write("orphan/AGENTS.md", "rules\n");
		// Various broken test scripts: plain bun test, ignoring without running isolated, running shared without ignore,
		// or forwarding a non-isolated filter (like `.dom.test.`) to an isolated helper while omitting `.isolated.test.`.
		for (const scripts of [
			{ test: "bun test" },
			{ test: "bun test --path-ignore-patterns='**/*.isolated.test.*'" },
			{ test: "bun test && bun test --isolate .isolated.test." },
			{
				test: "bun run test:unit && bun run test:app .dom.test.",
				"test:unit": "bun test --path-ignore-patterns='**/*.{dom,isolated}.test.*' src",
				"test:app": "bun test --isolate --conditions=browser --preload ./test/setup.ts",
			},
		]) {
			write("pkg/package.json", JSON.stringify({ name: "pkg", scripts }));
			expect(await hygiene(root), JSON.stringify(scripts)).toHaveLength(1);
		}

		// Valid forms: all-isolated, split ignore + isolated, chained sub-scripts, and repeated sub-script calls.
		for (const scripts of [
			{ test: "bun test --only-failures --isolate" },
			{ test: "bun test --path-ignore-patterns='**/*.isolated.test.*' && bun test --isolate .isolated.test." },
			{
				test: "bun run test:unit && bun run test:isolated",
				"test:unit": "bun test --path-ignore-patterns='**/*.{dom,isolated}.test.*' src",
				"test:isolated": "bun test --isolate .isolated.test.",
			},
			{
				test: "bun run test:unit && bun run test:app .dom.test. && bun run test:app .isolated.test.",
				"test:unit": "bun test --path-ignore-patterns='**/*.{dom,isolated}.test.*' src",
				"test:app": "bun test --isolate --conditions=browser --preload ./test/setup.ts",
			},
		]) {
			write("pkg/package.json", JSON.stringify({ name: "pkg", scripts }));
			expect(await hygiene(root), JSON.stringify(scripts)).toEqual([]);
		}
	} finally {
		rmSync(root, { recursive: true });
	}
});
