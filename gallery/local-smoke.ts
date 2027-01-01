// Run the deployed-origin smoke against a private dev server, relay and game. Run it with `just gallery-smoke`.
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createServer } from "vite";
import { testRom } from "../shared/test/rom.ts";
import { smoke } from "../shared/test/smoke.ts";

await smoke(async (t) => {
	const dir = mkdtempSync(join(tmpdir(), "gallery-smoke-"));
	t.defer(() => rmSync(dir, { recursive: true, force: true }));
	const rom = join(dir, "smoke.gbc");
	writeFileSync(rom, testRom());

	const relay = await t.relay();
	t.producer("moq-boy", "--connect", relay, "--rom", rom, "--prefix-game", "boy", "--prefix-viewer", "viewer/boy");
	process.env.VITE_RELAY_URL = relay;
	const origin = await t.serve((server) =>
		createServer({ root: import.meta.dir, server: { middlewareMode: true, open: false, ws: { server } } }),
	);
	await t.run("bun", "smoke.ts", origin);
});
