import * as MoqAuth from "@moq/auth";
import { wall } from "@moq/clock";
import * as Moq from "@moq/net";
import * as Protocol from "../src/protocol";

// Seconds a room token admits its holder; the app renews it on the live session at half of that. Short, so a leaked
// token soon stops working, yet the other half must outlast a hidden tab's timers, held back by up to a minute.
export const LIFETIME = 10 * 60;

// Seconds an external tool's tokens admit it. Longer than LIFETIME, since OBS and the CLI cannot renew and the
// relay ends a session once its token expires, yet short enough that a leaked token soon stops working.
export const EXTERNAL_LIFETIME = 4 * 60 * 60;

/** The relay tokens are signed for: its URL, the path every room lives beneath, and its secret key. */
export type Relay = Record<"RELAY_SECRET" | "RELAY_PREFIX" | "RELAY_URL", string>;

/** Answers room token POSTs, or nothing for any other request. */
export async function route(request: Request, env: Relay): Promise<Response | undefined> {
	const url = new URL(request.url);
	const [, name, action] = /^\/room\/([^/]+)\/(join|watch|external)$/.exec(url.pathname) ?? [];
	if (request.method !== "POST" || name === undefined) return undefined;

	// Room token routes need no cookies or cross-site callers. Refuse cross-site browser requests before signing.
	const fetchSite = request.headers.get("Sec-Fetch-Site");
	if (fetchSite !== null && fetchSite !== "same-origin" && fetchSite !== "none") {
		return new Response("Cross-site request", { status: 403 });
	}
	const origin = request.headers.get("Origin");
	if (origin !== null && origin !== url.origin) {
		return new Response("Cross-site request", { status: 403 });
	}

	const room = decode(name);
	if (room === undefined || !Protocol.isValidRoom(room)) return new Response(Protocol.ROOM_NAME_ERROR, { status: 400 });

	let path: string | undefined;
	if (action === "join") {
		// Ignore unknown fields so older and newer tabs can share a Worker during a deploy.
		const body: unknown = await request.json().catch(() => undefined);
		if (typeof body !== "object" || body === null || Array.isArray(body))
			return new Response("Expected a JSON object", { status: 400 });
		const secret = "secret" in body ? body.secret : undefined;
		if (secret !== undefined && !Protocol.isSecret(secret))
			return new Response("Expected a secret of 32 base64url bytes", { status: 400 });
		path = secret === undefined ? `guest/${crypto.randomUUID()}` : await guest(secret, room);
	}

	// Read the lazy dev key outside the signer so Vite can explain how to create a missing file.
	const { RELAY_URL, RELAY_PREFIX, RELAY_SECRET } = env;
	const bindings = { RELAY_URL, RELAY_PREFIX, RELAY_SECRET };
	try {
		const tokens =
			action === "external"
				? await external(bindings, room)
				: path === undefined
					? await watch(bindings, room)
					: await join(bindings, room, path);
		return Response.json(tokens, { headers: { "Cache-Control": "no-store" } });
	} catch (error) {
		// Log only the binding name, never key material or raw signer errors.
		console.error(
			error instanceof InvalidBinding
				? `Invalid ${error.message}`
				: "Relay signing failed. Check RELAY_SECRET and its scope.",
		);
		return new Response("Relay signing is unavailable", {
			status: 503,
			headers: { "Content-Type": "text/plain; charset=utf-8" },
		});
	}
}

// The path segment as text, unless its escapes are malformed.
function decode(segment: string): string | undefined {
	try {
		return decodeURIComponent(segment);
	} catch {
		return undefined;
	}
}

// The guest identity a tab's secret holds in `room`: stable for that tab, unlinkable across rooms, and unguessable
// from the path, which the whole room sees.
export async function guest(secret: string, room: string): Promise<string> {
	// The secret's fixed length keeps the concatenation unambiguous.
	const digest = await crypto.subtle.digest("SHA-256", new TextEncoder().encode(secret + room));
	return `guest/${Protocol.base64url(new Uint8Array(digest))}`;
}

class InvalidBinding extends Error {}

// RELAY_URL may include a deployment base path. Only the prefix and room form the MoQ grant root.
function parseRelayEnv(env: Relay, room: Protocol.RoomName) {
	let binding: keyof Relay = "RELAY_URL";
	try {
		const url = new URL(Protocol.relayUrl.parse(env.RELAY_URL));
		binding = "RELAY_PREFIX";
		const prefix = Moq.Path.from(env.RELAY_PREFIX);
		if (
			!prefix ||
			!Moq.Path.parts(prefix).every((part) => part !== "." && part !== ".." && /^[A-Za-z0-9._~-]+$/.test(part))
		) {
			throw new Error("Invalid relay prefix");
		}
		const root = Moq.Path.from(prefix, room);
		url.pathname = `${url.pathname.replace(/\/+$/, "")}/${root}`;
		binding = "RELAY_SECRET";
		const key = MoqAuth.Key.parse(env.RELAY_SECRET);
		return { relay: url.href, root, key };
	} catch {
		throw new InvalidBinding(binding);
	}
}

// Grants watching the whole room and publishing only beneath `path`.
export async function join(env: Relay, room: string, path: string): Promise<Protocol.Grant> {
	if (!Protocol.isParticipantPath(path)) throw new Error("Invalid participant path");
	const target = parseRelayEnv(env, Protocol.parseRoomName(room));
	const token = await sign(target, { subscribe: [""], publish: [path] }, LIFETIME);
	return { relay: target.relay, path, token, lifetime: LIFETIME };
}

// No identity or publish grant, including for presence. The room itself is the token root.
async function watch(env: Relay, room: Protocol.RoomName): Promise<Protocol.Grant> {
	const target = parseRelayEnv(env, room);
	const token = await sign(target, { subscribe: [""] }, LIFETIME);
	return { relay: target.relay, token, lifetime: LIFETIME };
}

// Mints an identity no participant holds, so the publish token can never stream as anyone else.
// Uncapped like a participant's: the released relay refuses a grant with a `rate` over WebSocket, OBS's fallback.
async function external(env: Relay, room: Protocol.RoomName): Promise<Protocol.External> {
	const target = parseRelayEnv(env, room);
	const path = `external/${crypto.randomUUID()}`;
	return {
		relay: target.relay,
		path,
		publish: await sign(target, { publish: [path] }, EXTERNAL_LIFETIME),
		subscribe: await sign(target, { subscribe: [""] }, EXTERNAL_LIFETIME),
		lifetime: EXTERNAL_LIFETIME,
	};
}

async function sign(
	{ root, key }: ReturnType<typeof parseRelayEnv>,
	grants: Pick<MoqAuth.Claims, "publish" | "subscribe">,
	lifetime: number,
): Promise<string> {
	const expires = Math.floor(wall().asUnixMillis() / 1000) + lifetime;
	return await MoqAuth.Key.sign(key, { root, ...grants, expires });
}
