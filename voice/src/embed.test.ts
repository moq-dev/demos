import { expect, test } from "bun:test";
import pkg from "../package.json";

test("the embed entry is headless: it loads without a DOM and registers nothing", async () => {
	expect(Object.keys(pkg.exports)).toEqual([".", "./element", "./embed", "./cat", "./lib", "./worker"]);
	expect(typeof HTMLElement).toBe("undefined");
	const embed = await import("@moq/demo-voice/embed");
	const lib = await import("@moq/demo-voice/lib");
	expect(Object.keys(embed).sort()).toEqual(["CallLog", "Timeline", "align", ...Object.keys(lib)].sort());
});
