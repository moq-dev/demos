import { expect, test } from "bun:test";

test("OBS entrypoint stays external and free of the public watch UI", async () => {
	const html = await Bun.file(new URL("../obs.html", import.meta.url)).text();
	const source = await Bun.file(new URL("./obs.ts", import.meta.url)).text();
	const scripts = [...html.matchAll(/<script\b[^>]*>/gi)].map(([tag]) => tag);
	expect(scripts.length).toBe(1);
	expect(scripts[0]).toContain('src="/src/obs.ts"');
	expect(scripts[0]).not.toContain("> ");
	expect(source).not.toContain("@moq/watch/ui");
	expect(source).not.toContain("@moq/watch/element");

	const builtPath = new URL("../dist/obs.html", import.meta.url);
	if (!(await Bun.file(builtPath).exists())) {
		const result = Bun.spawn(["bun", "x", "vite", "build"], {
			cwd: new URL("..", import.meta.url).pathname,
			stdout: "ignore",
			stderr: "pipe",
		});
		expect(await result.exited).toBe(0);
	}
	const built = await Bun.file(builtPath).text();
	const builtScripts = [...built.matchAll(/<script\b[^>]*>/gi)].map(([tag]) => tag);
	expect(builtScripts.length).toBe(1);
	expect(builtScripts[0]).not.toContain("> ");
	expect(builtScripts[0]).toContain("/assets/");
	expect(await Bun.file(new URL("../../pub/dist/obs.html", import.meta.url)).exists()).toBe(false);
});
