// Hostile room requests against a real signer. The seed is fixed so CI is deterministic; stress with
// FUZZ_CASES and FUZZ_SEED.

import { expect, spyOn, test } from "bun:test";
import * as MoqAuth from "@moq/auth";
import * as fc from "fast-check";
import { isValidRoom, parseExternal, parseGrant, parseWatch } from "../src/protocol";
import worker from "./index";

fc.configureGlobal({ seed: Number(process.env.FUZZ_SEED ?? 1), numRuns: Number(process.env.FUZZ_CASES ?? 300) });

const PREFIX = "hang/live";
const CANARY = "canary-token-never-echo";
const key = await MoqAuth.Key.generate("HS256");
const env = {
	RELAY_SECRET: JSON.stringify(key),
	RELAY_PREFIX: PREFIX,
	RELAY_URL: "https://relay.example/base",
	ASSETS: { fetch: async () => new Response("the app") },
};
// The key itself, not just its JWK: a parser error could quote either.
const SECRETS = [env.RELAY_SECRET, (key as unknown as { k: string }).k];

/** Runs `request`, returning everything it exposed and how many tokens it signed. */
async function observe(request: Request, bindings = env) {
	using error = spyOn(console, "error").mockImplementation(() => {});
	using warn = spyOn(console, "warn").mockImplementation(() => {});
	using log = spyOn(console, "log").mockImplementation(() => {});
	using sign = spyOn(crypto.subtle, "sign");
	const response = await worker.fetch(request, bindings);
	const body = await response.text();
	const headers = JSON.stringify([...response.headers]);
	const logs = [error, warn, log].flatMap((spy) => spy.mock.calls.flat().map((arg) => Bun.inspect(arg)));
	return { response, body, exposed: [body, headers, ...logs].join("\n"), signed: sign.mock.calls.length };
}

const hostile = fc.oneof(
	fc.constantFrom(
		..."., ..,%2e,%2E%2e,.%2e,%2f,a%2Fb,%5c,%00,%0a,%,%zz,%c0%af,%ff,*,**,%2a,a%2F..%2F..,;,@,:,friends%20,%u002e".split(
			",",
		),
	),
	fc.string({ unit: "binary", maxLength: 12 }),
	fc.string({ unit: "binary", maxLength: 12 }).map((text) => encodeURIComponent(text.toWellFormed())),
	fc.string({ unit: fc.constantFrom(..."./%2eEfF5c*\\ \t\n\0"), maxLength: 12 }),
	fc.integer({ min: 95, max: 5000 }).map((length) => "a".repeat(length)),
);
const valid = fc.stringMatching(/^[A-Za-z0-9._-]{1,20}$/);
const segment = fc.oneof({ weight: 2, arbitrary: valid }, { weight: 3, arbitrary: hostile });
const action = fc.oneof({ weight: 8, arbitrary: fc.constantFrom("join", "watch", "external") }, hostile);
const path = fc.oneof(
	{ weight: 6, arbitrary: fc.tuple(segment, action).map(([room, action]) => `/room/${room}/${action}`) },
	{ weight: 1, arbitrary: fc.array(segment, { maxLength: 5 }).map((parts) => `/${parts.join("/")}`) },
	{ weight: 1, arbitrary: fc.tuple(segment, segment).map(([a, b]) => `/room/${a}/${b}/join`) },
);
const guest = fc.uint8Array({ minLength: 32, maxLength: 32 }).map((bytes) => Buffer.from(bytes).toString("base64url"));
const goodBody = fc.oneof(
	fc.constant({}),
	guest.map((secret) => ({ secret })),
);
const badBody = fc.oneof(
	fc.constantFrom("", "null", "[]", "7", '"text"', "{", '{"secret":null}', '{"secret":{}}', '{"secret":""}'),
	fc.string({ unit: "binary" }).map((secret) => JSON.stringify({ secret: `${secret}!` })),
	fc.string({ unit: "binary" }).map((text) => `{{${text}`),
);
const body = fc.oneof(
	{ weight: 3, arbitrary: goodBody.map((value) => ({ ok: true, text: JSON.stringify(value) })) },
	{ weight: 1, arbitrary: badBody.map((text) => ({ ok: false, text })) },
);
const method = fc.oneof({ weight: 8, arbitrary: fc.constant("POST") }, fc.constantFrom("GET", "PUT", "DELETE"));
const headerToken = fc.stringMatching(/^[!-~](?:[ -~]{0,18}[!-~])?$/);
const fetchSite = fc.oneof(
	{ weight: 3, arbitrary: fc.constant(undefined) },
	{ weight: 3, arbitrary: fc.constantFrom("same-origin", "none") },
	{ weight: 2, arbitrary: fc.constantFrom("cross-site", "same-site", "", "SAME-ORIGIN", "None") },
	{ weight: 1, arbitrary: headerToken },
);
const originHeader = fc.oneof(
	{ weight: 3, arbitrary: fc.constant(undefined) },
	{ weight: 3, arbitrary: fc.constant("https://hang.example") },
	{
		weight: 2,
		arbitrary: fc.constantFrom(
			"http://hang.example",
			"https://hang.example:443",
			"https://hang.example/",
			"https://sub.hang.example",
			"https://hang.example.evil",
			"null",
			"",
		),
	},
	{ weight: 1, arbitrary: headerToken },
);

