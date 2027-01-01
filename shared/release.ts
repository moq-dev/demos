import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { lstatSync, mkdtempSync, readdirSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, relative, resolve } from "node:path";
import { Duration, sleep } from "@moq/clock";
import { git } from "./invariants/published.ts";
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

const siblings = (pkg: Candidate["manifest"]) =>
	Object.keys({ ...pkg.dependencies, ...pkg.peerDependencies }).filter((name) => name.startsWith("@moq/demo-"));

/** Order packages so each follows the siblings it depends on. */
export function ordered<T extends Pick<Candidate, "name" | "manifest">>(candidates: T[]): T[] {
	const order = new Set<T>();
	const visit = (candidate: T, path: string[]) => {
		if (path.includes(candidate.name))
			throw new Error(`Circular release dependency: ${[...path, candidate.name].join(" -> ")}`);
		for (const name of siblings(candidate.manifest)) {
			const sibling = candidates.find((other) => other.name === name);
			if (sibling) visit(sibling, [...path, candidate.name]);
		}
		order.add(candidate);
	};
	for (const candidate of candidates) visit(candidate, []);
	return [...order];
}

/** Each packed file by path, with its mode, since npm's integrity covers both. */
type Files = Map<string, { mode: number; data: Buffer }>;

export function unpack(tarball: string): Files {
	const directory = mkdtempSync(join(tmpdir(), "moq-embed-unpack-"));
	try {
		execFileSync("tar", ["-xpzf", tarball, "-C", directory]);
		const files: Files = new Map();
		for (const entry of readdirSync(directory, { recursive: true, withFileTypes: true })) {
			if (entry.isDirectory()) continue;
			const path = join(entry.parentPath, entry.name);
			assert(entry.isFile(), `Unexpected ${relative(directory, path)} in ${tarball}`);
			files.set(relative(directory, path), { mode: lstatSync(path).mode, data: readFileSync(path) });
		}
		return files;
	} finally {
		rmSync(directory, { recursive: true, force: true });
	}
}

/** Download the published tarball and prove that it is the one `integrity` names. */
function download(spec: string, integrity: string): Files {
	const directory = mkdtempSync(join(tmpdir(), "moq-embed-published-"));
	try {
		const [result] = JSON.parse(
			execFileSync("npm", ["pack", spec, "--json", "--pack-destination", directory, "--ignore-scripts"], {
				cwd: directory,
				encoding: "utf8",
			}),
		) as [{ filename: string; integrity?: string }];
		assert.equal(result.integrity, integrity, `npm served a different ${spec}`);
		return unpack(join(directory, result.filename));
	} finally {
		rmSync(directory, { recursive: true, force: true });
	}
}

/**
 * Packing rewrites each `workspace:` range to `^version`, so bumping a sibling changes package.json alone.
 * Undo exactly that, and require every other byte of the manifest to match.
 */
function onlyRangesMoved(before: string, after: string, versions: Map<string, string>) {
	const old = JSON.parse(before) as Candidate["manifest"];
	const now = JSON.parse(after) as Candidate["manifest"];
	const text = () => `${JSON.stringify(old, null, 2)}\n`;
	if (text() !== before) return false;
	for (const kind of ["dependencies", "peerDependencies"] as const) {
		const ranges = old[kind] ?? {};
		for (const [name, range] of Object.entries(ranges)) {
			const packed = `^${versions.get(name)}`;
			if (name.startsWith("@moq/demo-") && /^\^[\w.+-]+$/.test(range) && now[kind]?.[name] === packed)
				ranges[name] = packed;
		}
	}
	return text() === after;
}

/** What differs from npm beyond moved sibling ranges. Anything listed needs a version bump. */
export function changes(before: Files, after: Files, versions: Map<string, string>): string[] {
	const moved = [...new Set([...before.keys(), ...after.keys()])].sort().filter((file) => {
		const [old, now] = [before.get(file), after.get(file)];
		return !old || !now || old.mode !== now.mode || !old.data.equals(now.data);
	});
	// The bytes of the archive itself changed, which no sibling bump explains.
	if (!moved.length) return ["tarball metadata"];
	return moved.filter((file) => {
		const [old, now] = [before.get(file), after.get(file)];
		if (file !== "package/package.json" || !old || !now || old.mode !== now.mode) return true;
		return !onlyRangesMoved(old.data.toString(), now.data.toString(), versions);
	});
}

