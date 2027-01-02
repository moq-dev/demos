import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { lstatSync, mkdtempSync, readdirSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, relative, resolve } from "node:path";
import { Duration, sleep, timeoutSignal } from "@moq/clock";
import { git } from "./invariants/published.ts";
import { discover, pack } from "./package.ts";

// npm's metadata CDN can take five minutes to expose a newly published version.
// The propagation helper uses @moq/clock, so release tests can drive these waits
// with Manual instead of wall-clock timers.
export const DELAYS: Duration[] = [5, 10, 15, 30, 60, 120, 180].map((seconds) => Duration.secs(seconds));

export async function settle(
	missing: string[],
	found: (spec: string) => boolean | Promise<boolean>,
	delays: Duration[] = DELAYS,
): Promise<string[]> {
	let pending = missing;
	for (const [index, delay] of delays.entries()) {
		if (pending.length === 0) break;
		console.log(`Waiting ${delay.asSecs()}s for npm to serve ${pending.join(", ")}...`);
		await sleep(delay);
		const last = index === delays.length - 1;
		const results = await Promise.allSettled(pending.map((spec) => found(spec)));
		const next: string[] = [];
		for (const [i, result] of results.entries()) {
			if (result.status === "fulfilled") {
				if (!result.value) next.push(pending[i]);
				continue;
			}
			if (last) throw result.reason;
			console.log(`::warning::Transient registry check failure for ${pending[i]}: ${result.reason}`);
			next.push(pending[i]);
		}
		pending = next;
	}
	return pending;
}

type Candidate = Awaited<ReturnType<typeof pack>>[number];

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
 * Packing rewrites each `workspace:` range to `^version`, so a semver-compatible sibling bump changes
 * package.json alone while the published range still satisfies the new sibling version.
 * Undo only semver-compatible sibling range updates, and require every other byte of the manifest to match.
 */
const CARET_SEMVER = /^\^\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?(?:\+[0-9A-Za-z.-]+)?$/;

