// Hostile token requests against a real signer. The seed is fixed so CI is deterministic; stress with
// FUZZ_CASES and FUZZ_SEED.

import { expect, spyOn, test } from "bun:test";
import * as Auth from "@moq/auth";
import * as fc from "fast-check";
import * as Voice from "../src/lib";
import worker from "./index";

type Env = Parameters<typeof worker.fetch>[1];

fc.configureGlobal({ seed: Number(process.env.FUZZ_SEED ?? 1), numRuns: Number(process.env.FUZZ_CASES ?? 300) });

const PROJECT = "pvoicetest";
const TURNSTILE = "turnstile-secret-canary";
const CANARY = "canary-token-never-echo";
const PASS = "passes-the-challenge";
const key = await Auth.Key.generate("ES256");
const bindings: Env = {
	VOICE_PROJECT: PROJECT,
	VOICE_KEY: JSON.stringify(key),
	TURNSTILE_SECRET_KEY: TURNSTILE,
	VOICE_RATE_LIMIT: { limit: async () => ({ success: true }) },
	ASSETS: { fetch: async () => new Response("the site") },
};
// The private scalar itself, not just its JWK: a parser error could quote either.
const SECRETS = [bindings.VOICE_KEY as string, (key as unknown as { d: string }).d, TURNSTILE, CANARY];

type Failure = "network" | "non-json" | "sign" | number;

/** Runs `request` against a Turnstile answering `verdict`, returning everything it exposed and did. */
async function observe(request: Request, env: Env, verdict: unknown, failure?: Failure) {
	using error = spyOn(console, "error").mockImplementation(() => {});
	using warn = spyOn(console, "warn").mockImplementation(() => {});
	using log = spyOn(console, "log").mockImplementation(() => {});
	using sign = spyOn(crypto.subtle, "sign");
	if (failure === "sign") sign.mockRejectedValueOnce(new Error(CANARY));
	using verify = spyOn(globalThis, "fetch").mockImplementation((async () => {
		if (failure === "network") throw new Error(CANARY);
		if (failure === "non-json") return new Response(CANARY);
		return Response.json(verdict, { status: typeof failure === "number" ? failure : 200 });
	}) as unknown as typeof fetch);
	const response = await worker.fetch(request, env);
	const body = await response.text();
	const headers = JSON.stringify([...response.headers]);
	const logs = [error, warn, log].flatMap((spy) => spy.mock.calls.flat().map((arg) => Bun.inspect(arg)));
	return {
		response,
		body,
		exposed: [body, headers, ...logs].join("\n"),
		signed: sign.mock.calls.length,
		verified: verify.mock.calls.length,
	};
}

const text = fc.string({ unit: "binary", maxLength: 20 });
const path = fc.oneof(
	{ weight: 8, arbitrary: fc.constant("/voice/token") },
	{
		weight: 2,
		arbitrary: fc.constantFrom(
			..."/voice/token/ //voice/token /voice//token /voice/%74oken /voice%2Ftoken /Voice/token /voice/token/.. /voice/token;a /voice/token%00 /voice/x/../token /voice/./token /voice/%2e%2e/voice/token".split(
				" ",
			),
		),
	},
	{ weight: 1, arbitrary: text.map((part) => `/voice/${part.replaceAll(/[?#]/g, "")}`) },
);
const challenge = fc.oneof(
	{ weight: 6, arbitrary: fc.constant(PASS as unknown) },
	{ weight: 3, arbitrary: fc.anything() },
	{ weight: 1, arbitrary: fc.constantFrom(" ", "\n\t", "  \u00a0") },
	{ weight: 1, arbitrary: fc.integer({ min: 2040, max: 9000 }).map((length) => "x".repeat(length)) },
);
const body = fc.oneof(
	{ weight: 6, arbitrary: challenge.map((challenge) => JSON.stringify({ challenge })) },
	{ weight: 1, arbitrary: fc.json() },
	{ weight: 1, arbitrary: text },
);
const contentType = fc.oneof(
	{ weight: 6, arbitrary: fc.constantFrom("application/json", "Application/JSON; charset=utf-8") },
	fc.constantFrom("text/plain", "application/jsonp", "multipart/form-data; boundary=x", "text/plain, application/json"),
);
const verdict = fc.oneof(
	{ weight: 6, arbitrary: fc.constant({ success: true, hostname: "moq.dev" } as unknown) },
	fc.record({ success: fc.anything(), hostname: fc.constantFrom("moq.dev", "evil.example") }),
	fc.record({ success: fc.constant(true), hostname: fc.anything() }),
	fc.jsonValue(),
);
const method = fc.oneof({ weight: 8, arbitrary: fc.constant("POST") }, fc.constantFrom("GET", "PUT", "DELETE"));

/** The challenge `body` carries, if the Worker may send it to Turnstile. */
function challengeOf(body: string): string | undefined {
	let value: unknown;
	try {
		// As the Worker receives it: UTF-8, so lone surrogates are already replaced and a BOM is dropped.
		value = JSON.parse(new TextDecoder().decode(new TextEncoder().encode(body)));
	} catch {
		return undefined;
	}
	const challenge = (value as { challenge?: unknown } | null)?.challenge;
	return typeof challenge === "string" && challenge.length <= 2048 ? challenge.trim() || undefined : undefined;
}

