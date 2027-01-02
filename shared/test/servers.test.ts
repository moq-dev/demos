import { expect, test } from "bun:test";
import { createSocket } from "node:dgram";
import { once } from "node:events";
import { createServer } from "node:net";
import { freePort, listen } from "./servers.ts";

test("freePort releases TCP and UDP before returning", async () => {
	const port = await freePort();
	const tcp = createServer();
	const udp = createSocket("udp4");
	try {
		const listening = Promise.all([once(tcp, "listening"), once(udp, "listening")]);
		tcp.listen(port, "127.0.0.1");
		udp.bind(port, "127.0.0.1");
		await listening;
		expect(udp.address().port).toBe(port);
	} finally {
		tcp.close();
		udp.close();
	}
});

test("freePort rejects invalid retry caps", async () => {
	await expect(freePort(0)).rejects.toThrow(RangeError);
	await expect(freePort(-1)).rejects.toThrow(RangeError);
});

test("closing a server escalates when it ignores SIGTERM", async () => {
	const server = listen(
		["bash", "-c", 'trap "" TERM; echo ready >&2; exec sleep 30'],
		(log) => (log.includes("ready") ? "ready" : undefined),
		30,
	);
	try {
		expect(await server.ready).toBe("ready");
	} finally {
		await server.close();
	}
});

test("a wedged smoke body and cleanup cannot outlive the teardown deadline", async () => {
	const child = Bun.spawn(
		[
			process.execPath,
			"-e",
			`
		import {smoke} from "./smoke.ts";
		const stuck = () => new Promise(()=>{});
		await smoke(async run=>{run.defer(stuck);await stuck()}, 30, 30);
	`,
		],
		{ cwd: import.meta.dir, stderr: "pipe", timeout: 3000, killSignal: "SIGKILL" },
	);
	expect(await child.exited).toBe(1);
	expect(await new Response(child.stderr).text()).toContain("smoke teardown timed out");
});
