// Run the deployed-origin smoke against a private Vite server and authenticated relay.
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import * as Clock from "@moq/clock";
import { createServer } from "vite";
import { smoke } from "../../../shared/test/smoke.ts";

import { watchRelay } from "./watch-relay";

await smoke(async (t) => {
	const dir = mkdtempSync(join(tmpdir(), "hang-smoke-"));
	t.defer(() => rmSync(dir, { recursive: true, force: true }));
	const key = join(dir, "root.jwk");
	await t.run("moq", "auth", "generate", "--out", key);
	process.env.RELAY_URL = await t.relay(key);
	process.env.RELAY_SECRET = readFileSync(key, "utf8");

	const env = { RELAY_URL: process.env.RELAY_URL, RELAY_SECRET: process.env.RELAY_SECRET, RELAY_PREFIX: "demo" };
	await t.step("the relay confines a watch token to its room until expiry", () =>
		Clock.timeout(Clock.Duration.secs(20), watchRelay(env)),
	);

	const origin = await t.serve((server) =>
		createServer({
			// `just hang-test-media` can run beside this one, and would share its optimized dependencies.
			cacheDir: "node_modules/.vite-smoke",
			server: { middlewareMode: true, open: false, ws: { server } },
		}),
	);
	await t.run("bun", "run", "smoke", origin, "--watch");
});
