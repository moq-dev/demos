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
	const response = await fetch(path, { ...init, method: "POST" }).catch((cause: unknown) => {
		if (init?.signal?.aborted) throw cause;
		throw new Unavailable(cause instanceof Error ? cause.message : String(cause), { cause });
	});
	if (!response.ok) {
		const message = await failure(response);
		throw response.status >= 500 || response.status === 429 ? new Unavailable(message) : new Error(message);
	}
	const type = response.headers.get("content-type")?.split(";", 1)[0]?.trim().toLowerCase();
	if (type !== "application/json") {
		throw new Error("This feature is unavailable on the current server version. Reload and try again.");
	}
	try {
		return await response.json();
	} catch {
		throw new Error("Received an unreadable response from the server. Reload and try again.");
	}
}

// Why a request failed: the Worker explains itself in plain text, while an HTML body is Cloudflare's own error page.
async function failure(response: Response): Promise<string> {
	const plain = response.headers.get("content-type")?.startsWith("text/plain");
	const explanation = plain ? (await response.text()).trim() : "";
	return explanation || response.statusText || `HTTP ${response.status}`;
}
