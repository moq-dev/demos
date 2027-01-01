import { afterEach, beforeAll, describe, expect, spyOn, test } from "bun:test";
import * as Auth from "@moq/auth";
import { Duration } from "@moq/clock";
import { Manual } from "@moq/clock/test";
import * as Voice from "../src/lib";
import worker from "./index";
import { address } from "./voice";

type Env = Parameters<typeof worker.fetch>[1];

const PROJECT = "pvoicetest";
const SECRET = "turnstile-secret";
const PASS = "passes-the-challenge";

let key: Auth.Key;
beforeAll(async () => {
	// The live key's algorithm.
	key = await Auth.Key.generate("ES256");
});

// Cloudflare's rate limiting binding, counting per key within one window.
const limiter = (limit: number) => {
	const seen = new Map<string, number>();
	return {
		limit: async ({ key }: { key: string }) => {
			seen.set(key, (seen.get(key) ?? 0) + 1);
			return { success: (seen.get(key) ?? 0) <= limit };
		},
	};
};

const env = (overrides: Partial<Env> = {}): Env =>
	({
		VOICE_PROJECT: PROJECT,
		VOICE_KEY: JSON.stringify(key),
		TURNSTILE_SECRET_KEY: SECRET,
		VOICE_RATE_LIMIT: limiter(2),
		...overrides,
	}) as Env;

// Turnstile's siteverify, passing only PASS sent with our secret, and recording each form.
const verifies: FormData[] = [];
const siteverify = (hostname: unknown = "moq.dev") =>
	spyOn(globalThis, "fetch").mockImplementation((async (_url: string, init: RequestInit) => {
		const form = init.body as FormData;
		verifies.push(form);
		const success = form.get("secret") === SECRET && form.get("response") === PASS;
		return Response.json({ success, hostname: hostname ?? undefined });
	}) as typeof fetch);

afterEach(() => {
	verifies.length = 0;
});

const mint = (
	e: Env,
	init: { ip?: string | null; challenge?: unknown; method?: string; contentType?: string | null } = {},
) =>
	worker.fetch(
		new Request("https://moq.dev/voice/token", {
			method: init.method ?? "POST",
			headers: {
				...(init.ip === null ? {} : { "CF-Connecting-IP": init.ip ?? "203.0.113.7" }),
				...(init.contentType === null ? {} : { "Content-Type": init.contentType ?? "application/json" }),
			},
			body:
				init.method === "GET"
					? undefined
					: new TextEncoder().encode(JSON.stringify({ challenge: "challenge" in init ? init.challenge : PASS })),
		}),
		e,
	);

const decode = (token: string) => JSON.parse(Buffer.from(token.split(".")[1] ?? "", "base64url").toString());

