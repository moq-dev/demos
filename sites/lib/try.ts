import type { Broadcast } from "./broadcast";

export interface TryWatch {
	project: "try";
	broadcast: string;
	watchToken: string;
	expiresAt: Date;
}

export interface TryToken extends TryWatch {
	publishToken: string;
}

/** The try API's wire shapes: its routes, and how `expiresAt` parses to milliseconds (NaN when it isn't that shape). */
const SHAPES = {
	/** api.kixel.wtf and api.kixel.ai, with an ISO date string. */
	v1: { routes: "/v1/try", expires: (value: unknown) => (typeof value === "string" ? Date.parse(value) : Number.NaN) },
	/** api.moq.pro, with Unix seconds. */
	legacy: { routes: "/try", expires: (value: unknown) => (typeof value === "number" ? value * 1000 : Number.NaN) },
};

/** The try API a build uses, from its `.env.<mode>`. Current builds pass the API URL directly. */
export type Api =
	| string
	| {
			/** PUBLIC_API_URL */
			url: string;
			/** An older deployment's wire shape. */
			shape: keyof typeof SHAPES;
	  };

const BROADCAST = /^[0123456789abcdefghjkmnpqrstvwxyz]{10}\.hang$/;

/** Only temporary failures can be retried without changing the source URL. */
export class Unavailable extends Error {}

async function request(
	api: Api,
	route: string,
	broadcast?: string,
	signal?: AbortSignal,
): Promise<TryToken | TryWatch> {
	const shape = typeof api === "string" ? "v1" : api.shape;
	const base = typeof api === "string" ? api : api.url;
	if (!Object.hasOwn(SHAPES, shape)) throw new Error(`Unknown try API ${shape}: expected v1 or legacy.`);
	const { routes, expires } = SHAPES[shape];
	const url = new URL(`${routes}/${route}`, base);
	const response = await fetch(url, {
		signal,
		method: "POST",
		credentials: "omit",
		headers: { "Content-Type": "application/json" },
		body: JSON.stringify(broadcast === undefined ? {} : { broadcast }),
	}).catch(() => {
		throw new Unavailable("Try service unreachable.");
	});
	if (response.status === 429 || response.status >= 500)
		throw new Unavailable(`Try credentials refused (${response.status}).`);
	if (!response.ok) throw new Error(`Try credentials refused (${response.status}).`);
	const token = await response.json();
	const expiresAt = expires(token?.expiresAt);
	if (
		token?.project !== "try" ||
		typeof token.broadcast !== "string" ||
		!BROADCAST.test(token.broadcast) ||
		(broadcast !== undefined && token.broadcast !== broadcast) ||
		typeof token.watchToken !== "string" ||
		!token.watchToken.trim() ||
		!Number.isFinite(new Date(expiresAt).getTime()) ||
		expiresAt <= Date.now() ||
		(route === "token" && (typeof token.publishToken !== "string" || !token.publishToken))
	)
		throw new Error("Invalid try credentials.");
	return { ...token, expiresAt: new Date(expiresAt) };
}

export async function publish(api: Api): Promise<TryToken> {
	return (await request(api, "token")) as TryToken;
}

/** Return the expiry as well as the credential for long-lived players. */
export async function watchToken(api: Api, broadcast: Broadcast, signal?: AbortSignal): Promise<TryWatch> {
	if (broadcast.project !== "try" || !BROADCAST.test(broadcast.name)) throw new Error("Invalid try broadcast.");
	return request(api, "watch", broadcast.name, signal);
}

/** Mint only for our configured relay; never send a platform credential to an override. */
export async function watch(api: Api, broadcast: Broadcast, params: URLSearchParams): Promise<URLSearchParams> {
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
