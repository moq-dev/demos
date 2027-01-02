import { Duration, sleep, timeoutSignal, Wall, wall } from "@moq/clock";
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

export const REQUEST_TIMEOUT = Duration.secs(10);
export const RETRY_DELAYS: readonly Duration[] = [Duration.millis(250), Duration.millis(500), Duration.secs(1)];

const BROADCAST = /^[0123456789abcdefghjkmnpqrstvwxyz]{10}\.hang$/;

export function isBroadcast({ project, name }: Broadcast): boolean {
	return project === "try" && BROADCAST.test(name);
}

/** Whether watching this broadcast over our configured relay needs a minted try token. */
export function needsWatchToken(broadcast: Broadcast, params: URLSearchParams): boolean {
	return broadcast.project === "try" && !params.has("jwt") && !params.has("relay") && !params.has("cloudflare");
}

/** A temporary failure from the try service that is safe to retry. */
export class Unavailable extends Error {}

async function request(
	api: string,
	route: "token" | "watch",
	broadcast?: string,
	signal?: AbortSignal,
): Promise<TryToken | TryWatch> {
	const done = new AbortController();
	const parent = signal ? AbortSignal.any([signal, done.signal]) : done.signal;
	const bounded = timeoutSignal(REQUEST_TIMEOUT, { signal: parent, ref: false });
	try {
		const response = await fetch(new URL(`/v1/try/${route}`, api), {
			signal: bounded,
			method: "POST",
			credentials: "omit",
			headers: { "Content-Type": "application/json" },
			body: JSON.stringify(broadcast === undefined ? {} : { broadcast }),
		}).catch((error: unknown) => {
			if (signal?.aborted) throw signal.reason ?? error;
			if (bounded.aborted) throw new Unavailable("Try service timed out.");
			throw new Unavailable("Try service unreachable.");
		});
		if (response.status === 429 || response.status >= 500)
			throw new Unavailable(`Try credentials refused (${response.status}).`);
		if (!response.ok) throw new Error(`Try credentials refused (${response.status}).`);
		let parsed: unknown;
		try {
			parsed = await response.json();
		} catch (error: unknown) {
			if (signal?.aborted) throw signal.reason ?? error;
			if (bounded.aborted) throw new Unavailable("Try service timed out.");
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
	} finally {
		done.abort();
	}
}

export async function publish(api: string, signal?: AbortSignal): Promise<TryToken> {
	return (await request(api, "token", undefined, signal)) as TryToken;
}

/** Return the expiry as well as the credential for long-lived players. */
export async function watchToken(api: string, broadcast: Broadcast, signal?: AbortSignal): Promise<TryWatch> {
	if (!isBroadcast(broadcast)) throw new Error("Invalid try broadcast.");
	return request(api, "watch", broadcast.name, signal);
}

/** Mint only for our configured relay; never send a platform credential to an override. */
export async function watch(
	api: string,
	broadcast: Broadcast,
	params: URLSearchParams,
	signal?: AbortSignal,
): Promise<URLSearchParams> {
	const result = new URLSearchParams(params);
	if (!needsWatchToken(broadcast, params)) return result;
	const token = await watchToken(api, broadcast, signal);
	result.set("jwt", token.watchToken);
	return result;
}

export function isRetryable(error: unknown): boolean {
	return error instanceof Unavailable;
}

/** Retry temporary {@link Unavailable} failures with bounded backoff; caller aborts and terminal errors fail immediately. */
export async function retry<T>(
	operation: () => Promise<T>,
	options: { delays?: readonly Duration[]; signal?: AbortSignal } = {},
): Promise<T> {
	const delays = options.delays ?? RETRY_DELAYS;
	const { signal } = options;
	for (let attempt = 0; ; attempt++) {
		signal?.throwIfAborted();
		try {
			return await operation();
		} catch (error) {
			if (signal?.aborted || !isRetryable(error) || attempt >= delays.length) throw error;
			await sleep(delays[attempt], { signal, ref: false });
		}
	}
}

/** Wait halfway to expiry (at least 100 ms) before minting a fresh watch credential. */
export function renewalDelay(expiresAt: Wall, at = wall()): Duration {
	return expiresAt.since(at).div(2).max(Duration.millis(100));
}

/**
 * Run an initial try-token request with bounded retries, pausing across persisted bfcache
 * `pagehide`/`pageshow` transitions and returning `undefined` on a non-persisted unload.
 */
export async function withPageLifecycle<T>(
	operation: (signal: AbortSignal) => Promise<T>,
	view: Pick<Window, "addEventListener" | "removeEventListener"> = window,
): Promise<T | undefined> {
	for (;;) {
		const controller = new AbortController();
		let persisted = false;
		const onPageHide = (event: Event) => {
			persisted = "persisted" in event && Boolean((event as PageTransitionEvent).persisted);
			controller.abort();
		};
		view.addEventListener("pagehide", onPageHide, { once: true });
		try {
			return await retry(() => operation(controller.signal), { signal: controller.signal });
		} catch (error) {
			if (!controller.signal.aborted) throw error;
			if (!persisted) return undefined;
		} finally {
			view.removeEventListener("pagehide", onPageHide);
		}
		await new Promise<void>((resolve) => {
			view.addEventListener("pageshow", () => resolve(), { once: true });
		});
	}
}