describe("POST /voice/token", () => {
	test("mints a token that reaches only its own call", async () => {
		using _ = siteverify();
		const res = await mint(env({ VOICE_PROJECT: `${PROJECT}/` }), { contentType: "Application/JSON; charset=utf-8" });
		expect(res.status).toBe(200);
		expect(res.headers.get("Cache-Control")).toBe("no-store");
		const ticket = Voice.parseTicket(await res.json(), PROJECT);
		expect(ticket.project).toBe(PROJECT);
		expect(ticket.id).toMatch(Voice.SESSION_ID);

		// The exact grant on the wire, using the 0.22 role names.
		const now = Date.now() / 1000;
		// The signer orders patterns, so compare the subscribe list as a set.
		const payload = decode(ticket.token);
		expect({ ...payload, subscribe: payload.subscribe.toSorted() }).toEqual({
			root: PROJECT,
			publish: [`${Voice.caller(ticket.id)}/**`],
			subscribe: [`${Voice.agent(ticket.id)}/**`, `${Voice.STATUS}/**`].toSorted(),
			exp: payload.exp,
		});
		expect(payload.exp).toBeGreaterThan(now + Voice.TOKEN_SECS - 5);
		expect(payload.exp).toBeLessThanOrEqual(now + Voice.TOKEN_SECS + 1);

		// And as a relay reads it: signed by the project key, granting nothing beside the call.
		const claims = await Auth.Key.verify(Auth.Key.public(key), ticket.token);
		const at = (path: string) => Auth.Claims.authorize(claims, `${PROJECT}/${path}`);
		expect(at(Voice.caller(ticket.id)).publish.matches("")).toBe(true);
		expect(at(Voice.agent(ticket.id)).subscribe.matches("")).toBe(true);
		expect(at(Voice.STATUS).subscribe.matches("")).toBe(true);
		expect(at(Voice.agent(ticket.id)).publish.matches("")).toBe(false);
		expect(at(Voice.caller(ticket.id)).subscribe.matches("")).toBe(false);
		const other = Voice.parseSessionId("0123456789abcdef");
		expect(() => at(Voice.caller(other))).toThrow();
		expect(() => at(Voice.agent(other))).toThrow();

		// Verified with our secret and the caller's address.
		expect(verifies.map((form) => [form.get("secret"), form.get("response"), form.get("remoteip")])).toEqual([
			[SECRET, PASS, "203.0.113.7"],
		]);
	});

	test("hands every call its own session", async () => {
		using _ = siteverify();
		const e = env();
		const ids = await Promise.all(
			["198.51.100.1", "198.51.100.2"].map(async (ip) => ((await (await mint(e, { ip })).json()) as Voice.Ticket).id),
		);
		expect(ids[0]).not.toBe(ids[1]);
	});

	test("refuses a failed or missing challenge", async () => {
		using _ = siteverify();
		for (const challenge of ["wrong", "", " \n\t ", undefined, 7, "x".repeat(2049)]) {
			const res = await mint(env(), { challenge });
			expect(res.status).toBe(403);
			expect(await res.json()).toEqual({ error: "challenge" });
		}
		// Only the well-formed one reached Turnstile.
		expect(verifies.map((form) => form.get("response"))).toEqual(["wrong"]);
	});

	test("refuses an address over its limit, counting an IPv6 /64 as one", async () => {
		using _ = siteverify();
		const e = env();
		const statuses = async (ips: string[]) => {
			const out: number[] = [];
			for (const ip of ips) out.push((await mint(e, { ip })).status);
			return out;
		};
		expect(await statuses(["203.0.113.9", "203.0.113.9", "203.0.113.9"])).toEqual([200, 200, 429]);
		expect(await statuses(["2001:db8:1:2::1", "2001:db8:1:2:ffff::7", "2001:db8:1:2:a:b:c:d"])).toEqual([
			200, 200, 429,
		]);
		expect(await statuses(["203.0.113.10", "2001:db8:1:3::1"])).toEqual([200, 200]);
		// The limit comes first, so a refused caller never costs a siteverify call.
		expect(verifies).toHaveLength(6);
		const refused = await mint(e, { ip: "203.0.113.9" });
		expect(await refused.json()).toEqual({ error: "rate_limited" });
	});

	test("rejects simple POSTs without spending quota or verifying a challenge", async () => {
		using _ = siteverify();
		const e = env({ VOICE_RATE_LIMIT: limiter(1) });
		for (const contentType of [
			null,
			"text/plain",
			"application/x-www-form-urlencoded",
			"multipart/form-data",
			"application/jsonp",
		]) {
			const res = await mint(e, { contentType });
			expect(res.status).toBe(415);
			expect(res.headers.get("Cache-Control")).toBe("no-store");
		}
		expect(verifies).toHaveLength(0);
		expect((await mint(e)).status).toBe(200);
	});

	test("refuses a successful Turnstile response without the request hostname", async () => {
		for (const hostname of [null, "", false, "other.example", "other.moq.dev"]) {
			using _ = siteverify(hostname);
			const res = await mint(env());
			expect(res.status).toBe(403);
			expect(await res.json()).toEqual({ error: "challenge" });
		}
	});

	test("configured Turnstile hostnames replace the request hostname and match exactly", async () => {
		const allowed = { VOICE_TURNSTILE_HOSTNAMES: "proxy.example, Test.Example" };
		for (const hostname of ["proxy.example", "test.example"]) {
			using _ = siteverify(hostname);
			expect((await mint(env(allowed))).status).toBe(200);
		}
		for (const hostname of ["moq.dev", "sub.test.example", null]) {
			using _ = siteverify(hostname);
			expect((await mint(env(allowed))).status).toBe(403);
		}
	});

	test("invalid bindings fail before reading the IP, rate limiting or verifying a challenge", async () => {
		using _ = siteverify();
		using log = spyOn(console, "error").mockImplementation(() => {});
		const bad: Partial<Env>[] = [
			{ VOICE_PROJECT: undefined },
			{ VOICE_PROJECT: "/" },
			{ VOICE_PROJECT: "a/**" },
			{ VOICE_KEY: undefined },
			{ VOICE_KEY: "bad JWK" },
			{ VOICE_KEY: JSON.stringify(Auth.Key.public(key)) },
			{ VOICE_KEY: JSON.stringify({ ...key, scope: { root: "other" } }) },
			{ TURNSTILE_SECRET_KEY: undefined },
			{ TURNSTILE_SECRET_KEY: " " },
			{ VOICE_TURNSTILE_HOSTNAMES: "" },
			{ VOICE_TURNSTILE_HOSTNAMES: "moq.dev, *.example" },
			{ VOICE_TURNSTILE_HOSTNAMES: "https://moq.dev" },
			{ VOICE_RATE_LIMIT: undefined },
			{ VOICE_RATE_LIMIT: {} as Env["VOICE_RATE_LIMIT"] },
		];
		const limit = limiter(1);
		for (const overrides of bad) {
			const res = await mint(env({ VOICE_RATE_LIMIT: limit, ...overrides }), { ip: "" });
			expect(res.status).toBe(503);
			expect(await res.json()).toEqual({ error: "unconfigured" });
			expect(log.mock.calls.at(-1)?.[0]).toContain(Object.keys(overrides)[0]);
		}
		expect(verifies).toHaveLength(0);
		expect((await mint(env({ VOICE_RATE_LIMIT: limit }))).status).toBe(200);
	});

	test("trims the challenge and refuses missing IPs or unavailable rate limits before verification", async () => {
		using _ = siteverify();
		const e = env({ VOICE_RATE_LIMIT: limiter(1) });
		const missing = await mint(e, { ip: null });
		expect(missing.status).toBe(503);
		expect(missing.headers.get("Cache-Control")).toBe("no-store");
		expect(await missing.json()).toEqual({ error: "unconfigured" });
		const failed = await mint(
			env({
				VOICE_RATE_LIMIT: {
					limit: async () => {
						throw new Error("down");
					},
				},
			}),
		);
		expect(failed.status).toBe(503);
		expect(await failed.json()).toEqual({ error: "unavailable" });
		expect(verifies).toHaveLength(0);
		expect((await mint(e, { challenge: `  ${PASS} ` })).status).toBe(200);
		expect(verifies[0].get("response")).toBe(PASS);
	});

	test("siteverify timeout aborts the request and refuses the ticket", async () => {
		const manual = new Manual();
		const installed = manual.install();
		const started = Promise.withResolvers<AbortSignal>();
		using _ = spyOn(globalThis, "fetch").mockImplementation((async (_url: string, init: RequestInit) => {
			const signal = init.signal;
			if (!signal) throw new Error("missing deadline");
			started.resolve(signal);
			return new Promise<Response>((_, reject) => signal.addEventListener("abort", () => reject(signal.reason)));
		}) as typeof fetch);
		try {
			const pending = mint(env());
			const signal = await started.promise;
			await manual.advance(Duration.millis(4999));
			expect(signal.aborted).toBe(false);
			await manual.advance(Duration.millis(1));
			expect(signal.aborted).toBe(true);
			const res = await pending;
			expect(res.status).toBe(502);
			expect(res.headers.get("Cache-Control")).toBe("no-store");
			expect(await res.json()).toEqual({ error: "unavailable" });
		} finally {
			installed.close();
		}
	});

	test("answers only POST", async () => {
		const res = await mint(env(), { method: "GET" });
		expect(res.status).toBe(405);
		expect(res.headers.get("Allow")).toBe("POST");
		expect(res.headers.get("Cache-Control")).toBe("no-store");
	});
});

