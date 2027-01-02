import { afterAll, expect, spyOn, test } from "bun:test";
import { execFileSync } from "node:child_process";
import { chmodSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { Duration } from "@moq/clock";
import { Manual } from "@moq/clock/test";
import { manifest, workspace } from "./package.ts";
import {
	baseline,
	checkDependencies,
	ordered,
	preflight,
	publishAll,
	publishAllowed,
	type RegistryFetch,
	settle,
	unpack,
	view,
} from "./release.ts";

const candidate = {
	manifest: manifest(workspace("shared/ui")),
	name: "@moq/demo-ui",
	version: "1.0.0",
	tarball: "ui.tgz",
	integrity: "sha512-ui",
};

test("preflight recovers a canceled publish and accepts an identical registry artifact", async () => {
	const lookup = new Map<string, unknown>([["@moq/demo-ui@1.0.0", "sha512-ui"]]);
	expect(
		await preflight([candidate], new Map([[candidate.name, candidate.version]]), (spec) => lookup.get(spec)),
	).toEqual({});
	lookup.delete("@moq/demo-ui@1.0.0");
	expect(
		await preflight([candidate], new Map([[candidate.name, candidate.version]]), (spec) => lookup.get(spec)),
	).toEqual({
		"@moq/demo-ui@1.0.0": "ui.tgz",
	});
});

test("preflight refuses downgrades and changed integrity", async () => {
	await expect(preflight([candidate], new Map([[candidate.name, "2.0.0"]]), () => undefined)).rejects.toThrow(
		"downgrade",
	);
	await expect(preflight([candidate], new Map(), () => "sha512-other")).rejects.toThrow("integrity");
});

const scratch = mkdtempSync(join(tmpdir(), "release-test-"));
const log = spyOn(console, "log").mockImplementation(() => {});
afterAll(() => {
	log.mockRestore();
	rmSync(scratch, { recursive: true });
});
let packed = 0;

type Contents = Record<string, string>;
function tarball(files: Contents, mode = 0o644) {
	const directory = join(scratch, `${packed++}`);
	for (const [file, text] of Object.entries(files)) {
		const path = join(directory, "package", file);
		mkdirSync(dirname(path), { recursive: true });
		writeFileSync(path, text);
		chmodSync(path, mode);
	}
	execFileSync("tar", ["-czf", `${directory}.tgz`, "-C", directory, "package"]);
	return `${directory}.tgz`;
}

const json = (value: unknown) => `${JSON.stringify(value, null, 2)}\n`;
const voice = { ...candidate, name: "@moq/demo-voice", manifest: manifest(workspace("voice")) };
const unbumped = new Map([[voice.name, voice.version]]);
// The UI went from 0.9.0 to 1.0.0, so packing Voice rewrites its range.
const ranges = (ui: string) => ({ "@moq/demo-ui": ui, "@moq/net": "^0.22.3" });
const contents = (ui: string, extra = {}): Contents => ({
	"package.json": json({ name: voice.name, version: voice.version, dependencies: ranges(ui), ...extra }),
	"src/element.js": "export const old = 1;",
});
const registry = (spec: string) => (spec.startsWith(candidate.name) ? candidate.integrity : "sha512-published");

/** Preflight an unbumped Voice whose npm tarball holds `before` and whose new one holds `after`. */
function release(before: string, after: string) {
	return preflight([candidate, { ...voice, integrity: "sha512-packed", tarball: after }], unbumped, registry, () =>
		unpack(before),
	);
}

test("preflight skips an unbumped package only when its sibling ranges alone moved", async () => {
	const before = tarball(contents("^0.9.0"));
	log.mockClear();
	expect(await release(before, tarball(contents("^1.0.0")))).toEqual({});
	expect(log.mock.calls.join()).toContain("::warning::Skipping @moq/demo-voice@1.0.0");

	const moved = contents("^1.0.0");
	const refused: [why: string, file: string, after: string][] = [
		["a hidden source change", "src/element.js", tarball({ ...moved, "src/element.js": "export const now = 2;" })],
		["a source change alone", "src/element.js", tarball({ ...contents("^0.9.0"), "src/element.js": "1;" })],
		["a new file", "src/new.js", tarball({ ...moved, "src/new.js": "" })],
		["a removed file", "src/element.js", tarball({ "package.json": moved["package.json"] })],
		["new modes", "src/element.js", tarball(moved, 0o755)],
		["another field", "package.json", tarball(contents("^1.0.0", { sideEffects: false }))],
		[
			"another range",
			"package.json",
			tarball(contents("^1.0.0", { dependencies: { ...ranges("^1.0.0"), "@moq/net": "^0.23.0" } })),
		],
		[
			"a new sibling",
			"package.json",
			tarball(contents("^1.0.0", { dependencies: { ...ranges("^1.0.0"), "@moq/demo-boy": "^1.0.0" } })),
		],
		["a dropped sibling", "package.json", tarball(contents("^1.0.0", { dependencies: { "@moq/net": "^0.22.3" } }))],
		["a handwritten sibling range", "package.json", tarball(contents(">=0.9.0"))],
		["a range for no sibling version", "package.json", tarball(contents("^2.0.0"))],
		["nothing but the archive", "tarball metadata", tarball(contents("^0.9.0"))],
	];
	for (const [why, file, after] of refused) {
		await expect(release(before, after), why).rejects.toThrow("Bump the version");
		await expect(release(before, after), why).rejects.toThrow(file);
	}
	// Parsing would hide a change of formatting.
	const compact = JSON.stringify(JSON.parse(contents("^0.9.0")["package.json"]));
	await expect(release(tarball({ ...moved, "package.json": compact }), tarball(moved))).rejects.toThrow("package.json");
	// The published range was handwritten, so becoming `workspace:` was a source change.
	await expect(release(tarball(contents(">=0.9.0")), tarball(moved))).rejects.toThrow("package.json");
});

test("preflight names every package that needs a bump", async () => {
	const before = tarball({ "src/index.js": "1;" });
	const after = tarball({ "src/index.js": "2;" });
	const stale = [candidate, voice].map((pkg) => ({ ...pkg, tarball: after }));
	const previous = new Map(stale.map(({ name, version }) => [name, version]));
	const run = () =>
		preflight(
			stale,
			previous,
			() => "sha512-published",
			() => unpack(before),
		);
	await expect(run()).rejects.toThrow("@moq/demo-ui@1.0.0 changed since it was published: package/src/index.js");
	await expect(run()).rejects.toThrow("@moq/demo-voice@1.0.0 changed since it was published: package/src/index.js");
});

test("preflight refuses a new package that depends on a skipped one", async () => {
	const skipped = { ...voice, integrity: "sha512-packed", tarball: tarball(contents("^1.0.0")) };
	const dependent = {
		...voice,
		name: "@moq/demo-new",
		manifest: { ...voice.manifest, dependencies: { [voice.name]: "^1.0.0" } },
	};
	const before = tarball(contents("^0.9.0"));
	await expect(
		preflight(
			[dependent, skipped, candidate],
			unbumped,
			(spec) => (spec.startsWith(dependent.name) ? undefined : registry(spec)),
			() => unpack(before),
		),
	).rejects.toThrow("changed dependency");
});

/** A package whose siblings are named by `peers` and `deps`. */
const node = (name: string, deps: string[] = [], peers: string[] = []) => {
	const pin = (names: string[]) => Object.fromEntries(names.map((name) => [`@moq/demo-${name}`, "^1.0.0"]));
	return {
		name: `@moq/demo-${name}`,
		version: "1.0.0",
		manifest: { ...voice.manifest, dependencies: pin(deps), peerDependencies: pin(peers) },
	};
};
const permutations = <T>(items: T[]): T[][] =>
	items.length < 2
		? [items]
		: items.flatMap((item, i) => permutations(items.toSpliced(i, 1)).map((rest) => [item, ...rest]));

test("siblings publish before their dependents, whatever the workspace order", async () => {
	const graph = [node("a"), node("b", ["a"]), node("c", [], ["b"]), node("d", ["a", "c"]), node("e")];
	const publish = Object.fromEntries(graph.map(({ name }) => [`${name}@1.0.0`, name]));
	for (const shuffled of permutations(graph)) {
		const sent: string[] = [];
		// npm serves a range only once that package was sent, so a wrong order fails to resolve.
		await publishAll(
			shuffled,
			publish,
			false,
			(file) => sent.push(file),
			(spec) => sent.includes(spec.slice(0, spec.lastIndexOf("@"))),
			[],
		);
		expect(sent.toSorted()).toEqual(graph.map(({ name }) => name));
	}
	expect(() => ordered([node("a", ["b"]), node("b", ["a"])])).toThrow("Circular");
});

test("a dry run checks every range but publishes nothing", async () => {
	const sent: string[] = [];
	const run = (found: boolean, deps: string[]) =>
		publishAll(
			[node("b", deps), node("a")],
			{ "@moq/demo-a@1.0.0": "a", "@moq/demo-b@1.0.0": "b" },
			true,
			(file) => sent.push(file),
			() => found,
		);
	await run(false, ["a"]);
	await expect(run(false, ["missing"])).rejects.toThrow("unresolved");
	expect(sent).toEqual([]);
});

test("baseline skips a package added since the last release but refuses an unreadable base", async () => {
	const packages = [{ path: "shared/ui" }, { path: "not/a/package" }];
	expect([...(await baseline("HEAD", packages, false)).keys()]).toEqual(["@moq/demo-ui"]);
	expect((await baseline("0".repeat(40), packages, false)).size).toBe(0);
	await expect(baseline("f".repeat(40), packages, false)).rejects.toThrow("baseline");
	expect((await baseline("f".repeat(40), packages, true)).size).toBe(0);
});

test("baseline reads this repository inside a hook, which exports its own", async () => {
	const outer = process.env.GIT_DIR;
	process.env.GIT_DIR = join(scratch, "missing.git");
	try {
		expect((await baseline("HEAD", [{ path: "shared/ui" }], false)).size).toBe(1);
	} finally {
		if (outer === undefined) delete process.env.GIT_DIR;
		else process.env.GIT_DIR = outer;
	}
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

test("view resolves versions, ranges, dist-tags, integrity, and registry errors over HTTP", async () => {
	const seen: { url: string; headers: Headers }[] = [];
	const packument = {
		"dist-tags": { latest: "0.2.1", next: "0.3.0-rc.1" },
		versions: {
			"0.1.0": { version: "0.1.0", dist: { integrity: "sha512-010" } },
			"0.2.0": { version: "0.2.0", dist: { integrity: "sha512-020" } },
			"0.2.1": { version: "0.2.1", dist: { integrity: "sha512-021" } },
			"0.2.2-alpha.0": { version: "0.2.2-alpha.0", dist: { integrity: "sha512-alpha" } },
			"0.3.0-rc.1": { version: "0.3.0-rc.1", dist: {} },
		},
	};
	const mockFetch: RegistryFetch = async (input, init) => {
		const url = String(input);
		seen.push({ url, headers: new Headers(init?.headers) });
		if (url.endsWith("/%40moq%2Fdemo-ui")) return Response.json(packument);
		if (url.endsWith("/%40moq%2Fmissing")) return new Response("Not Found", { status: 404 });
		if (url.endsWith("/%40moq%2Fbroken")) return new Response("Gateway Timeout", { status: 504 });
		return new Response("Not Found", { status: 404 });
	};

	expect(await view("@moq/demo-ui@0.2.0", "dist.integrity", mockFetch)).toBe("sha512-020");
	expect(seen[0]?.url).toBe("https://registry.npmjs.org/%40moq%2Fdemo-ui");
	expect(seen[0]?.headers.get("accept")).toBe("application/vnd.npm.install-v1+json");
	expect(seen[0]?.headers.get("cache-control")).toBe("no-cache");

	// Exact version missing dist.integrity returns "" (not undefined) so preflight fails closed.
	expect(await view("@moq/demo-ui@0.3.0-rc.1", "dist.integrity", mockFetch)).toBe("");
	await expect(
		preflight([{ ...candidate, version: "0.3.0-rc.1" }], new Map(), (spec) => view(spec, "dist.integrity", mockFetch)),
	).rejects.toThrow("Missing registry integrity");

	// Unpublished version or package returns undefined.
	expect(await view("@moq/demo-ui@9.9.9", "dist.integrity", mockFetch)).toBeUndefined();
	expect(await view("@moq/missing@1.0.0", "dist.integrity", mockFetch)).toBeUndefined();

	// Dist-tags and bare package names resolve through dist-tags, while unknown tags return undefined.
	expect(await view("@moq/demo-ui@latest", "version", mockFetch)).toBe("0.2.1");
	expect(await view("@moq/demo-ui", "version", mockFetch)).toBe("0.2.1");
	expect(await view("@moq/demo-ui@next", "version", mockFetch)).toBe("0.3.0-rc.1");
	expect(await view("@moq/demo-ui@nonexistent-tag", "version", mockFetch)).toBeUndefined();

	// Semver ranges match stable versions and exclude prereleases.
	expect(await view("@moq/demo-ui@^0.2.0", "version", mockFetch)).toEqual(["0.2.0", "0.2.1"]);
	expect(await view("@moq/demo-ui@>= 0.1.0 < 0.2.0", "version", mockFetch)).toBe("0.1.0");
	expect(await view("@moq/demo-ui@^1.0.0", "version", mockFetch)).toBeUndefined();

	// Non-404 HTTP errors fail closed.
	await expect(view("@moq/broken@1.0.0", "version", mockFetch, [])).rejects.toThrow("Cannot resolve @moq/broken@1.0.0");
});

test("view retries transient registry errors on the Manual clock and fails immediately on non-retryable 4xx", async () => {
	const clock = new Manual();
	const installed = clock.install();
	try {
		let attempts = 0;
		const flaky: RegistryFetch = async () => {
			attempts++;
			if (attempts === 1) throw new Error("ECONNRESET");
			if (attempts === 2) return new Response("Service Unavailable", { status: 503 });
			return Response.json({
				versions: { "1.0.0": { version: "1.0.0", dist: { integrity: "sha512-ok" } } },
			});
		};
		const integrity = await clock.drive(view("@moq/demo-ui@1.0.0", "dist.integrity", flaky));
		expect(integrity).toBe("sha512-ok");
		expect(attempts).toBe(3);

		// Persistent 504 exhausts retries and rejects.
		let persistentAttempts = 0;
		let persistentError: unknown;
		try {
			await clock.drive(
				view("@moq/demo-ui@1.0.0", "version", async () => {
					persistentAttempts++;
					return new Response("Gateway Timeout", { status: 504 });
				}),
			);
		} catch (error) {
			persistentError = error;
		}
		expect(String(persistentError)).toContain("Cannot resolve @moq/demo-ui@1.0.0");
		expect(persistentAttempts).toBe(3);

		// Non-retryable 403 fails on the first attempt without waiting.
		let deniedAttempts = 0;
		let deniedError: unknown;
		try {
			await clock.drive(
				view("@moq/demo-ui@1.0.0", "version", async () => {
					deniedAttempts++;
					return new Response("Forbidden", { status: 403 });
				}),
			);
		} catch (error) {
			deniedError = error;
		}
		expect(String(deniedError)).toContain("HTTP 403");
		expect(deniedAttempts).toBe(1);
	} finally {
		installed.close();
	}
});

test("settle tolerates transient lookup failures before the final delay and rethrows on the final wave", async () => {
	const clock = new Manual();
	const installed = clock.install();
	try {
		let wave = 0;
		const remaining = await clock.drive(
			settle(["@moq/demo-ui@^1.0.0"], async () => {
				wave++;
				if (wave === 1) throw new Error("Cannot resolve @moq/demo-ui@^1.0.0: HTTP 503");
				return true;
			}, [Duration.secs(5), Duration.secs(10)]),
		);
		expect(remaining).toEqual([]);
		expect(wave).toBe(2);

		// A failure on the final wave still propagates its error instead of silently returning missing.
		let failingError: unknown;
		try {
			await clock.drive(
				settle(["@moq/demo-ui@^1.0.0"], async () => {
					throw new Error("Cannot resolve @moq/demo-ui@^1.0.0: HTTP 503");
				}, [Duration.secs(5)]),
			);
		} catch (error) {
			failingError = error;
		}
		expect(String(failingError)).toContain("HTTP 503");
	} finally {
		installed.close();
	}
});

test("preflight and checkDependencies issue registry lookups concurrently", async () => {
	// A barrier that only opens once all expected lookups are simultaneously in flight.
	const barrier = (count: number) => {
		let arrived = 0;
		let release!: () => void;
		const gate = new Promise<void>((resolve) => {
			release = resolve;
		});
		return async () => {
			if (++arrived === count) release();
			await gate;
		};
	};

	const preflightGate = barrier(2);
	const publish = await preflight([candidate, voice], new Map(), async () => {
		await preflightGate();
		return undefined;
	});
	expect(Object.keys(publish).sort()).toEqual(["@moq/demo-ui@1.0.0", "@moq/demo-voice@1.0.0"]);

	const depsGate = barrier(3);
	await checkDependencies(["@moq/a@^1.0.0", "@moq/b@^1.0.0", "@moq/c@^1.0.0"], new Map(), false, async () => {
		await depsGate();
		return true;
	});

	// Dry-run publishAll checks shared specs once and runs packages concurrently.
	const seen: string[] = [];
	await publishAll(
		[node("a"), node("b", ["a"]), node("c", ["a"])],
		{},
		true,
		() => {},
		async (spec) => {
			seen.push(spec);
			return true;
		},
	);
	expect(seen).toEqual(["@moq/demo-a@^1.0.0"]);
});
