import * as Protocol from "./protocol";
import { Unavailable } from "./relay";

// This tab's guest secret, held only in memory so a reload, duplicate, or opened tab never shares its identity.
const tab = Protocol.secret();

// Ask for a grant to `room` as this tab's guest identity, the same one on every renewal.
export async function join(room: string, signal: AbortSignal): Promise<Protocol.Grant> {
	const body: Protocol.JoinRequest = { secret: tab };
	const raw = await post(`/room/${encodeURIComponent(Protocol.parseRoomName(room))}/join`, {
		headers: { "Content-Type": "application/json" },
		body: JSON.stringify(body),
		signal,
	});
	return Protocol.parseGrant(raw);
}

// Never fall back to joining if an older Worker doesn't support watching yet.
export async function watch(room: string, signal: AbortSignal): Promise<Protocol.Grant> {
	return Protocol.parseWatch(await post(`/room/${encodeURIComponent(Protocol.parseRoomName(room))}/watch`, { signal }));
}

// Mint tokens for a tool outside the browser to stream into or watch `room`.
export async function external(room: string): Promise<Protocol.External> {
	return Protocol.parseExternal(await post(`/room/${encodeURIComponent(Protocol.parseRoomName(room))}/external`));
}

// Call the Worker that served this page.
async function post(path: string, init?: RequestInit): Promise<unknown> {
	const response = await arrives(fetch(path, { ...init, method: "POST" }), init?.signal);
	if (!response.ok) {
		const message = await failure(response);
		throw response.status >= 500 || response.status === 429 ? new Unavailable(message) : new Error(message);
	}
	const type = response.headers.get("content-type")?.split(";", 1)[0]?.trim().toLowerCase();
	if (type !== "application/json") {
		throw new Error("This feature is unavailable on the current server version. Reload and try again.");
	}
	const body = await arrives(response.text(), init?.signal);
	try {
		return JSON.parse(body);
	} catch {
		throw new Error("Received an unreadable response from the server. Reload and try again.");
	}
}

// What the network delivers. A connection that drops, even partway through a body, is an outage and not an answer.
function arrives<T>(pending: Promise<T>, signal?: AbortSignal | null): Promise<T> {
	return pending.catch((cause: unknown) => {
		if (signal?.aborted) throw cause;
		throw new Unavailable(cause instanceof Error ? cause.message : String(cause), { cause });
	});
}

// Why a request failed: the Worker explains itself in plain text, while an HTML body is Cloudflare's own error page.
// The status stands on its own if the explanation never arrives.
async function failure(response: Response): Promise<string> {
	const plain = response.headers.get("content-type")?.startsWith("text/plain");
	const explanation = plain ? (await response.text().catch(() => "")).trim() : "";
	return explanation || response.statusText || `HTTP ${response.status}`;
}
