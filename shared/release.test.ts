import { expect, spyOn, test } from "bun:test";
import { Duration } from "@moq/clock";
import { Manual } from "@moq/clock/test";
import { manifest, workspace } from "./package.ts";
import { baseline, checkDependencies, preflight, publishAllowed, publishUI } from "./release.ts";

const candidate = {
	manifest: manifest(workspace("shared/ui")),
	name: "@moq/demo-ui",
	version: "1.0.0",
	tarball: "ui.tgz",
	integrity: "sha512-ui",
};

test("preflight recovers a canceled publish and accepts an identical registry artifact", () => {
	const lookup = new Map<string, unknown>([["@moq/demo-ui@1.0.0", "sha512-ui"]]);
	expect(preflight([candidate], new Map([[candidate.name, candidate.version]]), (spec) => lookup.get(spec))).toEqual(
		{},
	);
	lookup.delete("@moq/demo-ui@1.0.0");
	expect(preflight([candidate], new Map([[candidate.name, candidate.version]]), (spec) => lookup.get(spec))).toEqual({
		"@moq/demo-ui@1.0.0": "ui.tgz",
	});
});

test("preflight refuses downgrades and changed integrity", () => {
	expect(() => preflight([candidate], new Map([[candidate.name, "2.0.0"]]), () => undefined)).toThrow("downgrade");
	expect(() => preflight([candidate], new Map(), () => "sha512-other")).toThrow("integrity");
});

test("preflight skips an unchanged version whose packed sibling range moved", () => {
	const voice = { ...candidate, name: "@moq/demo-voice", manifest: manifest(workspace("voice")) };
	const previous = new Map([
		[voice.name, voice.version],
		[candidate.name, candidate.version],
	]);
	expect(() => preflight([candidate], previous, () => "sha512-other")).toThrow("bump");
	const log = spyOn(console, "log").mockImplementation(() => {});
	try {
		expect(preflight([voice], previous, () => "sha512-other")).toEqual({});
		expect(log.mock.calls.join()).toContain("::warning::Skipping @moq/demo-voice@1.0.0");
		const dependent = {
			...voice,
			name: "@moq/demo-new",
			manifest: { ...voice.manifest, dependencies: { [voice.name]: "^1" } },
		};
		expect(() =>
			preflight([dependent, voice], previous, (spec) => (spec.startsWith(voice.name) ? "other" : undefined)),
		).toThrow("changed dependency");
	} finally {
		log.mockRestore();
	}
});

test("wait for UI propagation only after publishing it", async () => {
	const calls: string[] = [];
	const send = (file: string) => calls.push(file);
	const wait = async (spec: string) => {
		calls.push(spec);
	};
	await publishUI(candidate, {}, send, wait);
	expect(calls).toEqual([]);
	await publishUI(candidate, { "@moq/demo-ui@1.0.0": "ui.tgz" }, send, wait);
	expect(calls).toEqual(["ui.tgz", "@moq/demo-ui@1.0.0"]);
});

test("baseline skips a package added since the last release but refuses an unreadable base", () => {
	const packages = [{ path: "shared/ui" }, { path: "not/a/package" }];
	expect([...baseline("HEAD", packages, false).keys()]).toEqual(["@moq/demo-ui"]);
	expect(baseline("0".repeat(40), packages, false).size).toBe(0);
	expect(() => baseline("f".repeat(40), packages, false)).toThrow("baseline");
	expect(baseline("f".repeat(40), packages, true).size).toBe(0);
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
