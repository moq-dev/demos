// POST /voice/token: one /voice call's relay token. A caller passes Turnstile and a per-address
// rate limit, and gets a fresh session id with a short JWT on the voice demo's relay project that
// publishes only its caller broadcast and watches only that call's agent reply and the status.

import * as Auth from "@moq/auth";
import { Duration, timeoutSignal, wall } from "@moq/clock";
import * as Voice from "../src/lib.ts";

export interface VoiceEnv {
	/** The voice demo's relay project, the token root. Unset where the demo isn't set up. */
	VOICE_PROJECT?: string;
	/** A signing key on that project, as a JWK. A secret. */
	VOICE_KEY?: string;
	/** The moq.dev Turnstile widget's secret key. A secret. */
	TURNSTILE_SECRET_KEY?: string;
	/** Comma-separated exact widget hostnames for proxies or test keys. Defaults to the request hostname. */
	VOICE_TURNSTILE_HOSTNAMES?: string;
	/** Cloudflare's rate limiting binding, keyed per address. */
	VOICE_RATE_LIMIT: { limit: (options: { key: string }) => Promise<{ success: boolean }> };
}

const SITEVERIFY = "https://challenges.cloudflare.com/turnstile/v0/siteverify";

// Turnstile tokens are at most 2048 characters.
const MAX_CHALLENGE = 2048;

export async function ticket(request: Request, env: VoiceEnv): Promise<Response> {
	if (request.method !== "POST")
		return new Response(null, { status: 405, headers: { Allow: "POST", "Cache-Control": "no-store" } });
	// Requiring JSON forces a browser preflight across origins. Reject simple POSTs before charging quota.
	const mediaType = request.headers.get("Content-Type")?.split(";")[0].trim().toLowerCase();
	if (mediaType !== "application/json") {
		return new Response(null, { status: 415, headers: { "Cache-Control": "no-store" } });
	}

	const { VOICE_PROJECT, VOICE_KEY, TURNSTILE_SECRET_KEY: secret, VOICE_RATE_LIMIT: limiter } = env;
	if (!VOICE_PROJECT) return unconfigured("VOICE_PROJECT");
	let project: string;
	try {
		project = Voice.normalizeProject(VOICE_PROJECT);
	} catch {
		return unconfigured("VOICE_PROJECT");
	}
	if (!VOICE_KEY) return unconfigured("VOICE_KEY");
	let key: Auth.Key;
	try {
		key = Auth.Key.parse(VOICE_KEY);
	} catch {
		// Parser errors can include secret key material.
		return unconfigured("VOICE_KEY");
	}
	if (!key.key_ops.includes("sign") || (key.kty !== "oct" && !key.d)) return unconfigured("VOICE_KEY");
	if (typeof secret !== "string" || !secret.trim()) return unconfigured("TURNSTILE_SECRET_KEY");
	if (typeof limiter?.limit !== "function") return unconfigured("VOICE_RATE_LIMIT");

	const allowed = env.VOICE_TURNSTILE_HOSTNAMES;
	let hostnames = [new URL(request.url).hostname];
	if (allowed !== undefined) {
		if (typeof allowed !== "string") return unconfigured("VOICE_TURNSTILE_HOSTNAMES");
		hostnames = allowed.split(",").map((host) => host.trim().toLowerCase());
		if (hostnames.some((host) => !host || host.includes("*") || URL.parse(`https://${host}`)?.hostname !== host)) {
			return unconfigured("VOICE_TURNSTILE_HOSTNAMES");
		}
	}

	const id = Voice.sessionId();
	const claims = {
		root: project,
		publish: [Voice.caller(id)],
		subscribe: [Voice.agent(id), Voice.STATUS],
	};
	if (key.scope && !Auth.Scope.allows(key.scope, claims)) return unconfigured("VOICE_KEY");

	// Cloudflare sets this on every request; a Worker without it is misconfigured.
	const ip = request.headers.get("CF-Connecting-IP");
	if (!ip) return refuse("unconfigured", 503);
	try {
		if (!(await limiter.limit({ key: address(ip) })).success) return refuse("rate_limited", 429);
	} catch {
		return refuse("unavailable", 503);
	}

	const body: unknown = await request.json().catch(() => undefined);
	const challenge = (body as { challenge?: unknown } | undefined)?.challenge;
	if (typeof challenge !== "string" || challenge.length > MAX_CHALLENGE || !challenge.trim())
		return refuse("challenge", 403);

	const form = new FormData();
	form.set("secret", secret);
	form.set("response", challenge.trim());
	form.set("remoteip", ip);
	const done = new AbortController();
	let result: { success?: unknown; hostname?: unknown } | null;
	try {
		const signal = timeoutSignal(Duration.secs(5), { signal: done.signal });
		const verified = await fetch(SITEVERIFY, { method: "POST", body: form, signal });
		if (!verified.ok) return refuse("unavailable", 502);
		result = await verified.json();
	} catch {
		return refuse("unavailable", 502);
	} finally {
		done.abort();
	}
	if (
		result?.success !== true ||
		typeof result.hostname !== "string" ||
		!result.hostname ||
		!hostnames.includes(result.hostname.toLowerCase())
	) {
		return refuse("challenge", 403);
	}

	let token: string;
	try {
		token = await Auth.Key.sign(key, {
			...claims,
			expires: Math.floor(wall().asUnixMillis() / 1000) + Voice.TOKEN_SECS,
		});
	} catch {
		// Signing errors may contain private key material.
		return unconfigured("VOICE_KEY");
	}
	const ticket: Voice.Ticket = { project, id, token };
	return Response.json(ticket, { headers: { "Cache-Control": "no-store" } });
}

function refuse(error: Voice.Refusal, status: number): Response {
	return Response.json({ error }, { status, headers: { "Cache-Control": "no-store" } });
}

function unconfigured(binding: keyof VoiceEnv): Response {
	console.error(`voice: missing or invalid ${binding}`);
	return refuse("unconfigured", 503);
}

// IPv6 hosts share their /64. Mapped IPv4 addresses instead share the native IPv4 bucket.
export function address(ip: string): string {
	if (!ip.includes(":")) return ip;
	// The URL parser validates IPv6 and canonicalizes dotted tails and leading zeroes.
	const url = /^[a-f\d:.]+$/i.test(ip) && URL.parse(`http://[${ip}]/`);
	if (!url) throw new Error("Invalid IPv6 address.");
	const host = url.hostname.slice(1, -1);
	const mapped = /^::ffff:([a-f\d]+):([a-f\d]+)$/.exec(host);
	if (mapped) {
		const high = Number.parseInt(mapped[1], 16);
		const low = Number.parseInt(mapped[2], 16);
		return [high >> 8, high & 255, low >> 8, low & 255].join(".");
	}
	const [head, tail] = host.split("::");
	const left = head ? head.split(":") : [];
	const right = tail ? tail.split(":") : [];
	const groups = [...left, ...Array(8 - left.length - right.length).fill("0"), ...right];
	return `${groups.slice(0, 4).join(":")}::/64`;
}
