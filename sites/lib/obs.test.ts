import { expect, test } from "bun:test";
import { isObs } from "./obs";

for (const [query, expected] of [
	["?obs=1", true],
	["?obs", true],
	["?obs=  TRUE ", true],
	["?obs=0", false],
	["?obs=false", false],
	["", false],
] as const) {
	test(`OBS predicate ${query || "without query"}`, () => {
		expect(isObs(new URL(`https://moq.watch/${query}`))).toBe(expected);
	});
}