describe("address", () => {
	test("keys IPv4 by address and IPv6 by its /64", () => {
		expect(address("203.0.113.7")).toBe("203.0.113.7");
		expect(address("2001:db8:1:2::1")).toBe("2001:db8:1:2::/64");
		expect(address("2001:0db8:0001:0002:aaaa:bbbb:cccc:dddd")).toBe("2001:db8:1:2::/64");
		expect(address("2001:db8::1")).toBe("2001:db8:0:0::/64");
		expect(address("::1")).toBe("0:0:0:0::/64");
	});

	test("mapped IPv4 shares only the native address's bucket", () => {
		expect(address("::ffff:203.0.113.7")).toBe("203.0.113.7");
		expect(address("::FFFF:cb00:7107")).toBe("203.0.113.7");
		expect(address("0:0:0:0:0:ffff:cb00:7108")).toBe("203.0.113.8");
		expect(address("::ffff:0:0")).toBe("0.0.0.0");
		expect(address("2001:db8::ffff:cb00:7107")).toBe("2001:db8:0:0::/64");
	});

	test("malformed IPv6 never yields a key", () => {
		for (const ip of ["1::2::3", "1:2:3:4:5:6:7:8:9", "1:2:3", "::ffff:256.0.0.1", "::gg", "12345::", ":::"]) {
			expect(() => address(ip)).toThrow("Invalid IPv6");
		}
	});
});
