import { expect, test } from "bun:test";
import * as Voice from "./lib";

const id = "0123456789abcdef";
const raw = { id, project: "team/voice", token: "fresh+token" };

test("only a single session can name either broadcast, even from JavaScript", () => {
	const parsed = Voice.parseSessionId(id);
	expect(Voice.sessionId()).toMatch(Voice.SESSION_ID);
	expect(Voice.caller(parsed)).toBe("viewer/voice/0123456789abcdef.hang");
	expect(Voice.agent(parsed)).toBe("voice/0123456789abcdef.hang");
	for (const bad of ["**", "../x", "", id.toUpperCase(), id.slice(1), `${id}0`]) {
		expect(() => Voice.parseSessionId(bad)).toThrow();
		// @ts-expect-error A plain string isn't a SessionId.
		expect(() => Voice.caller(bad)).toThrow();
		// @ts-expect-error JavaScript can still pass a malformed ID.
		expect(() => Voice.agent(bad)).toThrow();
	}
	expect(() => Voice.parseSessionId([id] as unknown as string)).toThrow();
});

test("projects must be literal MoQ paths with an unambiguous URL spelling", () => {
	expect(Voice.normalizeProject("team/voice///")).toBe("team/voice");
	expect(Voice.parseRelayProject(new URL("https://relay.example/team/voice/?old"))).toBe("team/voice");
	for (const project of [
		"",
		"/",
		"///",
		"/voice",
		"a//b",
		".",
		"a/../b",
		"a/.",
		"**",
		"a/*",
		"a?b",
		"a#b",
		"a b",
		"%2a",
	]) {
		expect(() => Voice.normalizeProject(project)).toThrow();
	}
	for (const url of ["https://relay.example", "https://relay.example//voice", "https://relay.example/*"]) {
		expect(() => Voice.parseRelayProject(new URL(url))).toThrow();
	}
});

test("token endpoints resolve only to the page origin", () => {
	const origin = "https://voice.example";
	for (const value of ["/ticket", "ticket", `${origin}/ticket`]) {
		expect(Voice.parseSameOriginUrl(value, origin).href).toBe(`${origin}/ticket`);
	}
	for (const value of [
		"",
		"http://[",
		"//other.example",
		"http://voice.example",
		`${origin}:8080`,
		"data:,x",
		"https://user@voice.example",
	]) {
		expect(() => Voice.parseSameOriginUrl(value, origin)).toThrow();
	}
});

test("a call dials only its ticket's project and JWT, leaving a lent URL untouched", () => {
	const lent = "https://relay.example:4443/team/voice/?jwt=old&foo=bar#fragment";
	const relay = new URL(lent);
	const ticket = Voice.parseTicket(raw, Voice.parseRelayProject(relay));
	expect(Voice.callRelayUrl(relay, ticket).href).toBe("https://relay.example:4443/team/voice?jwt=fresh%2Btoken");
	expect(relay.href).toBe(lent);
	expect(() => Voice.callRelayUrl(relay, { ...ticket, project: "other" })).toThrow();
});

test("tickets must match the configured project and contain a session and token", () => {
	expect(Voice.parseTicket(raw, "team/voice/")).toEqual({ ...raw, id: Voice.parseSessionId(id) });
	for (const bad of [null, {}, { ...raw, project: "other" }, { ...raw, token: "" }, { ...raw, id: "**" }]) {
		expect(() => Voice.parseTicket(bad, raw.project)).toThrow();
	}
});

test("only known refusals and complete status snapshots are accepted", () => {
	for (const error of ["rate_limited", "challenge", "unconfigured", "unavailable"] as const)
		expect(Voice.parseRefusal({ error })).toBe(error);
	expect(Voice.parseRefusal({ error: "other" })).toBeUndefined();
	expect(Voice.parseRefusal(null)).toBeUndefined();
	const status = { active: 0, max: 4, busy: false, budget_exhausted: false, max_duration_secs: 300 };
	expect(Voice.parseAgentStatus(status)).toEqual(status);
	for (const max_duration_secs of [0, -1, NaN, Infinity, -Infinity]) {
		expect(Voice.parseAgentStatus({ ...status, max_duration_secs })).toEqual(status);
	}
	expect(Voice.parseAgentStatus({ ...status, busy: "false" })).toBeUndefined();
	expect(Voice.parseAgentStatus(null)).toBeUndefined();
});
