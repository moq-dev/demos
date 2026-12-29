// Run the deployed-origin smoke against a private Vite server and authenticated relay.
import { once } from "node:events";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createServer as createViteServer } from "vite";
import { startAuth, startRelay } from "./servers.ts";

const dir = mkdtempSync(join(tmpdir(), "hang-smoke-"));
const key = join(dir, "root.jwk");
const cleanup = new AsyncDisposableStack();
cleanup.defer(() => rmSync(dir, { recursive: true, force: true }));

// Killing the smoke also resumes the finally block. Both paths must await the same teardown.
let closing: Promise<void> | undefined;
function close() {
	closing ??= cleanup.disposeAsync();
	return closing;
}

async function stop(code: number) {
	await close();
	process.exit(code);
}
process.once("SIGINT", () => void stop(130));
process.once("SIGTERM", () => void stop(143));

try {
	const generated = Bun.spawnSync(["moq", "auth", "generate", "--out", key], { stderr: "inherit" });
	if (!generated.success) throw new Error("Could not generate the relay signing key");

	const auth = startAuth(key);
	cleanup.defer(() => auth.close());
	const relay = startRelay(await auth.ready);
	cleanup.defer(() => relay.close());
	process.env.RELAY_URL = `http://${await relay.ready}`;
	process.env.RELAY_SECRET = readFileSync(key, "utf8");

	// In standalone mode Vite handles SIGTERM by exiting before the other services can shut down.
	const web = createServer();
	const vite = await createViteServer({ server: { middlewareMode: true, open: false, ws: { server: web } } });
	cleanup.defer(() => vite.close());
	cleanup.use(web);
	web.on("request", vite.middlewares).listen(0, "127.0.0.1");
	await once(web, "listening");
	const address = web.address();
	if (!address || typeof address === "string") throw new Error("Missing local HTTP address");
	const origin = `http://127.0.0.1:${address.port}`;

	const smoke = Bun.spawn(["bun", "run", "smoke", origin], { stdout: "inherit", stderr: "inherit" });
	cleanup.defer(async () => {
		smoke.kill();
		await smoke.exited;
	});
	process.exitCode = await smoke.exited;
	if (process.exitCode) console.error(auth.log, relay.log);
} finally {
	await close();
}
