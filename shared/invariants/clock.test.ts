import { expect, test } from "bun:test";
import { copyFileSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";

const root = join(import.meta.dir, "../..");
const raw = [
	"Date.now();",
	"performance.now();",
	"setTimeout(() => {}, 1);",
	"setInterval(() => {}, 1);",
	"clearTimeout(1);",
	"clearInterval(1);",
	"window.setInterval(() => {}, 1);",
	"globalThis.performance.now();",
	"AbortSignal.timeout(1);",
	"globalThis.AbortSignal.timeout(1);",
	"global.clearInterval(1);",
	"global['setTimeout'](fn);",
	"Bun.sleep(1);",
	"globalThis.Bun.sleep(1);",
	"Bun.sleepSync(1);",
	"Bun.nanoseconds();",
	'import { setTimeout as delay } from "node:timers";',
	'export * from "node:timers/promises";',
	'await import("node:perf_hooks");',
	'require("node:timers");',
	'import { sleep as delay } from "bun";',
	'import { sleepSync } from "bun";',
	'import { file, nanoseconds as ns } from "bun";',
	'export { sleep as pause } from "bun";',
	'export { sleepSync } from "bun";',
	'export { nanoseconds as nanos } from "bun";',
];
const allowed = ['import { file as read } from "bun";', 'import { sleep } from "@moq/clock";'];
const locked = [
	"new/directory/file.ts",
	"new/example.tsx",
	"hang/app/worker/room.ts",
	"hang/app/src/protocol.ts",
	"boy/web/src/game.ts",
	"fleet/web/src/fleet.ts",
	"hang/app/src/join.ts",
	"hang/app/src/relay.ts",
	"hang/app/src/room/space.ts",
	"pointcloud/web/src/embed.ts",
	"shared/ui/src/control.ts",
	"shared/release.ts",
	"shared/test/embed-contract.ts",
	"shared/test/test-dom.ts",
	"shared/test/test.ts",
	"sites/lib/try.ts",
	"sites/pub/src/main.ts",
	"sites/watch/src/obs.ts",
	...["camera", "embed", "renderer", "teleop-view", "video", "view"].map((name) => `stage/web/src/${name}.ts`),
	"voice/src/session.ts",
	"voice/worker/voice.ts",
];
const open = ["carla/web/src/player.ts", "stage/web/src/video.test.ts"];

test("Biome refuses every raw timer in timed code, and leaves carla and tests alone", () => {
	const dir = mkdtempSync(join(tmpdir(), "clock-"));
	try {
		for (const file of ["biome.jsonc", "shared/invariants/no-raw-timers.grit"]) {
			mkdirSync(dirname(join(dir, file)), { recursive: true });
			copyFileSync(join(root, file), join(dir, file));
		}
		for (const file of [...locked, ...open]) {
			mkdirSync(dirname(join(dir, file)), { recursive: true });
			writeFileSync(join(dir, file), `${[...raw, ...allowed].join("\n")}\n`);
		}
		const biome = join(root, "node_modules/.bin/biome");
		// The config reads ignore files through git, which this copy does not have.
		const { stdout } = Bun.spawnSync(
			[biome, "lint", "--vcs-enabled=false", "--max-diagnostics=none", "--reporter=github", "."],
			{ cwd: dir },
		);
		const lines = new Map<string, Set<number>>();
		for (const [, title, file, line] of stdout
			.toString()
			.matchAll(/^::error title=([^,]+),file=([^,]+),line=(\d+)/gm)) {
			if (title !== "plugin" && title !== "lint/style/noRestrictedGlobals") continue;
			const path = file.replace(/^.*?clock-[^/]+\//, "");
			lines.set(path, (lines.get(path) ?? new Set()).add(Number(line)));
		}
		expect([...lines.keys()].sort()).toEqual([...locked].sort());
		for (const [path, refused] of lines) {
			expect(refused.size, path).toBe(raw.length);
			expect(
				raw.filter((_, i) => !refused.has(i + 1)),
				path,
			).toEqual([]);
		}
	} finally {
		rmSync(dir, { recursive: true });
	}
});
