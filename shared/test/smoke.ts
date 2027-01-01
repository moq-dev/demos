// The scaffolding every live smoke shares: a private relay, the processes and servers around it, and one teardown.
import { once } from "node:events";
import { createServer, type RequestListener, type Server } from "node:http";
import { resolve } from "node:path";
import { freePort, startAuth, startRelay, stopChild } from "./servers.ts";

const ROOT = resolve(import.meta.dir, "../..");
// Longer than any passing run, so a wedged browser cannot hold its slot until the CI job times out.
const DEADLINE = 180_000;
// Allow graceful teardown and child SIGKILL escalation before forcing the harness out.
const GRACE = 10_000;

interface Closable {
	close(): Promise<unknown>;
}

// Just the parts of Playwright used here, which only the packages under test install.
interface Page {
	on(event: "pageerror", listener: (error: Error) => void): unknown;
}

export class Steps {
	readonly errors: string[] = [];
	current = "start";

	/** Run one named step, failing it on any page error so far. */
	async step<T>(name: string, run: () => Promise<T>): Promise<T> {
		this.current = name;
		const start = performance.now();
		const result = await run();
		this.check();
		console.info(`ok: ${name} (${Math.round(performance.now() - start)} ms)`);
		return result;
	}

	check(): void {
		if (this.errors.length) throw new Error(`page errors:\n${this.errors.join("\n")}`);
	}
}

export class Smoke extends Steps {
	readonly #children = new Set<Bun.Subprocess>();
	readonly #cleanup = new AsyncDisposableStack();
	readonly #logs: (() => string)[] = [];
	#closing?: Promise<void>;

	/** Collect uncaught errors on a page. */
	observe(name: string, page: Page): void {
		page.on("pageerror", (error) => {
			this.errors.push(`${name}: ${error.stack ?? error.message}`);
		});
	}

	defer(close: () => unknown): void {
		this.#cleanup.defer(async () => {
			await close();
		});
	}

	/** Start something to close later. A signal while it starts waits for it, then closes it. */
	async open<T extends Closable>(start: () => Promise<T>): Promise<T> {
		if (this.#cleanup.disposed) throw new Error("the smoke is closing");
		const starting = start();
		this.defer(async () => {
			const opened = await starting.catch(() => undefined);
			await opened?.close();
		});
		return starting;
	}

	// A wedged browser cleanup can prevent older entries on the disposal stack from running.
	#track(child: Bun.Subprocess) {
		this.#children.add(child);
		void child.exited.then(() => this.#children.delete(child));
	}

	killChildren(): void {
		for (const child of this.#children) child.kill("SIGKILL");
	}

	/** Run a command until the smoke ends. */
	spawn(...command: string[]): Bun.Subprocess {
		if (this.#cleanup.disposed) throw new Error("the smoke is closing");
		const child = Bun.spawn(command, {
			env: { ...process.env, RUST_LOG: "warn" },
			stdin: "ignore",
			stdout: "inherit",
			stderr: "inherit",
		});
		this.#track(child);
		this.defer(() => stopChild(child));
		return child;
	}

	/** Run one of this workspace's debug binaries, which the recipe has already built. */
	producer(name: string, ...args: string[]): Bun.Subprocess {
		return this.spawn(resolve(ROOT, process.env.CARGO_TARGET_DIR ?? "target", "debug", name), ...args);
	}

	/** Run a command to completion. */
	async run(...command: string[]): Promise<void> {
		const code = await this.spawn(...command).exited;
		if (code !== 0) throw new Error(`${command.join(" ")} exited with ${code}`);
	}

	/** Start a private relay, public unless given the key file its tokens are signed with. */
	async relay(key?: string): Promise<string> {
		let auth: string | undefined;
		if (key) {
			const server = startAuth(key);
			this.#track(server.child);
			this.defer(() => server.close());
			this.#logs.push(() => server.log);
			auth = await server.ready;
		}
		for (let attempt = 1; ; attempt++) {
			if (this.#cleanup.disposed) throw new Error("the smoke is closing");
			const port = await freePort();
			if (this.#cleanup.disposed) throw new Error("the smoke is closing");
			const relay = startRelay(auth, port);
			this.#track(relay.child);
			this.defer(() => relay.close());
			try {
				const url = `http://${await relay.ready}`;
				this.#logs.push(() => relay.log);
				return url;
			} catch (error) {
				// Another process can take the port between finding it and binding it.
				if (attempt === 5 || !/address (already )?in use/i.test(relay.log)) throw error;
			}
		}
	}

	/**
	 * Serve Vite in middleware mode and return its origin. In standalone mode Vite answers SIGTERM by
	 * exiting before the other services can shut down.
	 */
	async serve(start: (web: Server) => Promise<Closable & { middlewares: RequestListener }>): Promise<string> {
		const web = createServer();
		const vite = await this.open(() => start(web));
		this.defer(() => {
			web.closeAllConnections();
			return web[Symbol.asyncDispose]();
		});
		web.on("request", vite.middlewares).listen(0, "127.0.0.1");
		await once(web, "listening");
		const address = web.address();
		if (!address || typeof address === "string") throw new Error("Missing local HTTP address");
		return `http://127.0.0.1:${address.port}`;
	}

	report(error: unknown): void {
		console.error(`smoke failed at step "${this.current}"`);
		console.error(error);
		if (this.errors.length) console.error(`page errors:\n${this.errors.join("\n")}`);
		for (const log of this.#logs) if (log()) console.error(log());
	}

	/** Undo everything, newest first. Killing the smoke also ends its body, and both await one teardown. */
	close(): Promise<void> {
		this.#closing ??= this.#cleanup.disposeAsync();
		return this.#closing;
	}
}

/** Run a smoke, then exit with its outcome once everything it started has stopped. */
export async function smoke(
	body: (smoke: Smoke) => Promise<void>,
	deadlineMs = DEADLINE,
	graceMs = GRACE,
): Promise<never> {
	const run = new Smoke();
	let code: number | undefined;
	const stop = (outcome: number) => {
		code ??= outcome;
		// Neither the body nor a cleanup callback is guaranteed to settle.
		setTimeout(() => {
			console.error("smoke teardown timed out");
			run.killChildren();
			process.exit(code);
		}, graceMs);
		void run
			.close()
			.catch(console.error)
			.finally(() => process.exit(code));
	};
	process.once("SIGINT", () => stop(130));
	process.once("SIGTERM", () => stop(143));
	const deadline = setTimeout(() => {
		run.report(new Error(`no result after ${deadlineMs / 1000} s`));
		stop(1);
	}, deadlineMs);
	try {
		await body(run);
		run.check();
	} catch (error) {
		if (code === undefined) run.report(error);
		code ??= 1;
	}
	try {
		await run.close();
		// Closing pages can raise errors of its own.
		run.check();
	} catch (error) {
		console.error("teardown failed", error);
		code ??= 1;
	}
	clearTimeout(deadline);
	if (!code) console.info("smoke passed");
	process.exit(code ?? 0);
}
