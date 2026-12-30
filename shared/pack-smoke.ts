/** Inspect npm's actual artifacts. --tarballs DIR never rebuilds or repacks a release. */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { cpSync, lstatSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { parseArgs } from "node:util";
import { devDependencies } from "../package.json";
import { checkWorker, lint, manifest, validate, workspace } from "./package.ts";

const repo = resolve(import.meta.dir, "..");
const packages = ["shared/ui", "boy/web", "voice", "fleet/web", "stage/web"];

function pack(dir: string) {
	for (const directory of packages) {
		const cwd = join(repo, directory);
		execFileSync("bun", ["run", "build:pkg"], { cwd, stdio: "inherit" });
		execFileSync(
			"npm",
			["pack", join(cwd, "pkg"), "--json", "--pack-destination", dir, "--offline", "--ignore-scripts"],
			{
				cwd: dir,
			},
		);
	}
}

async function inspect(dir: string) {
	const expected = new Map(
		packages.map((directory) => {
			const pkg = manifest(workspace(directory));
			return [pkg.name, pkg] as const;
		}),
	);
	const dependencies: Record<string, string> = {};
	for (const file of readdirSync(dir).filter((file) => file.endsWith(".tgz"))) {
		const path = join(dir, file);
		const tarball = await Bun.file(path).arrayBuffer();
		const files = new Map<string, string>();
		for (const [name, blob] of await new Bun.Archive(tarball).files()) {
			assert(name.startsWith("package/"), `Unexpected path ${name}`);
			files.set(name.slice("package/".length), await blob.text());
		}
		const pkg = JSON.parse(files.get("package.json") ?? "");
		const wanted = expected.get(pkg.name);
		assert(wanted, `Unexpected or duplicate package in ${file}`);
		assert.deepEqual(pkg, wanted, `Wrong manifest in ${file}`);
		expected.delete(pkg.name);
		validate(pkg, files);
		await lint({ pack: { tarball } });
		dependencies[pkg.name] = `file:${path}`;
		console.log(`Verified ${file}`);
	}
	assert.equal(expected.size, 0, `Missing tarballs: ${[...expected.keys()]}`);
	return dependencies;
}

function consumer(cwd: string, tarballs: Record<string, string>) {
	cpSync(join(import.meta.dir, "test/consumer"), cwd, { recursive: true });
	const write = (name: string, data: unknown) => writeFileSync(join(cwd, name), JSON.stringify(data, null, 2));
	const run = (cmd: string, ...args: string[]) => execFileSync(cmd, args, { cwd, stdio: "inherit" });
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
	run("npm", "install", "--no-audit", "--no-fund", "--ignore-scripts");
	const lock = JSON.parse(readFileSync(join(cwd, "package-lock.json"), "utf8"));
	const net = Object.keys(lock.packages).filter((path) => path.endsWith("node_modules/@moq/net"));
	assert.deepEqual(net, ["node_modules/@moq/net"]);
	for (const name of [...Object.keys(tarballs), "@moq/net"]) {
		const path = `node_modules/${name}`;
		assert(!lock.packages[path].link && lstatSync(join(cwd, path)).isDirectory(), `Linked ${name}`);
	}

	function typecheck(files: string[], lib: string[], types: string[] = []) {
		console.log(`Checking ${files[0]} under NodeNext`);
		write("tsconfig.json", {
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
		run("node_modules/.bin/tsc", "-p", "tsconfig.json");
	}
	// Also check internal declarations left behind by stripInternal, even when no export reaches them.
	const declarations = [...new Bun.Glob("node_modules/@moq/demo-*/src/**/*.d.ts").scanSync(cwd)];
	const browser = declarations.filter((path) => !path.endsWith("/vite-plugin-moq-assets.d.ts"));
	typecheck(["browser.ts", ...browser], ["DOM", "DOM.Iterable"]);
	typecheck(["vite.config.ts"], [], ["node"]);
	typecheck(["worker.ts"], ["WebWorker"]);

	run("node_modules/.bin/vite", "build");
	const assets = readdirSync(join(cwd, "dist/assets"));
	for (const file of [/^render-worklet\.js$/, /^capture-worklet\.js$/, /^capture-worker\.js$/, /\.wasm$/]) {
		assert(
			assets.some((asset) => file.test(asset)),
			`Missing ${file}`,
		);
	}
	run("bun", "build", "--target=browser", "main.ts", "--outdir=bundle");
	run("bun", "--conditions=browser", "run.ts");

	const args = [
		"deploy",
		"--dry-run",
		"--name=embed-consumer",
		"--compatibility-date=2026-01-01",
		"--outdir=worker-dist",
		"worker.ts",
	];
	if (Bun.which("wrangler")) run("wrangler", ...args);
	else run("nix", "develop", `${repo}#web`, "--command", "wrangler", ...args);
	const output = join(cwd, "worker-dist");
	const scripts = [...new Bun.Glob("**/*.{js,mjs}").scanSync(output)];
	assert(scripts.includes("worker.js"), "Wrangler did not bundle the Worker");
	for (const file of scripts) checkWorker(file, readFileSync(join(output, file), "utf8"));
	console.log("Consumer passed");
}

const { values } = parseArgs({
	options: { consumer: { type: "boolean" }, tarballs: { type: "string" } },
});
const temp = mkdtempSync(join(tmpdir(), "moq-pack-"));
try {
	if (!values.tarballs) pack(temp);
	const dependencies = await inspect(values.tarballs ? resolve(values.tarballs) : temp);
	if (values.consumer) consumer(join(temp, "consumer"), dependencies);
} finally {
	rmSync(temp, { recursive: true, force: true });
}
