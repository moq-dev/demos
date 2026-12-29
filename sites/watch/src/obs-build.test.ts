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
});
