// Run the deployed-origin smoke against private dev servers and a private relay. Run it with `just sites-smoke`.
import { join } from "node:path";
import { createServer } from "vite";
import { smoke } from "../shared/test/smoke.ts";

// No `blob:`, which is what the players fall back to when a worklet is missing from `/assets/`.
const CSP = "script-src 'self' 'wasm-unsafe-eval'; worker-src 'self'";

await smoke(async (t) => {
	const relay = await t.relay();
	const site = (name: string) =>
		t.serve((server) =>
			createServer({
				root: join(import.meta.dir, name),
				server: {
					middlewareMode: true,
					open: false,
					ws: { server },
					headers: { "Content-Security-Policy": CSP },
				},
			}),
		);
	const pub = await site("pub");
	const watch = await site("watch");
	await t.run("bun", "smoke.ts", pub, watch, "--relay", relay);
});