function onlyRangesMoved(before: string, after: string, versions: Map<string, string>) {
	const old = JSON.parse(before) as Candidate["manifest"];
	const now = JSON.parse(after) as Candidate["manifest"];
	const text = () => `${JSON.stringify(old, null, 2)}\n`;
	if (text() !== before) return false;
	for (const kind of ["dependencies", "peerDependencies"] as const) {
		const ranges = old[kind] ?? {};
		for (const [name, range] of Object.entries(ranges)) {
			const version = versions.get(name);
			const packed = version ? `^${version}` : undefined;
			if (
				version &&
				packed &&
				name.startsWith("@moq/demo-") &&
				CARET_SEMVER.test(range) &&
				now[kind]?.[name] === packed &&
				Bun.semver.satisfies(version, range)
			)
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
export async function preflight(
	candidates: Omit<Candidate, "path">[],
	previous: Map<string, string>,
	lookup: (spec: string) => unknown | Promise<unknown> = (spec) => view(spec, "dist.integrity"),
	published = download,
) {
	for (const { name, version } of candidates) {
		const old = previous.get(name);
		if (old !== undefined && Bun.semver.order(version, old) < 0)
			throw new Error(`Refusing downgrade of ${name} from ${old} to ${version}`);
	}

	const registries = await Promise.all(candidates.map(({ name, version }) => lookup(`${name}@${version}`)));
	const publish: Record<string, string> = {};
	const versions = new Map(candidates.map(({ name, version }) => [name, version]));
	const skipped = new Set<string>();
	const stale: string[] = [];
	for (const [index, { name, version, tarball, integrity }] of candidates.entries()) {
		const old = previous.get(name);
		const spec = `${name}@${version}`;
		const registry = registries[index];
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
export async function baseline(base: string | undefined, packages: { path: string }[], dry = dryRun, root = repo) {
	const previous = new Map<string, string>();
	if (!base || /^0+$/.test(base)) return previous;
	try {
		await git(root, "rev-parse", "--quiet", "--verify", `${base}^{commit}`);
	} catch (error) {
		const hint =
			dry && base === "origin/release"
				? '; run "git fetch origin release" first (or set RELEASE_BASE="" for an initial release)'
				: "";
		throw new Error(`Cannot read release baseline ${base}${hint}`, { cause: error });
	}
	for (const { path } of packages) {
		const file = `${path}/package.json`;
		if (!(await git(root, "ls-tree", "--name-only", base, "--", file)).trim()) continue;
		const pkg = JSON.parse(await git(root, "show", `${base}:${file}`)) as { name: string; version: string };
		previous.set(pkg.name, pkg.version);
	}
	return previous;
}

interface Packument {
	"dist-tags"?: Record<string, string>;
	versions?: Record<string, { version?: string; dist?: { integrity?: string } }>;
}

export type RegistryFetch = (input: string | URL | Request, init?: RequestInit) => Promise<Response>;

export const RETRY_DELAYS: Duration[] = [1, 2].map((seconds) => Duration.secs(seconds));
const REGISTRY_TIMEOUT = Duration.secs(30);
const retryableStatus = (status: number) => status === 408 || status === 429 || status >= 500;
const SEMVER_COMPARATOR =
	/^(?:[~^=]|>=?|<=?)?v?(?:\d+(?:\.(?:\d+|[*xX]))*(?:-[0-9A-Za-z.-]+)?(?:\+[0-9A-Za-z.-]+)?|[*xX])$/;

/**
 * Whether `selector` is a semver range rather than a dist-tag.
 * Bun.semver.satisfies treats unparseable strings like "nonexistent" as "*",
 * so reject non-range selectors before matching versions.
 */
function isSemverRange(selector: string): boolean {
	const trimmed = selector.trim();
	if (!trimmed) return false;
	return trimmed.split("||").every((branch) => {
		const normalized = branch.trim().replace(/([<>]=?|[=~^])\s+/g, "$1");
		const tokens = normalized.split(/\s+/).filter(Boolean);
		if (!tokens.length) return false;
		if (tokens.length === 3 && tokens[1] === "-")
			return SEMVER_COMPARATOR.test(tokens[0]) && SEMVER_COMPARATOR.test(tokens[2]);
		return tokens.every((token) => SEMVER_COMPARATOR.test(token));
	});
}

function parseSpec(spec: string): { name: string; selector: string } {
	const at = spec.lastIndexOf("@");
	if (at <= 0) return { name: spec, selector: "latest" };
	return { name: spec.slice(0, at), selector: spec.slice(at + 1) || "latest" };
}

function registryBase(): string {
	return (process.env.npm_config_registry || process.env.NPM_CONFIG_REGISTRY || "https://registry.npmjs.org").replace(
		/\/+$/,
		"",
	);
}

async function fetchPackument(
	name: string,
	fetcher: RegistryFetch = fetch,
	retryDelays: Duration[] = RETRY_DELAYS,
): Promise<Packument | undefined> {
	const url = `${registryBase()}/${encodeURIComponent(name)}`;
	for (let attempt = 0; ; attempt++) {
		const done = new AbortController();
		let response: Response;
		try {
			response = await fetcher(url, {
				headers: {
					Accept: "application/vnd.npm.install-v1+json",
					"Cache-Control": "no-cache",
				},
				signal: timeoutSignal(REGISTRY_TIMEOUT, { signal: done.signal, ref: false }),
			});
		} catch (error) {
			done.abort();
			if (attempt < retryDelays.length) {
				await sleep(retryDelays[attempt]);
				continue;
			}
			throw error;
		}
		try {
			if (response.status === 404) return undefined;
			if (!response.ok) {
				const body = await response.text().catch(() => "");
				const error = new Error(
					`HTTP ${response.status} ${response.statusText}${body ? `: ${body.slice(0, 200)}` : ""}`,
				);
				if (retryableStatus(response.status) && attempt < retryDelays.length) {
					await sleep(retryDelays[attempt]);
					continue;
				}
				throw error;
			}
			const data = (await response.json()) as unknown;
			if (!data || typeof data !== "object" || Array.isArray(data))
				throw new Error(`Invalid registry metadata for ${name}`);
			return data as Packument;
		} finally {
			done.abort();
		}
	}
}

export async function view(
	spec: string,
	field: "version" | "dist.integrity",
	fetcher: RegistryFetch = fetch,
	retryDelays: Duration[] = RETRY_DELAYS,
): Promise<unknown> {
	const { name, selector } = parseSpec(spec);
	let packument: Packument | undefined;
	try {
		packument = await fetchPackument(name, fetcher, retryDelays);
	} catch (error) {
		throw new Error(`Cannot resolve ${spec}: ${error instanceof Error ? error.message : String(error)}`, {
			cause: error,
		});
	}
	if (!packument) return undefined;
	const versions = packument.versions && typeof packument.versions === "object" ? packument.versions : {};
	const distTags = packument["dist-tags"] && typeof packument["dist-tags"] === "object" ? packument["dist-tags"] : {};

	let matched: string[];
	if (Object.hasOwn(distTags, selector)) {
		const tagged = distTags[selector];
		matched = typeof tagged === "string" && Object.hasOwn(versions, tagged) ? [tagged] : [];
	} else if (Object.hasOwn(versions, selector)) {
		matched = [selector];
	} else if (isSemverRange(selector)) {
		matched = Object.keys(versions).filter((version) => Bun.semver.satisfies(version, selector));
	} else {
		matched = [];
	}

	if (!matched.length) return undefined;
	if (field === "version") return matched.length === 1 ? matched[0] : matched;
	if (matched.length === 1) return versions[matched[0]]?.dist?.integrity ?? "";
	return matched.map((version) => versions[version]?.dist?.integrity);
}

async function registryHas(spec: string, fetcher: RegistryFetch = fetch) {
	const version = await view(spec, "version", fetcher);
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
	found: (spec: string) => boolean | Promise<boolean> = registryHas,
	delays?: Parameters<typeof settle>[2],
) {
	const unique = [...new Set(specs)];
	const checks = await Promise.all(unique.map((spec) => found(spec)));
	let missing = unique.filter((_, i) => !checks[i]);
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
	found: (spec: string) => boolean | Promise<boolean> = registryHas,
	delays?: Duration[],
) {
	const versions = new Map(candidates.map(({ name, version }) => [name, version]));
	const pending = ordered(candidates).filter(({ name, version }) => Boolean(publish[`${name}@${version}`]));
	if (dry) {
		const seen = new Map<string, Promise<boolean>>();
		const cached = (spec: string) => {
			let pendingCheck = seen.get(spec);
			if (!pendingCheck) {
				pendingCheck = Promise.resolve(found(spec));
				seen.set(spec, pendingCheck);
			}
			return pendingCheck;
		};
		await Promise.all(
			pending.map(({ manifest }) => checkDependencies(dependencySpecs(manifest), versions, true, cached, delays)),
		);
		return;
	}
	for (const { name, version, manifest } of pending) {
		const tarball = publish[`${name}@${version}`];
		await checkDependencies(dependencySpecs(manifest), versions, false, found, delays);
		send(tarball);
	}
}

async function release() {
	if (!dryRun && !publishAllowed())
		throw new Error("Refusing to publish: only a push to refs/heads/release may publish");
	const packages = discover();
	const directory = mkdtempSync(join(tmpdir(), "moq-embed-release-"));
	try {
		const candidates = await pack(packages, directory);
		const previous = await baseline(process.env.RELEASE_BASE ?? "origin/release", packages);
		const publish = await preflight(candidates, previous);

		// This gate consumes the exact tarballs that would be published.
		checkTarballs(directory);
		await publishAll(candidates, publish, dryRun);
		if (dryRun) console.log("Dry run complete. No npm publish was attempted.");
	} finally {
		rmSync(directory, { recursive: true, force: true });
	}
}

if (import.meta.main) await release();
