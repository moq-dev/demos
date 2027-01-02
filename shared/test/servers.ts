import { createSocket } from "node:dgram";
import { once } from "node:events";
import { createServer } from "node:net";
import { stripVTControlCharacters } from "node:util";

/** A port free for both QUIC over UDP and HTTP over TCP, so parallel runs never share a relay. */
export async function freePort(maxAttempts = 64): Promise<number> {
	if (!Number.isInteger(maxAttempts) || maxAttempts < 1) {
		throw new RangeError(`freePort maxAttempts must be a positive integer, got ${maxAttempts}`);
	}
	for (let attempt = 0; attempt < maxAttempts; attempt++) {
		const tcp = createServer().listen(0, "127.0.0.1");
		await once(tcp, "listening");
		const address = tcp.address();
		if (!address || typeof address === "string") {
			tcp.close();
			throw new Error("Missing TCP address");
		}
		const udp = createSocket("udp4");
		const bound = new Promise<boolean>((resolve) => {
			udp.once("listening", () => resolve(true));
			udp.once("error", () => resolve(false));
		});
		udp.bind(address.port, "127.0.0.1");
		const free = await bound;
		const closed = Promise.all([once(udp, "close"), once(tcp, "close")]);
		udp.close();
		tcp.close();
		await closed;
		if (free) return address.port;
	}
	throw new Error(`Could not find a free TCP+UDP port after ${maxAttempts} attempts`);
}

/** Reap even a child that ignores SIGTERM. */
export async function stopChild(child: Bun.Subprocess, grace = 5_000) {
	child.kill();
	const kill = setTimeout(() => child.kill("SIGKILL"), grace);
	try {
		await child.exited;
	} finally {
		clearTimeout(kill);
	}
}

export function relayAddress(log: string): string | undefined {
	return /listening addr=(127\.0\.0\.1:\d+) kind="http"/.exec(stripVTControlCharacters(log))?.[1];
}

// Let each service bind its own port, then read the address it actually got.
export function listen(command: string[], address: (log: string) => string | undefined, grace?: number) {
	const ready = Promise.withResolvers<string>();
	const child = Bun.spawn(command, {
		stdin: "ignore",
		stdout: "ignore",
		stderr: "pipe",
		env: { ...process.env, RUST_LOG: "warn,moq_relay::web=info,moq::auth=info" },
	});
	let log = "";
	const deadline = setTimeout(() => ready.reject(new Error(`${command[0]} did not start: ${log}`)), 10_000);
	const output = (async () => {
		try {
			const decoder = new TextDecoder();
			for await (const chunk of child.stderr) {
				log += decoder.decode(chunk, { stream: true });
				const bound = address(log);
				if (bound) ready.resolve(bound);
			}
			ready.reject(new Error(`${command[0]} exited before listening: ${log}`));
		} catch (error) {
			ready.reject(error);
		}
	})();
	return {
		child,
		ready: ready.promise.finally(() => clearTimeout(deadline)),
		get log() {
			return log;
		},
		async close() {
			await Promise.all([stopChild(child, grace), output]);
		},
	};
}

export function startAuth(key: string) {
	return listen(
		["moq", "auth", "serve", "--listen", "127.0.0.1:0", "--key", key],
		(log) => /auth server listening addr=(127\.0\.0\.1:\d+)\s/.exec(stripVTControlCharacters(log))?.[1],
	);
}

/**
 * Port 0 gives HTTP and QUIC a port each, which leaves browsers on WebSocket. Pass a {@link freePort}
 * for WebTransport, which needs both on one.
 */
export function startRelay(auth?: string, port = 0) {
	return listen(
		[
			"moq-relay",
			"--listen",
			`127.0.0.1:${port}`,
			"--listen-tls-generate",
			"localhost",
			"--web-http-listen",
			`127.0.0.1:${port}`,
			...(auth ? ["--auth-url", `http://${auth}/`] : ["--auth-public="]),
			"--drain-timeout",
			"0s",
		],
		relayAddress,
	);
}
