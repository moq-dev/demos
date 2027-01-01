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
		write("web/package.json", '{"name":"@moq/demo-new"}');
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