/** What the requested room is, read independently of the Worker's own parsing. */
function target(url: string) {
	const parts = new URL(url).pathname.split("/");
	if (parts.length !== 4 || parts[0] !== "" || parts[1] !== "room" || parts[2] === "") return undefined;
	if (parts[3] !== "join" && parts[3] !== "watch" && parts[3] !== "external") return undefined;
	let room: string | undefined;
	try {
		room = decodeURIComponent(parts[2]);
	} catch {}
	return { action: parts[3], room };
}

/** Checks that `token` reaches `room` alone, publishing only beneath `path`. */
async function confined(token: string, room: string, path: string, publish: boolean, subscribe: boolean) {
	const claims = await MoqAuth.Key.verify(key, token);
	const root = `${PREFIX}/${room}`;
	expect(claims.root).toBe(root);
	expect(claims.publish ?? []).toEqual(publish ? [path] : []);
	expect(claims.subscribe ?? []).toEqual(subscribe ? [""] : []);
	for (const outside of [`${PREFIX}/${room}x`, `${PREFIX}/other-${room}`, "hang/other", "elsewhere"]) {
		expect(() => MoqAuth.Claims.authorize(claims, outside)).toThrow();
	}
	// Seen from the very top, every grant still sits inside the room.
	const top = MoqAuth.Claims.authorize(claims, "");
	for (const outside of ["", "hang", PREFIX, `${PREFIX}/${room}x`]) {
		expect(top.publish.matches(outside)).toBe(false);
		expect(top.subscribe.matches(outside)).toBe(false);
	}
	expect(top.publish.matches(root)).toBe(false);
	expect(top.publish.matches(`${root}/${path}`)).toBe(publish);
	expect(top.subscribe.matches(root)).toBe(subscribe);
}

test("a hostile request mints for exactly its own valid room, or not at all", async () => {
	const seen = { minted: 0, refused: 0, forbidden: 0, fallback: 0 };
	await fc.assert(
		fc.asyncProperty(
			path,
			method,
			body,
			fetchSite,
			originHeader,
			fc.boolean(),
			async (path, method, body, secFetchSite, origin, token) => {
				const suffix = token ? `?jwt=${CANARY}#jwt=${CANARY}` : "";
				const url = `https://hang.example${path.replaceAll(/[?#]/g, "")}${suffix}`;
				const headers = new Headers();
				if (secFetchSite !== undefined) headers.set("Sec-Fetch-Site", secFetchSite);
				if (origin !== undefined) headers.set("Origin", origin);
				const request = new Request(url, { method, headers, body: method === "GET" ? undefined : body.text });
				const { response, body: text, exposed, signed } = await observe(request);
				for (const secret of [...SECRETS, CANARY]) expect(exposed).not.toContain(secret);

				const wanted = target(url);
				if (method !== "POST" || !wanted) {
					seen.fallback++;
					expect([text, signed]).toEqual(["the app", 0]);
					return;
				}
				const badSite = secFetchSite !== undefined && secFetchSite !== "same-origin" && secFetchSite !== "none";
				const badOrigin = origin !== undefined && origin !== "https://hang.example";
				if (badSite || badOrigin) {
					seen.forbidden++;
					expect(response.status).toBe(403);
					expect(signed).toBe(0);
					return;
				}
				const { room, action } = wanted;
				if (!isValidRoom(room) || (action === "join" && !body.ok)) {
					seen.refused++;
					expect(response.status).toBe(400);
					expect(signed).toBe(0);
					return;
				}
				seen.minted++;
				expect(response.status).toBe(200);
				expect(response.headers.get("Cache-Control")).toBe("no-store");
				expect(room).toMatch(/^[A-Za-z0-9._-]{1,100}$/);
				expect([".", ".."]).not.toContain(room);
				const relay = `https://relay.example/base/${PREFIX}/${room}`;
				if (action === "join") {
					const grant = parseGrant(JSON.parse(text));
					expect([grant.relay, signed]).toEqual([relay, 1]);
					expect(grant.path).toStartWith("guest/");
					await confined(grant.token, room, grant.path, true, true);
					const { secret } = JSON.parse(body.text);
					if (secret) expect(exposed).not.toContain(secret);
				} else if (action === "watch") {
					const grant = parseWatch(JSON.parse(text));
					expect([grant.relay, signed]).toEqual([relay, 1]);
					await confined(grant.token, room, "guest/anyone", false, true);
				} else {
					const grant = parseExternal(JSON.parse(text));
					expect([grant.relay, signed]).toEqual([relay, 2]);
					expect(grant.path).toStartWith("external/");
					await confined(grant.publish, room, grant.path, true, false);
					await confined(grant.subscribe, room, grant.path, false, true);
				}
			},
		),
	);
	// A generator that stopped reaching any outcome would prove nothing.
	for (const count of Object.values(seen)) expect(count).toBeGreaterThan(0);
});

