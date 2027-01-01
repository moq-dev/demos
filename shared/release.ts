import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { Duration, sleep } from "@moq/clock";
import { discover, pack } from "./package.ts";

// npm's metadata CDN can take five minutes to expose a newly published version.
// The propagation helper uses @moq/clock, so release tests can drive these waits
// with Manual instead of wall-clock timers.
export const DELAYS: Duration[] = [5, 10, 15, 30, 60, 120, 180].map((seconds) => Duration.secs(seconds));

export async function settle(
	missing: string[],
	found: (spec: string) => boolean,
	delays: Duration[] = DELAYS,
): Promise<string[]> {
	let pending = missing;
	for (const delay of delays) {
		if (pending.length === 0) break;
		console.log(`Waiting ${delay.asSecs()}s for npm to serve ${pending.join(", ")}...`);
		await sleep(delay);
		pending = pending.filter((spec) => !found(spec));
	}
	return pending;
}

type Candidate = ReturnType<typeof pack>[number];

const repo = resolve(import.meta.dir, "..");
const dryRun = process.argv.includes("--dry-run") || process.env.DRY_RUN !== "false";

/** Publishing is valid only for the protected release push. */
export function publishAllowed(event = process.env.GITHUB_EVENT_NAME, ref = process.env.GITHUB_REF) {
	return event === "push" && ref === "refs/heads/release";
}

/** Verify versions and recover any package omitted by a canceled release run. */
export function preflight(
	candidates: Omit<Candidate, "path">[],
	previous: Map<string, string>,
	lookup = (spec: string) => view(spec, "dist.integrity"),
) {
	const publish: Record<string, string> = {};
	const changed = new Set<string>();
	const siblings = (pkg: Candidate["manifest"]) =>
		Object.keys({ ...pkg.dependencies, ...pkg.peerDependencies }).filter((name) => name.startsWith("@moq/demo-"));
	for (const { name, version, tarball, integrity, manifest } of candidates) {
		const old = previous.get(name);
		if (old !== undefined && Bun.semver.order(version, old) < 0)
			throw new Error(`Refusing downgrade of ${name} from ${old} to ${version}`);

		const spec = `${name}@${version}`;
		const published = lookup(spec);
		if (published === undefined) {
			if (old === version) console.log(`Recovering unpublished ${spec}`);
			publish[spec] = tarball;
			continue;
		}
		if (typeof published !== "string" || !published) throw new Error(`Missing registry integrity for ${spec}`);
		// Bumping @moq/demo-ui rewrites the sibling range packed into unchanged dependents.
		if (old === version && published !== integrity) {
			if (!siblings(manifest).length) throw new Error(`Changed integrity for ${spec}: bump its version`);
			changed.add(name);
			console.log(`::warning::Skipping ${spec}: its contents differ from npm but its version was not bumped`);
			continue;
		}
		if (published !== integrity)
			throw new Error(`Cannot publish ${spec}: registry integrity ${published} differs from ${integrity}`);
		if (old !== version) console.log(`Already published identical ${spec}`);
	}
	for (const { name, version, manifest } of candidates) {
		if (!publish[`${name}@${version}`]) continue;
		for (const dependency of siblings(manifest)) {
			if (changed.has(dependency)) throw new Error(`Cannot publish ${name}: bump changed dependency ${dependency}`);
		}
	}
	return publish;
}

/** Versions at the previous release. A package added since then has none. */
export function baseline(base: string | undefined, packages: { path: string }[], dry = dryRun) {
	const previous = new Map<string, string>();
	if (!base || /^0+$/.test(base)) return previous;
	const git = (...args: string[]) =>
		execFileSync("git", args, { cwd: repo, encoding: "utf8", stdio: ["ignore", "pipe", "pipe"] });
	try {
		git("rev-parse", "--verify", `${base}^{commit}`);
	} catch (error) {
		if (dry) return previous;
		throw new Error(`Cannot read release baseline ${base}`, { cause: error });
	}
	for (const { path } of packages) {
		const file = `${path}/package.json`;
		if (!git("ls-tree", "--name-only", base, "--", file).trim()) continue;
		const pkg = JSON.parse(git("show", `${base}:${file}`)) as { name: string; version: string };
		previous.set(pkg.name, pkg.version);
	}
	return previous;
}

