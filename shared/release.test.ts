import { expect, test } from "bun:test";
import { Duration } from "@moq/clock";
import { Manual } from "@moq/clock/test";
import { checkDependencies, preflight, publishAllowed } from "./release.ts";

const candidate = {
	name: "@moq/demo-ui",
	version: "1.0.0",
	tarball: "ui.tgz",
	integrity: "sha512-ui",
};

test("preflight recovers a canceled publish and accepts an identical registry artifact", () => {
	const lookup = new Map<string, unknown>([["@moq/demo-ui@1.0.0", "sha512-ui"]]);
	expect(
		preflight([candidate], new Map([[candidate.name, candidate.version]]), false, (spec) => lookup.get(spec)),
	).toEqual({});
	lookup.delete("@moq/demo-ui@1.0.0");
	expect(
		preflight([candidate], new Map([[candidate.name, candidate.version]]), false, (spec) => lookup.get(spec)),
	).toEqual({
		"@moq/demo-ui@1.0.0": "ui.tgz",
	});
});

test("preflight refuses downgrades and changed integrity", () => {
	expect(() => preflight([candidate], new Map([[candidate.name, "2.0.0"]]), true, () => undefined)).toThrow(
		"downgrade",
	);
	expect(() => preflight([candidate], new Map(), true, () => "sha512-other")).toThrow("integrity");
});

test("dependency propagation waits on the Manual clock before the second wave", async () => {
	const clock = new Manual();
	const installed = clock.install();
	try {
		let available = false;
		const pending = checkDependencies(["@moq/demo-ui@^1.0.0"], new Map(), false, () => available, [Duration.secs(5)]);
		await Promise.resolve();
		available = true;
		await clock.advance(Duration.secs(5));
		await pending;
	} finally {
		installed.close();
	}
});

test("publishing is denied for every event or ref except the protected release push", () => {
	expect(publishAllowed("pull_request", "refs/heads/release")).toBe(false);
	expect(publishAllowed("push", "refs/heads/main")).toBe(false);
	expect(publishAllowed("push", "refs/heads/release")).toBe(true);
});
