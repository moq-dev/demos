import { Wall, wall } from "@moq/clock";
import type { Broadcast } from "./broadcast";

export interface TryWatch {
	project: "try";
	broadcast: string;
	watchToken: string;
	expiresAt: Wall;
}

export interface TryToken extends TryWatch {
	publishToken: string;
}

const BROADCAST = /^[0123456789abcdefghjkmnpqrstvwxyz]{10}\.hang$/;

export function isBroadcast({ project, name }: Broadcast): boolean {
	return project === "try" && BROADCAST.test(name);
}

/** A temporary failure from the try service that is safe to retry. */
export class Unavailable extends Error {}

async function request(
	api: string,
	route: "token" | "watch",
	broadcast?: string,
	signal?: AbortSignal,
): Promise<TryToken | TryWatch> {
	const response = await fetch(new URL(`/v1/try/${route}`, api), {
		signal,
		method: "POST",
		credentials: "omit",
		headers: { "Content-Type": "application/json" },
		body: JSON.stringify(broadcast === undefined ? {} : { broadcast }),
	}).catch((error: unknown) => {
		if (signal?.aborted) throw error;
		throw new Unavailable("Try service unreachable.");
	});
	if (response.status === 429 || response.status >= 500)
		throw new Unavailable(`Try credentials refused (${response.status}).`);
	if (!response.ok) throw new Error(`Try credentials refused (${response.status}).`);
	let parsed: unknown;
	try {
		parsed = await response.json();
	} catch {
		throw new Unavailable("Try service returned invalid credentials.");
	}
	const token = typeof parsed === "object" && parsed !== null ? (parsed as Record<string, unknown>) : {};
	// biome-ignore lint/style/noRestrictedGlobals: parses a timestamp without reading the time
	const expiresAt = typeof token?.expiresAt === "string" ? Date.parse(token.expiresAt) : Number.NaN;
	if (
		token?.project !== "try" ||
		typeof token.broadcast !== "string" ||
		!BROADCAST.test(token.broadcast) ||
		(broadcast !== undefined && token.broadcast !== broadcast) ||
		typeof token.watchToken !== "string" ||
		!token.watchToken.trim() ||
		!Number.isFinite(expiresAt) ||
		expiresAt <= wall().asUnixMillis() ||
		(route === "token" && (typeof token.publishToken !== "string" || !token.publishToken))
	)
		throw new Error("Invalid try credentials.");
	return { ...token, expiresAt: Wall.unixMillis(expiresAt) } as TryToken | TryWatch;
}

export async function publish(api: string): Promise<TryToken> {
	return (await request(api, "token")) as TryToken;
}

/** Return the expiry as well as the credential for long-lived players. */
export async function watchToken(api: string, broadcast: Broadcast, signal?: AbortSignal): Promise<TryWatch> {
	if (!isBroadcast(broadcast)) throw new Error("Invalid try broadcast.");
	return request(api, "watch", broadcast.name, signal);
}

/** Mint only for our configured relay; never send a platform credential to an override. */
export async function watch(api: string, broadcast: Broadcast, params: URLSearchParams): Promise<URLSearchParams> {
	const result = new URLSearchParams(params);
	if (broadcast.project !== "try" || params.has("jwt") || params.has("relay") || params.has("cloudflare"))
		return result;
	const token = await watchToken(api, broadcast);
	result.set("jwt", token.watchToken);
	return result;
}

export function isRetryable(error: unknown): boolean {
	return error instanceof Unavailable;
}