function view(spec: string, field: "version" | "dist.integrity"): unknown {
	try {
		const output = execFileSync("npm", ["view", spec, field, "--json", "--prefer-online"], {
			encoding: "utf8",
			stdio: ["ignore", "pipe", "pipe"],
		}).trim();
		return output ? JSON.parse(output) : undefined;
	} catch (error) {
		const command = error as { stdout?: string; stderr?: string };
		let code: string | undefined;
		try {
			code = JSON.parse(command.stdout ?? "").error?.code;
		} catch {
			// Preserve the original registry diagnostic below.
		}
		if (code !== "E404" && !/\bE404\b/.test(command.stderr ?? ""))
			throw new Error(`Cannot resolve ${spec}: ${command.stderr ?? error}`, { cause: error });
		return undefined;
	}
}

function registryHas(spec: string) {
	const version = view(spec, "version");
	return typeof version === "string" ? version.length > 0 : Array.isArray(version) && version.length > 0;
}

export async function waitForVersion(
	spec: string,
	expected: string,
	delays: Duration[] = DELAYS,
	found = (value: string) => view(value, "version") === expected,
) {
	const missing = await settle([spec], found, delays);
	if (missing.length)
		throw new Error(`npm did not serve ${spec} after ${delays.reduce((total, delay) => total + delay.asSecs(), 0)}s`);
}

function dependencySpecs(pkg: Candidate["manifest"]) {
	return [...Object.entries(pkg.dependencies), ...Object.entries(pkg.peerDependencies ?? {})]
		.filter(([name]) => name.startsWith("@moq/"))
		.map(([name, range]) => `${name}@${range}`);
}

/** Verify all @moq ranges, waiting only for real registry propagation. */
export async function checkDependencies(
	specs: string[],
	siblings: Map<string, string>,
	dry: boolean,
	found = registryHas,
	delays?: Parameters<typeof settle>[2],
) {
	let missing = [...new Set(specs)].filter((spec) => !found(spec));
	if (!dry && missing.length) missing = await settle(missing, found, delays);
	const unresolved = missing.filter((spec) => {
		const split = spec.lastIndexOf("@");
		const local = siblings.get(spec.slice(0, split));
		return !dry || !local || !Bun.semver.satisfies(local, spec.slice(split + 1));
	});
	if (unresolved.length) throw new Error(`Cannot publish: unresolved dependencies: ${unresolved.join(", ")}`);
}

function checkTarballs(directory: string) {
	execFileSync("just", ["check-pack-consumer", "--tarballs", directory], { cwd: repo, stdio: "inherit" });
}

function publishTarball(tarball: string) {
	execFileSync("npm", ["publish", tarball, "--access", "public", "--provenance"], { cwd: repo, stdio: "inherit" });
}

export async function publishUI(
	ui: Pick<Candidate, "name" | "version">,
	publish: Record<string, string>,
	send = publishTarball,
	wait = waitForVersion,
) {
	const spec = `${ui.name}@${ui.version}`;
	if (!publish[spec]) return;
	send(publish[spec]);
	await wait(spec, ui.version);
}

async function release() {
	if (!dryRun && !publishAllowed())
		throw new Error("Refusing to publish: only a push to refs/heads/release may publish");
	const packages = discover();
	const directory = mkdtempSync(join(tmpdir(), "moq-embed-release-"));
	try {
		const candidates = pack(packages, directory);
		const previous = baseline(process.env.RELEASE_BASE ?? "origin/release", packages);
		const publish = preflight(candidates, previous);

		// This gate consumes the exact tarballs that would be published.
		checkTarballs(directory);
		const siblings = new Map(candidates.map(({ name, version }) => [name, version]));
		const ui = candidates.find(({ name }) => name === "@moq/demo-ui");
		assert(ui, "Missing @moq/demo-ui");
		await checkDependencies(dependencySpecs(ui.manifest), siblings, dryRun);
		if (dryRun) {
			for (const candidate of candidates) await checkDependencies(dependencySpecs(candidate.manifest), siblings, true);
			console.log("Dry run complete. No npm publish was attempted.");
			return;
		}

		await publishUI(ui, publish);

		for (const candidate of candidates.filter(({ name }) => name !== "@moq/demo-ui")) {
			await checkDependencies(dependencySpecs(candidate.manifest), siblings, false);
			const tarball = publish[`${candidate.name}@${candidate.version}`];
			if (tarball) publishTarball(tarball);
		}
	} finally {
		rmSync(directory, { recursive: true, force: true });
	}
}

if (import.meta.main) await release();
