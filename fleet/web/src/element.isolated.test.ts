import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";

test("fleet embed follows idle, lending, and theme rules", () => {
	const embed = readFileSync(join(import.meta.dir, "../../../shared/ui/EMBED.md"), "utf8");
	expect(embed).toContain("<moq-fleet>");
	expect(embed).toContain("paused");
	expect(embed).toContain("Lend");
	expect(embed).toContain("--color-bg");
	const css = readFileSync(join(import.meta.dir, "style.css"), "utf8");
	expect(css).not.toMatch(/--color-(?:bg|surface|ink)/);
});
