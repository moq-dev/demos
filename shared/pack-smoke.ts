/** Inspect npm's actual artifacts. --tarballs DIR never rebuilds or repacks a release. */
import assert from "node:assert/strict";
import { cpSync, lstatSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { parseArgs } from "node:util";
import { devDependencies } from "../package.json";
import { checkWorker, discover, jobLimit, lint, manifest, pack, runBounded, validate, workspace } from "./package.ts";

const repo = resolve(import.meta.dir, "..");
const packages = discover();

async function runAsync(label: string, cwd: string, cmd: string, ...args: string[]) {
	const child = Bun.spawn([cmd, ...args], { cwd, stdin: "ignore", stdout: "pipe", stderr: "pipe" });
	const [stdout, stderr, code] = await Promise.all([
		new Response(child.stdout).text(),
		new Response(child.stderr).text(),
		child.exited,
	]);
	if (code !== 0) {
		const output = [stdout.trim(), stderr.trim()].filter(Boolean).join("\n");
		throw new Error(`[${label}] ${cmd} ${args.join(" ")} failed with exit code ${code}${output ? `\n${output}` : ""}`);
	}
	return stdout;
}

function assertMatchesStaged(pkgDir: string, rawEntries: Map<string, Buffer>, label: string) {
	const staged = new Set<string>();
	for (const file of new Bun.Glob("**/*").scanSync(pkgDir)) {
		const normalized = file.replace(/\\/g, "/");
		staged.add(normalized);
		const packed = rawEntries.get(normalized);
		assert(packed, `${label}: tarball is missing staged file ${normalized}`);
		assert(packed.equals(readFileSync(join(pkgDir, file))), `${label}: tarball bytes differ for ${normalized}`);
	}
	assert.equal(rawEntries.size, staged.size, `${label}: tarball file count differs from staged pkg/`);
}

async function inspect(dir: string, freshlyBuilt: boolean) {
	const expected = new Map(
		packages.map(({ path, pkg: source }) => {
			const pkg = manifest(source);
			return [pkg.name, { pkg, pkgDir: join(repo, path, "pkg") }] as const;
		}),
	);
	const files = readdirSync(dir)
		.filter((file) => file.endsWith(".tgz"))
		.sort();
	const verified = await runBounded(
		jobLimit(),
		files.map((file) => ({
			label: file,
			run: async () => {
				const path = join(dir, file);
				const tarball = await Bun.file(path).arrayBuffer();
				const entries = new Map<string, string>();
				const rawEntries = new Map<string, Buffer>();
				for (const [name, blob] of await new Bun.Archive(tarball).files()) {
					assert(name.startsWith("package/"), `Unexpected path ${name}`);
					const rel = name.slice("package/".length);
					const bytes = Buffer.from(await blob.arrayBuffer());
					rawEntries.set(rel, bytes);
					entries.set(rel, bytes.toString("utf8"));
				}
				const pkg = JSON.parse(entries.get("package.json") ?? "");
				const wanted = expected.get(pkg.name);
				assert(wanted, `Unexpected or duplicate package in ${file}`);
				assert.deepEqual(pkg, wanted.pkg, `Wrong manifest in ${file}`);
				validate(pkg, entries);
				if (freshlyBuilt) {
					// `build:pkg` just ran `publint` on `pkg/`; prove the tarball holds those exact bytes.
					assertMatchesStaged(wanted.pkgDir, rawEntries, file);
				} else {
					await lint({ pack: { tarball } });
				}
				console.log(`Verified ${file}`);
				return { file, path, pkg };
			},
		})),
	);

	const dependencies: Record<string, string> = {};
	const manifests = new Map<
		string,
		{ version: string; dependencies?: Record<string, string>; peerDependencies?: Record<string, string> }
	>();
	for (const { file, path, pkg } of verified) {
		assert(expected.delete(pkg.name), `Unexpected or duplicate package in ${file}`);
		manifests.set(pkg.name, pkg);
		dependencies[pkg.name] = `file:${path}`;
	}
	assert.equal(expected.size, 0, `Missing tarballs: ${[...expected.keys()]}`);
	// Verify every packed sibling dependency range is satisfied before consumer() applies overrides.
	for (const [name, pkg] of manifests) {
		for (const [dep, range] of [
			...Object.entries(pkg.dependencies ?? {}),
			...Object.entries(pkg.peerDependencies ?? {}),
		]) {
			const sibling = manifests.get(dep);
			if (!sibling) continue;
			assert(
				/^\^\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?(?:\+[0-9A-Za-z.-]+)?$/.test(range) &&
					Bun.semver.satisfies(sibling.version, range),
				`${name}@${pkg.version} requires ${dep}@${range}, which is not satisfied by packed ${dep}@${sibling.version}`,
			);
		}
	}
	return dependencies;
}

async function consumer(cwd: string, tarballs: Record<string, string>) {
	cpSync(join(import.meta.dir, "test/consumer"), cwd, { recursive: true });
	const write = (name: string, data: unknown) => writeFileSync(join(cwd, name), JSON.stringify(data, null, 2));
	const media = workspace("voice").dependencies;
	write("package.json", {
		name: "embed-consumer",
		private: true,
		type: "module",
		dependencies: {
			...tarballs,
			"@moq/net": devDependencies["@moq/net"],
			"@moq/watch": media["@moq/watch"],
			"@moq/publish": media["@moq/publish"],
			"@happy-dom/global-registrator": devDependencies["@happy-dom/global-registrator"],
			"@types/node": "^24",
			typescript: devDependencies.typescript,
			vite: devDependencies.vite,
		},
		overrides: { "@moq/demo-ui": tarballs["@moq/demo-ui"] },
	});
	await runAsync(
		"npm install",
		cwd,
		"npm",
		"install",
		"--no-audit",
		"--no-fund",
		"--ignore-scripts",
		"--prefer-offline",
	);
	const lock = JSON.parse(readFileSync(join(cwd, "package-lock.json"), "utf8"));
	const net = Object.keys(lock.packages).filter((path) => path.endsWith("node_modules/@moq/net"));
	assert.deepEqual(net, ["node_modules/@moq/net"]);
	for (const name of [...Object.keys(tarballs), "@moq/net"]) {
		const path = `node_modules/${name}`;
		assert(!lock.packages[path].link && lstatSync(join(cwd, path)).isDirectory(), `Linked ${name}`);
	}

	function typecheck(configName: string, files: string[], lib: string[], types: string[] = []) {
		write(configName, {
			compilerOptions: {
				strict: true,
				noEmit: true,
				skipLibCheck: false,
				module: "NodeNext",
				moduleResolution: "NodeNext",
				target: "ESNext",
				lib: ["ESNext", ...lib],
				types,
			},
			files,
		});
		return async () => {
			console.log(`Checking ${files[0]} under NodeNext`);
			await runAsync(`tsc ${files[0]}`, cwd, "node_modules/.bin/tsc", "-p", configName);
		};
	}

	// Also check internal declarations left behind by stripInternal, even when no export reaches them.
	const declarations = [...new Bun.Glob("node_modules/@moq/demo-*/**/*.d.ts").scanSync(cwd)].filter(
		(path) => !path.slice("node_modules/".length).includes("/node_modules/"),
	);
	const workerDecls = declarations.filter((path) => /\/worker\//.test(path));
	const viteDecls = declarations.filter((path) => path.endsWith("/vite-plugin-moq-assets.d.ts"));
	const browserDecls = declarations.filter(
		(path) => !/\/worker\//.test(path) && !path.endsWith("/vite-plugin-moq-assets.d.ts"),
	);
	assert(workerDecls.length > 0, "Expected packed worker declarations under node_modules/@moq/demo-*/worker/");

	const wranglerArgs = [
		"deploy",
		"--dry-run",
		"--name=embed-consumer",
		"--compatibility-date=2026-01-01",
		"--outdir=worker-dist",
		"worker.ts",
	];
	const wrangler = Bun.which("wrangler");

	await runBounded(jobLimit(), [
		{
			label: "tsc browser",
			run: typecheck("tsconfig.browser.json", ["browser.ts", ...browserDecls], ["DOM", "DOM.Iterable"]),
		},
		{ label: "tsc vite", run: typecheck("tsconfig.vite.json", ["vite.config.ts", ...viteDecls], [], ["node"]) },
		{ label: "tsc worker", run: typecheck("tsconfig.worker.json", ["worker.ts", ...workerDecls], ["WebWorker"]) },
		{
			label: "vite build",
			run: async () => {
				await runAsync("vite build", cwd, "node_modules/.bin/vite", "build");
				const assets = readdirSync(join(cwd, "dist/assets"));
				for (const file of [/^render-worklet\.js$/, /^capture-worklet\.js$/, /^capture-worker\.js$/, /\.wasm$/]) {
					assert(
						assets.some((asset) => file.test(asset)),
						`Missing ${file}`,
					);
				}
			},
		},
		{
			label: "bun build",
			run: async () => {
				await runAsync("bun build", cwd, "bun", "build", "--target=browser", "main.ts", "--outdir=bundle");
			},
		},
		{
			label: "bun run",
			run: async () => {
				await runAsync("bun run", cwd, "bun", "--conditions=browser", "run.ts");
			},
		},
		{
			label: "wrangler",
			run: async () => {
				if (wrangler) {
					await runAsync("wrangler", cwd, wrangler, ...wranglerArgs);
				} else {
					await runAsync("wrangler", cwd, "nix", "develop", `${repo}#web`, "--command", "wrangler", ...wranglerArgs);
				}
				const output = join(cwd, "worker-dist");
				const scripts = [...new Bun.Glob("**/*.{js,mjs}").scanSync(output)];
				assert(scripts.includes("worker.js"), "Wrangler did not bundle the Worker");
				for (const file of scripts) checkWorker(file, readFileSync(join(output, file), "utf8"));
			},
		},
	]);
	console.log("Consumer passed");
}

const { values } = parseArgs({
	options: { consumer: { type: "boolean" }, tarballs: { type: "string" } },
});
const temp = mkdtempSync(join(tmpdir(), "moq-pack-"));
try {
	const freshlyBuilt = !values.tarballs;
	if (freshlyBuilt) await pack(packages, temp);
	const dependencies = await inspect(values.tarballs ? resolve(values.tarballs) : temp, freshlyBuilt);
	if (values.consumer) await consumer(join(temp, "consumer"), dependencies);
} finally {
	rmSync(temp, { recursive: true, force: true });
}
