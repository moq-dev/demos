import { afterEach, expect, mock, test } from "bun:test";
import { GlobalRegistrator } from "@happy-dom/global-registrator";
import { Duration } from "@moq/clock";
import { Manual } from "@moq/clock/test";

GlobalRegistrator.register({ url: "https://moq.pub/" });

class FakeSignal<T> {
	#value: T;
	readonly listeners = new Set<(value: T) => void>();
	constructor(value: T) {
		this.#value = value;
	}
	peek(): T {
		return this.#value;
	}
	set(value: T): void {
		this.#value = value;
		for (const listener of this.listeners) listener(value);
	}
	subscribe(listener: (value: T) => void): () => void {
		this.listeners.add(listener);
		return () => this.listeners.delete(listener);
	}
}

interface FakeConnection {
	url: URL | undefined;
	tokens: FakeSignal<readonly string[]> | undefined;
	failure: FakeSignal<Error | undefined>;
	closed: boolean;
	close(): void;
}
const connections: FakeConnection[] = [];

mock.module("@moq/publish", () => ({ assets: () => {} }));
mock.module("@moq/publish/element", () => ({}));
mock.module("@moq/publish/ui", () => ({}));
mock.module("@moq/watch", () => ({
	assets: () => {},
	Signals: { Signal: FakeSignal },
	Net: {
		Connection: class {
			url: URL | undefined;
			tokens: FakeSignal<readonly string[]> | undefined;
			failure = new FakeSignal<Error | undefined>(undefined);
			closed = false;
			constructor(props: { url?: URL; tokens?: FakeSignal<readonly string[]> }) {
				this.url = props.url;
				this.tokens = props.tokens;
				connections.push(this);
			}
			close() {
				this.closed = true;
			}
		},
	},
}));
mock.module("@moq/watch/element", () => ({}));
mock.module("@moq/watch/ui", () => ({}));

process.env.PUBLIC_WATCH_URL = "https://moq.watch";
process.env.PUBLIC_RELAY_URL = "https://relay.example/base";
process.env.PUBLIC_API_URL = "https://api.example";
const broadcast = "0123456789.hang";
const request = mock(async (_url: URL, _options: RequestInit) =>
	Response.json({
		project: "try",
		broadcast,
		watchToken: "subscribe",
		publishToken: "publish",
		expiresAt: "2099-01-01T00:00:00Z",
	}),
);
globalThis.fetch = request as unknown as typeof fetch;

afterEach(() => {
	window.dispatchEvent(new Event("pagehide"));
});

async function open(site: "pub" | "watch", path: string) {
	window.dispatchEvent(new Event("pagehide"));
	request.mockClear();
	connections.length = 0;
	document.body.replaceChildren();
	history.replaceState(null, "", path);
	// Each navigation executes the actual entrypoint with a fresh module instance.
	const ready = Promise.withResolvers<void>();
	const observer = new MutationObserver(() => {
		if (!document.querySelector('[role="status"]')) ready.resolve();
	});
	observer.observe(document.body, { childList: true });
	try {
		await import(`../${site}/src/main.ts?${encodeURIComponent(path)}`);
		await ready.promise;
	} finally {
		observer.disconnect();
	}
}

test("private publish keeps the reload credential out of the watch link and QR code", async () => {
	await open("pub", "/?source=camera");
	expect(request.mock.calls[0][0].pathname).toBe("/v1/try/token");
	expect(location.pathname).toBe(`/try/${broadcast}`);
	expect(new URLSearchParams(location.search).get("jwt")).toBe("publish");
	const publish = document.querySelector("moq-publish-ui moq-publish");
	expect(publish?.getAttribute("url")).toBe("https://relay.example/base/try?jwt=publish");
	expect(publish?.getAttribute("source")).toBe("camera");
	expect(publish?.querySelector("video")?.muted).toBe(true);
	expect(document.querySelector("a")?.href).toBe(`https://moq.watch/try/${broadcast}`);
	expect(document.querySelector("#share-qr svg")).not.toBeNull();
	expect(document.querySelector(".share")?.innerHTML).not.toContain("jwt=");
});

