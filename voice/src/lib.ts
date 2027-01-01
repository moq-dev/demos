// The /voice demo's broadcasts inside its relay project, shared by the Worker that mints each
// call's token (worker/voice.ts) and the page that dials with it. They are the default prefixes of
// the self-hosted voice worker (VOICE_REQUEST_PREFIX and VOICE_RESPONSE_PREFIX).

import { Path } from "@moq/net";

/** The worker's live capacity snapshot, a hidden broadcast with one `status` track. */
export const STATUS = "voice/status";

export const RTVI_TRACK = "transcript.json.z";
export const TIMELINE_TRACK = "voice.json";
export const RTVI_VERSION = "2.1.0";

declare const brand: unique symbol;
export type SessionId = string & { readonly [brand]: "SessionId" };
export const SESSION_ID = /^[a-z0-9]{16}$/;

export function parseSessionId(value: string): SessionId {
	if (typeof value !== "string" || !SESSION_ID.test(value)) throw new Error("Invalid voice session ID.");
	return value as SessionId;
}

/** Where the caller publishes its microphone and RTVI messages. */
export const caller = (id: SessionId) => `viewer/voice/${parseSessionId(id)}.hang`;

/** Where the voice worker publishes its reply. */
export const agent = (id: SessionId) => `voice/${parseSessionId(id)}.hang`;

/** The same project must name a literal MoQ root and survive a URL round trip unchanged. */
export function normalizeProject(value: string): string {
	const project = Path.from(value.replace(/\/+$/, ""));
	if (!project || /[*%?#\\]/.test(project) || new URL(`https://relay/${project}`).pathname !== `/${project}`) {
		throw new Error("Invalid voice project.");
	}
	return project;
}

export function parseRelayProject(url: URL): string {
	if (!url.host || url.origin === "null") throw new Error("Invalid voice relay.");
	return normalizeProject(url.pathname.slice(1));
}

/** Resolve the token endpoint against the page origin, independent of any document base URL. */
export function parseSameOriginUrl(value: string, origin: string): URL {
	const url = new URL(value, origin);
	if (!value.trim() || url.origin !== origin || !/^https?:$/.test(url.protocol) || url.username || url.password) {
		throw new Error("Expected a same-origin voice token URL.");
	}
	return url;
}

// How long a call token lasts. The relay ends a session when its token expires, so it covers the
// worker's 300 s call limit plus the 20 s pickup wait, and also caps a token at one call's worth.
export const TOKEN_SECS = 360;

const ALPHABET = "abcdefghijklmnopqrstuvwxyz0123456789";

/** A fresh random session id, drawn without modulo bias. */
export function sessionId(): SessionId {
	// 252 is the largest multiple of 36 below 256.
	let out = "";
	while (out.length < 16) {
		for (const byte of crypto.getRandomValues(new Uint8Array(32))) {
			if (byte < 252 && out.length < 16) out += ALPHABET[byte % ALPHABET.length];
		}
	}
	return parseSessionId(out);
}

/** What POST /voice/token answers: one call's session and the token that reaches only it. */
export interface Ticket {
	project: string;
	id: SessionId;
	token: string;
}

/** Why the Worker refused a ticket. */
export type Refusal = "unavailable" | "unconfigured" | "rate_limited" | "challenge";

/** Only accept a ticket for the project whose status the caller checked. */
export function parseTicket(raw: unknown, expectedProject: string): Ticket {
	const ticket = raw as Partial<Ticket> | null;
	const project = normalizeProject(expectedProject);
	if (
		!ticket ||
		ticket.project !== project ||
		typeof ticket.id !== "string" ||
		typeof ticket.token !== "string" ||
		!ticket.token.trim()
	) {
		throw new Error("Invalid voice ticket.");
	}
	return { project, id: parseSessionId(ticket.id), token: ticket.token };
}

/** Give a call its own credentials, never forwarding the status connection's query or fragment. */
export function callRelayUrl(relay: URL, ticket: Ticket): URL {
	if (parseRelayProject(relay) !== ticket.project) throw new Error("Voice ticket project mismatch.");
	const url = new URL(`/${ticket.project}`, relay.origin);
	url.searchParams.set("jwt", ticket.token);
	return url;
}

export function parseRefusal(raw: unknown): Refusal | undefined {
	const error = (raw as { error?: unknown } | null)?.error;
	return error === "challenge" || error === "rate_limited" || error === "unconfigured" || error === "unavailable"
		? error
		: undefined;
}

const DEFAULT_MAX_DURATION_SECS = 300;

// Snapshot published on the status broadcast.
export type AgentStatus = {
	active: number;
	max: number;
	busy: boolean;
	budget_exhausted: boolean;
	max_duration_secs: number;
};

export function parseAgentStatus(raw: unknown): AgentStatus | undefined {
	if (!raw || typeof raw !== "object") return undefined;
	const obj = raw as Record<string, unknown>;
	if (
		typeof obj.active !== "number" ||
		typeof obj.max !== "number" ||
		typeof obj.busy !== "boolean" ||
		typeof obj.budget_exhausted !== "boolean" ||
		typeof obj.max_duration_secs !== "number"
	) {
		return undefined;
	}
	return {
		active: obj.active,
		max: obj.max,
		busy: obj.busy,
		budget_exhausted: obj.budget_exhausted,
		max_duration_secs:
			Number.isFinite(obj.max_duration_secs) && obj.max_duration_secs > 0
				? obj.max_duration_secs
				: DEFAULT_MAX_DURATION_SECS,
	};
}
