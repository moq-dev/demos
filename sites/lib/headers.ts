#!/usr/bin/env bun
// Writes each built site's final `_headers` for a build mode: `bun sites/lib/headers.ts <staging|live> <dist>...`.

import { existsSync } from "node:fs";
import { join } from "node:path";
import { headersFor, type Mode } from "./robots";

const [mode, ...dists] = process.argv.slice(2);
if (mode !== "staging" && mode !== "live") throw new Error(`unknown mode ${mode}: expected staging or live`);
if (!dists.length) throw new Error("no dist directories given");

for (const dist of dists) {
	if (!existsSync(dist)) throw new Error(`no ${dist}: build it first`);
	const path = join(dist, "_headers");
	const file = Bun.file(path);
	const before = (await file.exists()) ? await file.text() : "";
	const after = headersFor(mode satisfies Mode, before);
	if (after !== before) await Bun.write(path, after);
}
