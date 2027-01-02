import { afterEach, beforeEach, expect, mock, test } from "bun:test";
import { Duration, type Installed, Wall } from "@moq/clock";
import { Manual } from "@moq/clock/test";
import { isRetryable, publish, REQUEST_TIMEOUT, renewalDelay, retry, Unavailable, watch, watchToken } from "./try";

const originalFetch = globalThis.fetch;
let clock: Manual;
let installed: Installed;
beforeEach(() => {
	clock = new Manual();
	installed = clock.install();
});
afterEach(() => {
	installed.close();
	globalThis.fetch = originalFetch;
});
const broadcast = { project: "try", name: "0123456789.hang" };
const expires = Manual.WALL_START.asUnixMillis() / 1000 + 3600;
const minted = {
	project: "try",
	broadcast: broadcast.name,
	publishToken: "publish-secret",
	watchToken: "watch-secret",
} as const;
const api = "https://api.example";
const token = { ...minted, expiresAt: new Date(expires * 1000).toISOString() };

function response(value: unknown = token, status = 200) {
	const fetch = mock(async () => Response.json(value, { status }));
	globalThis.fetch = fetch as unknown as typeof globalThis.fetch;
	return fetch;
}

test("publish mints cookie-less credentials from the API", async () => {
	const fetch = response(token);
	expect(await publish(api)).toEqual({ ...minted, expiresAt: Wall.unixMillis(expires * 1000) });
	const args = fetch.mock.calls[0] as unknown as [URL, RequestInit];
	expect(args[0].toString()).toBe("https://api.example/v1/try/token");
	expect(args[1].credentials).toBe("omit");
	expect(args[1].method).toBe("POST");
});

test("watch only obtains a watch credential for the exact broadcast", async () => {
	const fetch = response(token);
	const params = new URLSearchParams();
	expect((await watch(api, broadcast, params)).get("jwt")).toBe("watch-secret");
	expect(params.has("jwt")).toBe(false);
	const args = fetch.mock.calls[0] as unknown as [URL, RequestInit];
	expect(args[0].pathname).toBe("/v1/try/watch");
	expect(JSON.parse(String(args[1].body))).toEqual({ broadcast: broadcast.name });
});

test("an expired, invalid or numeric expiresAt is refused without trying another route", async () => {
	for (const expiresAt of [new Date(0).toISOString(), "soon", "", expires, null, undefined]) {
		const fetch = response({ ...token, expiresAt });
		await expect(publish(api)).rejects.toThrow("Invalid try credentials.");
		expect(fetch).toHaveBeenCalledTimes(1);
	}
});

test("credentials are refused once the clock reaches their expiry", async () => {
	response();
	clock.stepWall(Wall.unixMillis(expires * 1000 - 1));
	await publish(api);
	clock.stepWall(Wall.unixMillis(expires * 1000));
	await expect(publish(api)).rejects.toThrow("Invalid try credentials.");
});

test("live builds use the Kixel API and relay together", async () => {
	const env = await Bun.file(new URL("../.env.live", import.meta.url)).text();
	expect(env).toContain('PUBLIC_API_URL="https://api.kixel.ai"');
	expect(env).toContain('PUBLIC_RELAY_URL="https://cdn.kixel.ai"');
});

test("explicit tokens and external relays never mint platform credentials", async () => {
	const fetch = response();
	for (const params of [
		new URLSearchParams({ jwt: "supplied" }),
		new URLSearchParams({ relay: "https://other.example" }),
		new URLSearchParams({ cloudflare: "draft-16" }),
	]) {
		expect((await watch(api, broadcast, params)).toString()).toBe(params.toString());
	}
	await watch(api, { project: "demo", name: "bbb.hang" }, new URLSearchParams());
	expect(fetch).not.toHaveBeenCalled();
});

test("malformed broadcast names are refused before minting", async () => {
	const fetch = response();
	for (const name of ["", ".dash/x", "../demo/bbb.hang", "0123456789.hang/child"]) {
		await expect(watch(api, { project: "try", name }, new URLSearchParams())).rejects.toThrow();
	}
	expect(fetch).not.toHaveBeenCalled();
});