test("watching a shared path mints just its subscribe token and lends a JWT-free connection", async () => {
	await open("watch", `/try//${broadcast}/`);
	const [url, options] = request.mock.calls[0];
	expect(url.pathname).toBe("/v1/try/watch");
	expect(JSON.parse(String(options.body))).toEqual({ broadcast });
	const watch = document.querySelector("moq-watch-ui moq-watch") as
		| (HTMLElement & { connection?: FakeConnection })
		| null;
	expect(watch?.getAttribute("url")).toBeNull();
	expect(watch?.connection).toBe(connections[0]);
	expect(connections).toHaveLength(1);
	expect(connections[0].url?.toString()).toBe("https://relay.example/base/try");
	expect(connections[0].tokens?.peek()).toEqual(["subscribe"]);
	expect(watch?.getAttribute("name")).toBe(broadcast);
	expect(watch?.querySelector("canvas")).not.toBeNull();
	expect(location.search).toBe("");
});

test("watch landing offers an example without minting", async () => {
	await open("watch", "/");
	expect(document.querySelector('a[href="/demo/bbb.hang"]')).not.toBeNull();
	expect(request).not.toHaveBeenCalled();
});

for (const site of ["pub", "watch"] as const) {
	const element = site === "pub" ? "moq-publish" : "moq-watch";
	test(`${site} supports an explicit broadcast on a custom relay`, async () => {
		await open(site, "/try//room/camera.hang/?relay=https://custom.example/base&jwt=explicit");
		expect(request).not.toHaveBeenCalled();
		expect(document.querySelector(element)?.getAttribute("url")).toBe("https://custom.example/base/try?jwt=explicit");
		expect(document.querySelector(element)?.getAttribute("name")).toBe("room/camera.hang");
		expect(document.querySelector(".share")).toBeNull();
	});
	test(`${site} refuses malformed relays without rendering or forwarding the token`, async () => {
		await open(site, `/try/${broadcast}?relay=bad&jwt=private-token`);
		expect(request).not.toHaveBeenCalled();
		expect(document.querySelector(element)).toBeNull();
		expect(document.querySelector('[role="alert"]')?.textContent).toContain("Invalid relay");
		expect(document.body.innerHTML).not.toContain("private-token");
	});
}

test("pub retries transient Unavailable responses when minting a private broadcast", async () => {
	const clock = new Manual();
	const installed = clock.install();
	let calls = 0;
	globalThis.fetch = mock(async () => {
		calls++;
		if (calls < 3) return Response.json({}, { status: 503 });
		return Response.json({
			project: "try",
			broadcast,
			watchToken: "subscribe",
			publishToken: "publish-retried",
			expiresAt: new Date(Manual.WALL_START.asUnixMillis() + 60_000).toISOString(),
		});
	}) as unknown as typeof fetch;
	try {
		await clock.drive(open("pub", "/?source=screen"));
		expect(calls).toBe(3);
		expect(document.querySelector("moq-publish")?.getAttribute("url")).toBe(
			"https://relay.example/base/try?jwt=publish-retried",
		);
	} finally {
		globalThis.fetch = request as unknown as typeof fetch;
		installed.close();
	}
});

test("watch retries transient Unavailable responses, renews tokens in band, and survives bfcache", async () => {
	const clock = new Manual();
	const installed = clock.install();
	let calls = 0;
	globalThis.fetch = mock(async () => {
		calls++;
		if (calls === 1) return Response.json({}, { status: 503 });
		const seq = calls - 1;
		const expiresAt = new Date(clock.wall().asUnixMillis() + 60_000).toISOString();
		return Response.json({
			project: "try",
			broadcast,
			watchToken: `subscribe-${seq}`,
			expiresAt,
		});
	}) as unknown as typeof fetch;
	try {
		await clock.drive(open("watch", `/try/${broadcast}?renew=1`));
		expect(calls).toBe(2);
		const watch = document.querySelector("moq-watch") as (HTMLElement & { connection?: FakeConnection }) | null;
		expect(connections).toHaveLength(1);
		const conn = connections[0];
		expect(watch?.connection).toBe(conn);
		expect(watch?.getAttribute("url")).toBeNull();
		expect(conn.url?.toString()).toBe("https://relay.example/base/try");
		expect(conn.tokens?.peek()).toEqual(["subscribe-1"]);

		// Halfway to the 60 s expiry (30 s), watch renews in band via tokens without creating a new Connection.
		await clock.advance(Duration.secs(30));
		expect(calls).toBe(3);
		expect(connections).toHaveLength(1);
		expect(conn.closed).toBe(false);
		expect(conn.tokens?.peek()).toEqual(["subscribe-2"]);

		// A persisted pagehide pauses renewal without closing the connection; persisted pageshow resumes it.
		const hide = new Event("pagehide");
		Object.defineProperty(hide, "persisted", { value: true });
		window.dispatchEvent(hide);
		expect(conn.closed).toBe(false);
		await clock.advance(Duration.secs(40));
		expect(calls).toBe(3);

		const show = new Event("pageshow");
		Object.defineProperty(show, "persisted", { value: true });
		window.dispatchEvent(show);
		await clock.advance(Duration.secs(10));
		expect(calls).toBe(4);
		expect(conn.tokens?.peek()).toEqual(["subscribe-3"]);

		// Non-persisted pagehide closes the connection and stops further renewals permanently.
		window.dispatchEvent(new Event("pagehide"));
		expect(conn.closed).toBe(true);
		await clock.advance(Duration.secs(60));
		expect(calls).toBe(4);
	} finally {
		globalThis.fetch = request as unknown as typeof fetch;
		installed.close();
	}
});