/** Verify versions and recover any package omitted by a canceled release run. */
export function preflight(
	candidates: Omit<Candidate, "path">[],
	previous: Map<string, string>,
	lookup = (spec: string) => view(spec, "dist.integrity"),
	published = download,
) {
	const publish: Record<string, string> = {};
	const versions = new Map(candidates.map(({ name, version }) => [name, version]));
	const skipped = new Set<string>();
	const stale: string[] = [];
	for (const { name, version, tarball, integrity } of candidates) {
		const old = previous.get(name);
		if (old !== undefined && Bun.semver.order(version, old) < 0)
			throw new Error(`Refusing downgrade of ${name} from ${old} to ${version}`);

		const spec = `${name}@${version}`;
		const registry = lookup(spec);
		if (registry === undefined) {
			console.log(old === version ? `Recovering unpublished ${spec}` : `Will publish ${spec}`);
			publish[spec] = tarball;
			continue;
		}
		if (typeof registry !== "string" || !registry) throw new Error(`Missing registry integrity for ${spec}`);
		if (registry === integrity) {
			console.log(`Already published identical ${spec}`);
			continue;
		}
		if (old !== version)
			throw new Error(`Cannot publish ${spec}: registry integrity ${registry} differs from ${integrity}`);
		const changed = changes(published(spec, registry), unpack(tarball), versions);
		if (changed.length) {
			stale.push(`${spec} changed since it was published: ${changed.join(", ")}`);
			continue;
		}
		skipped.add(name);
		console.log(`::warning::Skipping ${spec}: only its sibling ranges moved since it was published`);
	}
	// Report every package at once, so one run shows all the bumps a release needs.
	if (stale.length) throw new Error(`Bump the version of each changed package:\n${stale.join("\n")}`);
	for (const { name, version, manifest } of candidates) {
		if (!publish[`${name}@${version}`]) continue;
		for (const dependency of siblings(manifest)) {
			if (skipped.has(dependency)) throw new Error(`Cannot publish ${name}: bump changed dependency ${dependency}`);
		}
	}
	return publish;
}

/** Versions at the previous release. A package added since then has none. */
export async function baseline(base: string | undefined, packages: { path: string }[], dry = dryRun) {
	const previous = new Map<string, string>();
	if (!base || /^0+$/.test(base)) return previous;
	try {
		await git(repo, "rev-parse", "--quiet", "--verify", `${base}^{commit}`);
	} catch (error) {
		if (dry) return previous;
		throw new Error(`Cannot read release baseline ${base}`, { cause: error });
	}
	for (const { path } of packages) {
		const file = `${path}/package.json`;
		if (!(await git(repo, "ls-tree", "--name-only", base, "--", file)).trim()) continue;
		const pkg = JSON.parse(await git(repo, "show", `${base}:${file}`)) as { name: string; version: string };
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

/** Publish in dependency order. Checking each package's ranges waits for npm to serve the siblings before it. */
export async function publishAll(
	candidates: Omit<Candidate, "path" | "tarball" | "integrity">[],
	publish: Record<string, string>,
	dry: boolean,
	send = publishTarball,
	found = registryHas,
	delays?: Duration[],
) {
	const versions = new Map(candidates.map(({ name, version }) => [name, version]));
	for (const { name, version, manifest } of ordered(candidates)) {
		await checkDependencies(dependencySpecs(manifest), versions, dry, found, delays);
		const tarball = publish[`${name}@${version}`];
		if (tarball && !dry) send(tarball);
	}
}

async function release() {
	if (!dryRun && !publishAllowed())
		throw new Error("Refusing to publish: only a push to refs/heads/release may publish");
	const packages = discover();
	const directory = mkdtempSync(join(tmpdir(), "moq-embed-release-"));
	try {
		const candidates = pack(packages, directory);
		const previous = await baseline(process.env.RELEASE_BASE ?? "origin/release", packages);
		const publish = preflight(candidates, previous);

		// This gate consumes the exact tarballs that would be published.
		checkTarballs(directory);
		await publishAll(candidates, publish, dryRun);
		if (dryRun) console.log("Dry run complete. No npm publish was attempted.");
	} finally {
		rmSync(directory, { recursive: true, force: true });
	}
}

if (import.meta.main) await release();