test("cross-site Sec-Fetch-Site and Origin headers are rejected uniformly across join, watch, and external", async () => {
	const seen = {
		join: { allowed: 0, forbidden: 0 },
		watch: { allowed: 0, forbidden: 0 },
		external: { allowed: 0, forbidden: 0 },
	};
	await fc.assert(
		fc.asyncProperty(
			fc.constantFrom("join" as const, "watch" as const, "external" as const),
			fetchSite,
			originHeader,
			async (action, secFetchSite, origin) => {
				const headers = new Headers();
				if (secFetchSite !== undefined) headers.set("Sec-Fetch-Site", secFetchSite);
				if (origin !== undefined) headers.set("Origin", origin);
				const request = new Request(`https://hang.example/room/friends/${action}`, {
					method: "POST",
					headers,
					body: action === "join" ? "{}" : undefined,
				});
				const { response, exposed, signed } = await observe(request);
				for (const secret of [...SECRETS, CANARY]) expect(exposed).not.toContain(secret);
				const badSite = secFetchSite !== undefined && secFetchSite !== "same-origin" && secFetchSite !== "none";
				const badOrigin = origin !== undefined && origin !== "https://hang.example";
				if (badSite || badOrigin) {
					seen[action].forbidden++;
					expect([response.status, signed]).toEqual([403, 0]);
				} else {
					seen[action].allowed++;
					expect(response.status).toBe(200);
					expect(signed).toBe(action === "external" ? 2 : 1);
				}
			},
		),
	);
	for (const counts of Object.values(seen)) {
		expect(counts.allowed).toBeGreaterThan(0);
		expect(counts.forbidden).toBeGreaterThan(0);
	}
});

test("a valid room is one literal segment that no URL parser rewrites", () => {
	const seen = { valid: 0, invalid: 0 };
	const name = fc.oneof(valid, hostile, fc.string({ unit: fc.constantFrom(".", "-"), maxLength: 3 }));
	fc.assert(
		fc.property(name, (name) => {
			if (!isValidRoom(name)) {
				seen.invalid++;
				return;
			}
			seen.valid++;
			expect(new URL(`https://relay.example/${PREFIX}/${name}`).pathname).toBe(`/${PREFIX}/${name}`);
		}),
	);
	for (const count of Object.values(seen)) expect(count).toBeGreaterThan(0);
});

test("a broken binding fails closed without quoting itself", async () => {
	const jwk = JSON.parse(env.RELAY_SECRET);
	const text = fc.string({ unit: "binary" }).map((text) => `${CANARY}${text}`);
	const broken = fc.oneof(
		text.map((RELAY_SECRET) => ({ RELAY_SECRET })),
		text.map((junk) => ({ RELAY_SECRET: `${env.RELAY_SECRET}${junk}` })),
		text.map((junk) => ({ RELAY_SECRET: JSON.stringify({ ...jwk, [junk]: junk }).slice(0, -1) })),
		text.map((alg) => ({ RELAY_SECRET: JSON.stringify({ ...jwk, alg }) })),
		fc.constant({ RELAY_SECRET: JSON.stringify({ ...jwk, scope: { root: CANARY } }) }),
		fc.constantFrom("..", "a/../b", "**", "a b", "a?b", "").map((prefix) => ({ RELAY_PREFIX: prefix })),
		text.map((prefix) => ({ RELAY_PREFIX: `${prefix}/../*` })),
		text.map((url) => ({ RELAY_URL: `javascript:${url}` })),
	);
	await fc.assert(
		fc.asyncProperty(broken, fc.constantFrom("join", "watch", "external"), async (overrides, action) => {
			const request = new Request(`https://hang.example/room/friends/${action}`, { method: "POST", body: "{}" });
			const { response, exposed, signed } = await observe(request, { ...env, ...overrides });
			expect([response.status, signed]).toEqual([503, 0]);
			for (const secret of [...SECRETS, CANARY]) expect(exposed).not.toContain(secret);
		}),
	);
});