test("watch mints a fresh token once the connection fails after the device slept past its expiry", async () => {
	const clock = new Manual();
	const installed = clock.install();
	let calls = 0;
	globalThis.fetch = mock(async () => {
		calls++;
		const expiresAt = new Date(clock.wall().asUnixMillis() + 3_600_000).toISOString();
		return Response.json({ project: "try", broadcast, watchToken: `subscribe-${calls}`, expiresAt });
	}) as unknown as typeof fetch;
	try {
		await clock.drive(open("watch", `/try/${broadcast}?suspend=1`));
		const [connection] = connections;
		const fail = async () => {
			connection.failure.set(new Error("unauthorized"));
			await clock.advance(Duration.ZERO);
		};
		// Five minutes in, a failure with a good token changes nothing.
		await clock.advance(Duration.secs(300));
		await fail();
		expect(calls).toBe(1);

		clock.suspend(Duration.secs(7200));
		await fail();
		expect(calls).toBe(2);
		expect(connection.tokens?.peek()).toEqual(["subscribe-2"]);
		// A relay that keeps refusing a fresh token is not answered with one mint per attempt.
		for (let i = 0; i < 5; i++) await fail();
		expect(calls).toBe(2);

		await clock.advance(Duration.secs(1800));
		expect(calls).toBe(3);
		window.dispatchEvent(new Event("pagehide"));
		expect(connection.failure.listeners.size).toBe(0);
	} finally {
		globalThis.fetch = request as unknown as typeof fetch;
		installed.close();
	}
});

test("initial mint pauses across persisted bfcache pagehide/pageshow without failing", async () => {
	const clock = new Manual();
	const installed = clock.install();
	let calls = 0;
	const firstStarted = Promise.withResolvers<void>();
	globalThis.fetch = mock((_url: URL, init?: RequestInit) => {
		calls++;
		if (calls === 1) {
			firstStarted.resolve();
			return new Promise<Response>((_resolve, reject) => {
				init?.signal?.addEventListener("abort", () => reject(new DOMException("aborted", "AbortError")), {
					once: true,
				});
			});
		}
		return Promise.resolve(
			Response.json({
				project: "try",
				broadcast,
				watchToken: "subscribe-restored",
				publishToken: "publish-restored",
				expiresAt: new Date(clock.wall().asUnixMillis() + 60_000).toISOString(),
			}),
		);
	}) as unknown as typeof fetch;
	try {
		const pending = open("pub", "/?source=file");
		await firstStarted.promise;
		expect(calls).toBe(1);
		const hide = new Event("pagehide");
		Object.defineProperty(hide, "persisted", { value: true });
		window.dispatchEvent(hide);
		await clock.advance(Duration.ZERO);
		expect(document.querySelector('[role="alert"]')).toBeNull();
		const show = new Event("pageshow");
		Object.defineProperty(show, "persisted", { value: true });
		window.dispatchEvent(show);
		await clock.drive(pending);
		expect(calls).toBe(2);
		expect(document.querySelector("moq-publish")?.getAttribute("url")).toBe(
			"https://relay.example/base/try?jwt=publish-restored",
		);
	} finally {
		globalThis.fetch = request as unknown as typeof fetch;
		installed.close();
	}
});
