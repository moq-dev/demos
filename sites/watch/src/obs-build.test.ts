import { expect, test } from "bun:test";

test("OBS entrypoint stays external and free of the public watch UI", { timeout: 30_000 }, async () => {
	const html = await Bun.file(new URL("../obs.html", import.meta.url)).text();
	const source = await Bun.file(new URL("./obs.ts", import.meta.url)).text();
	const scripts = [...html.matchAll(/<script\b[^>]*>/gi)].map(([tag]) => tag);
	expect(scripts.length).toBe(1);
	expect(scripts[0]).toContain('src="/src/obs.ts"');
	expect(scripts[0]).not.toContain("> ");
	expect(source).not.toContain("@moq/watch/ui");
	expect(source).not.toContain("@moq/watch/element");

	const root = new URL("../..", import.meta.url).pathname;
	const { DEMOS_JOB_POOL: _pool, DEMOS_JOB_IN_SLOT: _slot, ...env } = process.env;
	const result = Bun.spawn(["bash", "build.sh", "staging"], {
		cwd: root,
		env: { ...env, JOBS: "1" },
		stdout: "ignore",
		stderr: "pipe",
	});
	expect(await result.exited).toBe(0);
	const builtPath = new URL("../dist/obs.html", import.meta.url);
	const built = await Bun.file(builtPath).text();
	const builtScripts = [...built.matchAll(/<script\b[^>]*>([\s\S]*?)<\/script>/gi)];
	expect(builtScripts.length).toBe(1);
	expect(builtScripts[0]?.[1]?.trim()).toBe("");
	expect(builtScripts[0]?.[0]).toContain('src="/assets/');
	expect(await Bun.file(new URL("../../pub/dist/obs.html", import.meta.url)).exists()).toBe(false);
});
