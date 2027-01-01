// What the app and the Worker signing its relay tokens (`worker/`) agree on, safe to import from either.

import * as z from "zod/mini";

// The longest room name, in characters.
const ROOM_NAME_MAX = 100;
export const ROOM_NAME_ERROR = `Hang names are 1 to ${ROOM_NAME_MAX} letters, numbers, hyphens, underscores, or periods, and cannot be "." or "..".`;

// A literal URL segment, never a wildcard or a dot segment the relay URL would normalize away.
function isSegment(value: string): boolean {
	return value !== "." && value !== ".." && /^[A-Za-z0-9._-]+$/.test(value);
}

export type RoomName = string & { readonly __roomName: unique symbol };

export function isValidRoom(name: unknown): name is RoomName {
	return typeof name === "string" && name.length <= ROOM_NAME_MAX && isSegment(name);
}

export function parseRoomName(value: unknown): RoomName {
	if (!isValidRoom(value)) throw new Error(ROOM_NAME_ERROR);
	return value;
}

export function isParticipantPath(value: unknown): value is string {
	if (typeof value !== "string") return false;
	const [kind, id, extra] = value.split("/");
	return (kind === "guest" || kind === "external") && !!id && isSegment(id) && extra === undefined;
}

/** What `POST /room/:room/join` takes: the tab's guest secret, without which it joins as a fresh guest. */
export interface JoinRequest {
	secret?: string;
}

// Both builds may be live during a deploy. Check the fields we consume and ignore additions.
export const relayUrl = z.url({ protocol: /^https?$/ });
const access = {
	relay: relayUrl,
	lifetime: z.number().check(z.positive()),
};
const participant = { ...access, path: z.string().check(z.refine(isParticipantPath)) };
const token = z.string().check(z.regex(/\S/));

/** A token admitting its holder to `relay` as `path` for `lifetime` seconds. */
const grant = z.object({ ...participant, token });
// A watch response must never be mistaken for a participant grant, even during a rolling deploy.
const watch = z.object({ ...access, token, path: z.optional(z.never()) });
export type Grant = z.infer<typeof grant> | z.infer<typeof watch>;

export function parseWatch(raw: unknown): z.infer<typeof watch> {
	const result = watch.safeParse(raw);
	if (!result.success) throw new Error("Invalid watch response from the server", { cause: result.error });
	return result.data;
}

export function parseGrant(raw: unknown): z.infer<typeof grant> {
	const result = grant.safeParse(raw);
	if (!result.success) throw new Error("Invalid room response from the server", { cause: result.error });
	return result.data;
}

/** Separate tokens for publishing and watching from a tool outside the browser, such as OBS. */
const external = z.object({ ...participant, publish: token, subscribe: token });
export type External = z.infer<typeof external>;

export function parseExternal(raw: unknown): External {
	const result = external.safeParse(raw);
	if (!result.success) throw new Error("Invalid streaming response from the server", { cause: result.error });
	return result.data;
}

// Encodes bytes as base64url without padding.
export function base64url(bytes: Uint8Array): string {
	return btoa(String.fromCharCode(...bytes))
		.replaceAll("+", "-")
		.replaceAll("/", "_")
		.replace(/=+$/, "");
}

// A fresh guest secret, 32 random bytes, which only the tab that generated it should ever hold.
export function secret(): string {
	return base64url(crypto.getRandomValues(new Uint8Array(32)));
}

// Whether `value` has the form `secret` generates.
export function isSecret(value: unknown): value is string {
	return typeof value === "string" && /^[A-Za-z0-9_-]{43}$/.test(value);
}