test("a hostile request mints one fresh call after Turnstile, or not at all", async () => {
	const seen = { minted: 0, refused: 0, fallback: 0 };
	await fc.assert(
		fc.asyncProperty(path, method, contentType, body, verdict, async (path, method, contentType, body, verdict) => {
			const url = `https://moq.dev${path}?jwt=${CANARY}#jwt=${CANARY}`;
			const request = new Request(url, {
				method,
				headers: { "CF-Connecting-IP": "203.0.113.7", "Content-Type": contentType },
				body: method === "GET" ? undefined : new TextEncoder().encode(body),
			});
			const { response, body: answer, exposed, signed, verified } = await observe(request, bindings, verdict);
			for (const secret of SECRETS) expect(exposed).not.toContain(secret);

			if (new URL(url).pathname !== "/voice/token") {
				seen.fallback++;
				expect([answer, signed, verified]).toEqual(["the site", 0, 0]);
				return;
			}
			expect(response.headers.get("Cache-Control")).toBe("no-store");
			const status =
				method !== "POST"
					? 405
					: !/^application\/json(;|$)/i.test(contentType)
						? 415
						: challengeOf(body) === undefined
							? 403
							: undefined;
			if (status !== undefined) {
				seen.refused++;
				expect([response.status, signed, verified]).toEqual([status, 0, 0]);
				return;
			}
			expect(verified).toBe(1);
			const answered = JSON.parse(JSON.stringify(verdict)) as { success?: unknown; hostname?: unknown } | null;
			if (
				answered?.success !== true ||
				typeof answered.hostname !== "string" ||
				answered.hostname.toLowerCase() !== "moq.dev"
			) {
				seen.refused++;
				expect([response.status, signed]).toEqual([403, 0]);
				return;
			}
			seen.minted++;
			expect([response.status, signed]).toEqual([200, 1]);
			const ticket = Voice.parseTicket(JSON.parse(answer), PROJECT);
			const claims = await Auth.Key.verify(Auth.Key.public(key), ticket.token);
			expect(claims.root).toBe(PROJECT);
			expect(claims.publish).toEqual([Voice.caller(ticket.id)]);
			expect((claims.subscribe as string[]).toSorted()).toEqual([Voice.agent(ticket.id), Voice.STATUS].toSorted());
			const other = Voice.parseSessionId("0123456789abcdef");
			for (const outside of [`${PROJECT}x`, `${PROJECT}/${Voice.caller(other)}`, `${PROJECT}/${Voice.agent(other)}`]) {
				expect(() => Auth.Claims.authorize(claims, outside)).toThrow();
			}
			const top = Auth.Claims.authorize(claims, "");
			for (const outside of ["", PROJECT, `${PROJECT}/voice`, `${PROJECT}/viewer`, `${PROJECT}/viewer/voice`]) {
				expect(top.publish.matches(outside)).toBe(false);
				expect(top.subscribe.matches(outside)).toBe(false);
			}
		}),
	);
	// A generator that stopped reaching any outcome would prove nothing.
	for (const count of Object.values(seen)) expect(count).toBeGreaterThan(0);
});

test("a broken binding fails closed without quoting itself", async () => {
	const jwk = JSON.parse(bindings.VOICE_KEY as string);
	const junk = text.map((text) => `${CANARY}${text}`);
	const broken: fc.Arbitrary<Partial<Env>> = fc.oneof(
		junk.map((VOICE_KEY) => ({ VOICE_KEY })),
		junk.map((junk) => ({ VOICE_KEY: `${bindings.VOICE_KEY}${junk}` })),
		junk.map((d) => ({ VOICE_KEY: JSON.stringify({ ...jwk, d, alg: d }) })),
		fc.constant({ VOICE_KEY: JSON.stringify({ ...jwk, scope: { root: CANARY } }) }),
		junk.map((project) => ({ VOICE_PROJECT: `${project}/**` })),
		fc
			.constantFrom("", "/", "..", "a/../b", "%2e%2e", "a?b", "a#b", "a\\b")
			.map((VOICE_PROJECT) => ({ VOICE_PROJECT })),
		junk.map((host) => ({ VOICE_TURNSTILE_HOSTNAMES: `*.${host}` })),
	);
	await fc.assert(
		fc.asyncProperty(broken, async (overrides) => {
			const request = new Request("https://moq.dev/voice/token", {
				method: "POST",
				headers: { "CF-Connecting-IP": "203.0.113.7", "Content-Type": "application/json" },
				body: JSON.stringify({ challenge: PASS }),
			});
			const env = { ...bindings, ...overrides };
			const { response, exposed, signed, verified } = await observe(request, env, {
				success: true,
				hostname: "moq.dev",
			});
			expect([response.status, signed, verified]).toEqual([503, 0, 0]);
			for (const secret of SECRETS) expect(exposed).not.toContain(secret);
		}),
	);
});

test("Turnstile and signing failures never return a token or expose upstream diagnostics", async () => {
	const failure = fc.oneof(
		fc.integer({ min: 400, max: 599 }),
		fc.constantFrom("network" as const, "non-json" as const, "sign" as const),
	);
	await fc.assert(
		fc.asyncProperty(failure, async (mode) => {
			const request = new Request("https://moq.dev/voice/token", {
				method: "POST",
				headers: { "CF-Connecting-IP": "203.0.113.7", "Content-Type": "application/json" },
				body: JSON.stringify({ challenge: PASS }),
			});
			const { response, body, exposed, signed, verified } = await observe(
				request,
				bindings,
				{ success: true, hostname: "moq.dev", detail: CANARY },
				mode,
			);
			expect(verified).toBe(1);
			expect(signed).toBe(mode === "sign" ? 1 : 0);
			expect(response.status).toBe(mode === "sign" ? 503 : 502);
			expect(response.headers.get("Cache-Control")).toBe("no-store");
			expect(JSON.parse(body)).toEqual({ error: mode === "sign" ? "unconfigured" : "unavailable" });
			for (const secret of SECRETS) expect(exposed).not.toContain(secret);
		}),
	);
});