test("failed or mismatched credentials fail closed", async () => {
	response({}, 429);
	await expect(publish(api)).rejects.toThrow("429");
	for (const value of [null, {}, { ...token, project: "demo" }, { ...token, publishToken: "" }]) {
		response(value);
		await expect(publish(api)).rejects.toThrow();
	}
	response({ ...token, broadcast: "abcdefghjk.hang" });
	await expect(watch(api, broadcast, new URLSearchParams())).rejects.toThrow();
});

test("watchToken returns expiry metadata and aborts without retry classification", async () => {
	const fetch = response(token);
	const minted = await watchToken(api, broadcast);
	expect(minted.watchToken).toBe("watch-secret");
	expect(minted.expiresAt).toEqual(Wall.unixMillis(expires * 1000));
	expect(fetch).toHaveBeenCalledTimes(1);
	const controller = new AbortController();
	controller.abort();
	globalThis.fetch = mock(async () => {
		throw new DOMException("aborted", "AbortError");
	}) as unknown as typeof globalThis.fetch;
	await expect(watchToken(api, broadcast, controller.signal)).rejects.toThrow();
	expect(isRetryable(new Unavailable("temporary"))).toBe(true);
});

test("hanging fetch times out after REQUEST_TIMEOUT as retryable Unavailable, while caller abort is not retryable", async () => {
	globalThis.fetch = mock(
		(_url: URL, init?: RequestInit) =>
			new Promise<Response>((_resolve, reject) => {
				init?.signal?.addEventListener(
					"abort",
					() => reject(init.signal?.reason ?? new DOMException("aborted", "AbortError")),
					{
						once: true,
					},
				);
			}),
	) as unknown as typeof globalThis.fetch;

	const pending = publish(api);
	const timedOut = pending.then(
		() => undefined,
		(error: unknown) => error,
	);
	await clock.advance(REQUEST_TIMEOUT);
	const error = await timedOut;
	expect(error).toBeInstanceOf(Unavailable);
	expect(isRetryable(error)).toBe(true);

	const caller = new AbortController();
	const abortedPending = watchToken(api, broadcast, caller.signal).then(
		() => undefined,
		(err: unknown) => err,
	);
	caller.abort(new DOMException("navigated away", "AbortError"));
	const abortError = await abortedPending;
	expect(isRetryable(abortError)).toBe(false);
});

test("retry recovers from transient Unavailable within bounded delays and fails fast on terminal errors", async () => {
	let attempts = 0;
	const work = retry(
		async () => {
			attempts++;
			if (attempts < 3) throw new Unavailable(`transient ${attempts}`);
			return "ok";
		},
		{ delays: [Duration.millis(100), Duration.millis(200)] },
	);
	expect(await clock.drive(work)).toBe("ok");
	expect(attempts).toBe(3);

	let terminalAttempts = 0;
	await expect(
		retry(
			async () => {
				terminalAttempts++;
				throw new Error("terminal 400");
			},
			{ delays: [Duration.millis(100)] },
		),
	).rejects.toThrow("terminal 400");
	expect(terminalAttempts).toBe(1);

	let exhausted = 0;
	const failing = retry(
		async () => {
			exhausted++;
			throw new Unavailable("still down");
		},
		{ delays: [Duration.millis(100), Duration.millis(200)] },
	).then(
		() => undefined,
		(err: unknown) => err,
	);
	const finalError = await clock.drive(failing);
	expect(finalError).toBeInstanceOf(Unavailable);
	expect(exhausted).toBe(3);

	expect(renewalDelay(Manual.WALL_START.add(Duration.secs(60)), Manual.WALL_START)).toEqual(Duration.secs(30));
	expect(renewalDelay(Manual.WALL_START.add(Duration.millis(50)), Manual.WALL_START)).toEqual(Duration.millis(100));
});
