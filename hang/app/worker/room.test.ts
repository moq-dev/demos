import { afterEach, beforeEach, expect, setSystemTime, spyOn, test } from "bun:test";
import * as MoqAuth from "@moq/auth";
import {
	type External,
	isValidRoom,
	parseExternal,
	parseGrant,
	parseWatch,
	ROOM_NAME_ERROR,
	secret,
} from "../src/protocol";
import * as Room from "./room";

// @moq/clock's host clock reads wall time from Date, so pinning it pins token times.
const START = 1_735_689_600;

beforeEach(() => setSystemTime(START * 1000));
afterEach(() => setSystemTime());

// The claims a token carries as written, without verifying it.
function decode(token: string): Record<string, unknown> {
	const payload = token.split(".")[1] ?? "";
	return JSON.parse(atob(payload.replaceAll("-", "+").replaceAll("_", "/")));
}

async function relay() {
	const key = await MoqAuth.Key.generate("HS256");
	const env = {
		RELAY_SECRET: JSON.stringify(key),
		RELAY_PREFIX: "hang",
		RELAY_URL: "https://relay.example",
	};
	return { key, env };
}

// The room routes over a real signer.
async function routes() {
	const { key, env } = await relay();
	const post = async (path: string, body?: string) => {
		const response = await Room.route(new Request(`https://hang.example${path}`, { method: "POST", body }), env);
		if (!response) throw new Error(`${path} is not a room route`);
		return response;
	};
	const call = (body: unknown, room = "friends") => post(`/room/${room}/join`, JSON.stringify(body));
	const join = async (body: object, room = "friends") => {
		const response = await call(body, room);
		expect(response.status).toBe(200);
		const joined = parseGrant(await response.json());
		// Every join may publish only beneath the path it was given, in the room it asked for.
		const permissions = MoqAuth.Claims.authorize(await MoqAuth.Key.verify(key, joined.token), `hang/${room}`);
		expect(permissions.publish.matches(`${joined.path}/camera`)).toBe(true);
		expect(decode(joined.token).publish).toEqual([`${joined.path}/**`]);
		return joined;
	};
	const external = async () => {
		const response = await post("/room/friends/external");
		expect(response.status).toBe(200);
		return (await response.json()) as External;
	};
	return { key, env, post, call, join, external };
}

test("join grants publishing only beneath the participant identity", async () => {
	const { key, env } = await relay();
	const grant = await Room.join(env, "friends", "guest/alice");
	// The relay refuses a path with an empty segment, so no trailing slash.
	expect(grant.relay).toBe("https://relay.example/hang/friends");
	const claims = await MoqAuth.Key.verify(key, grant.token);
	expect(claims.root).toBe("hang/friends");
	expect(MoqAuth.Claims.authorize(claims, "hang/friends").publish.matches("guest/alice/camera")).toBe(true);
	expect(MoqAuth.Claims.authorize(claims, "hang/friends").publish.matches("guest/bob/camera")).toBe(false);
	expect(MoqAuth.Claims.authorize(claims, "hang/friends").subscribe.matches("guest/bob/camera")).toBe(true);
	// Prefixes are written as subtree patterns so released relays read the same grants.
	expect(decode(grant.token)).toMatchObject({
		root: "hang/friends",
		publish: ["guest/alice/**"],
		subscribe: ["**"],
	});
});

test("watch grants only this room, without even a presence identity", async () => {
	const { env, key, post } = await routes();
	for (const name of ["a%2Fb", "%zz", "%2A", tooLong]) expect((await post(`/room/${name}/watch`)).status).toBe(400);
	const url = "https://hang.example/room/friends/watch";
	expect(await Room.route(new Request(url), env)).toBeUndefined();
	const foreign = new Request(url, { method: "POST", headers: { "Sec-Fetch-Site": "cross-site" } });
	expect((await Room.route(foreign, env))?.status).toBe(403);

	const response = await post("/room/friends/watch");
	expect(response.headers.get("Cache-Control")).toBe("no-store");
	const raw = await response.json();
	const grant = parseWatch(raw);
	expect(raw).toEqual({ relay: "https://relay.example/hang/friends", token: grant.token, lifetime: Room.LIFETIME });
	expect(decode(grant.token)).not.toHaveProperty("publish");
	expect(decode(grant.token).exp).toBe(START + Room.LIFETIME);
	const claims = await MoqAuth.Key.verify(key, grant.token);
	const permissions = MoqAuth.Claims.authorize(claims, "hang/friends");
	expect(permissions.publish.size).toBe(0);
	expect(permissions.subscribe.matches("guest/alice/camera")).toBe(true);
	expect(() => MoqAuth.Claims.authorize(claims, "hang/friends2")).toThrow();
});

test("all room token routes enforce Sec-Fetch-Site and Origin uniformly", async () => {
	const { env } = await relay();
	for (const action of ["join", "watch", "external"] as const) {
		const url = `https://hang.example/room/friends/${action}`;
		const body = action === "join" ? "{}" : undefined;

		const rejected: Record<string, string>[] = [
			{ "Sec-Fetch-Site": "cross-site" },
			{ "Sec-Fetch-Site": "same-site" },
			{ "Sec-Fetch-Site": "" },
			{ "Sec-Fetch-Site": "SAME-ORIGIN" },
			{ Origin: "https://evil.example" },
			{ Origin: "http://hang.example" },
			{ Origin: "https://sub.hang.example" },
			{ Origin: "null" },
			{ Origin: "" },
			{ "Sec-Fetch-Site": "same-origin", Origin: "https://evil.example" },
			{ "Sec-Fetch-Site": "cross-site", Origin: "https://hang.example" },
		];
		for (const headers of rejected) {
			const response = await Room.route(new Request(url, { method: "POST", headers, body }), env);
			expect(response?.status).toBe(403);
		}

		const allowed: Record<string, string>[] = [
			{},
			{ "Sec-Fetch-Site": "same-origin" },
			{ "Sec-Fetch-Site": "none" },
			{ Origin: "https://hang.example" },
			{ "Sec-Fetch-Site": "same-origin", Origin: "https://hang.example" },
			{ "Sec-Fetch-Site": "none", Origin: "https://hang.example" },
		];
		for (const headers of allowed) {
			const response = await Room.route(new Request(url, { method: "POST", headers, body }), env);
			expect(response?.status).toBe(200);
		}
	}
});

test("room tokens stop working once their lifetime passes", async () => {
	const { key, env } = await relay();
	const grant = await Room.join(env, "friends", "guest/alice");
	expect(grant.lifetime).toBe(Room.LIFETIME);
	expect(decode(grant.token).exp).toBe(START + Room.LIFETIME);

	setSystemTime((START + Room.LIFETIME - 1) * 1000);
	await MoqAuth.Key.verify(key, grant.token);
	setSystemTime((START + Room.LIFETIME) * 1000);
	await expect(MoqAuth.Key.verify(key, grant.token)).rejects.toThrow("expired");
});

test("a tab's secret keeps its guest identity in a room, and only there", async () => {
	const { join } = await routes();
	const tab = secret();

	const first = await join({ secret: tab });
	// One literal segment beneath guest/, which can never be a wildcard grant.
	expect(first.path).toMatch(/^guest\/[\w-]{43}$/);
	expect(first.path).toBe(await Room.guest(tab, "friends"));

	// Renewing, even long after the first token expired, keeps the identity.
	setSystemTime((START + 10 * Room.LIFETIME) * 1000);
	expect((await join({ secret: tab })).path).toBe(first.path);

	// Another tab, or the same tab in another room, is someone else.
	expect((await join({ secret: secret() })).path).not.toBe(first.path);
	expect((await join({ secret: tab }, "work")).path).not.toBe(first.path);

	expect(first.relay).toBe("https://relay.example/hang/friends");
	expect(first).not.toHaveProperty("url");
});

test("a join without a secret is a fresh guest, ignoring an older build's credential", async () => {
	const { join } = await routes();
	const paths = new Set<string>();
	for (const body of [{}, {}, { guest: "a.b.c" }, { guest: "guest/alice" }]) {
		const joined = await join(body);
		expect(joined.path).toMatch(/^guest\/[0-9a-f-]{36}$/);
		paths.add(joined.path);
	}
	expect(paths.size).toBe(4);
});

test("a malformed secret is refused", async () => {
	const { call } = await routes();
	const tab = secret();
	for (const bad of ["", "short", `${tab}A`, `${tab.slice(0, 42)}=`, `${tab.slice(0, 42)}/`, 42, null]) {
		expect((await call({ secret: bad })).status).toBe(400);
	}
});

test("an external publisher streams only as its fresh identity, until it expires", async () => {
	const { key, join, external } = await routes();
	const participant = (await join({})).path;

	const mint = await external();
	expect(mint.relay).toBe("https://relay.example/hang/friends");
	expect(mint.path).toMatch(/^external\/[0-9a-f-]{36}$/);
	expect(mint.lifetime).toBe(Room.EXTERNAL_LIFETIME);

	const publish = await MoqAuth.Key.verify(key, mint.publish);
	const permissions = MoqAuth.Claims.authorize(publish, "hang/friends");
	expect(permissions.publish.matches(`${mint.path}/camera.hang`)).toBe(true);
	expect(permissions.publish.matches(`${participant}/camera.hang`)).toBe(false);
	expect(permissions.publish.matches("external/other/camera.hang")).toBe(false);
	expect(permissions.subscribe.size).toBe(0);
	expect(decode(mint.publish)).toMatchObject({
		publish: [`${mint.path}/**`],
		exp: START + Room.EXTERNAL_LIFETIME,
	});

	const egress = MoqAuth.Claims.authorize(await MoqAuth.Key.verify(key, mint.subscribe), "hang/friends");
	expect(egress.subscribe.matches(`${participant}/camera.hang`)).toBe(true);
	expect(egress.publish.size).toBe(0);
	expect(decode(mint.subscribe).exp).toBe(START + Room.EXTERNAL_LIFETIME);

	// Each mint is a new identity, so one tool can never stream as another.
	expect((await external()).path).not.toBe(mint.path);

	setSystemTime((START + Room.EXTERNAL_LIFETIME) * 1000);
	await expect(MoqAuth.Key.verify(key, mint.publish)).rejects.toThrow("expired");
	await expect(MoqAuth.Key.verify(key, mint.subscribe)).rejects.toThrow("expired");
});

test("direct joins require a routable room and exactly one literal participant identity", async () => {
	const { env } = await relay();
	for (const path of [
		"",
		"*",
		"**",
		"guest",
		"guest/",
		"guest/.",
		"guest/..",
		"guest/**",
		"guest/a/b",
		"guest/a/",
		"/guest/a",
		"admin/a",
		"external/*",
		"external/%2e",
		"external/a b",
	]) {
		await expect(Room.join(env, "friends", path)).rejects.toThrow("participant path");
	}
	for (const room of [...dotSegments, tooLong, "one/two", "**"]) {
		await expect(Room.join(env, room, "guest/a")).rejects.toThrow(ROOM_NAME_ERROR);
	}
	expect((await Room.join(env, "friends", "external/a.b_-1")).path).toBe("external/a.b_-1");
});

test("all token routes append a nested prefix after the base URL and forbid caching", async () => {
	const { key, env, post } = await routes();
	env.RELAY_PREFIX = "team/hang";
	for (const base of ["http://localhost:4443/v1", "http://localhost:4443/v1/"]) {
		env.RELAY_URL = base;
		for (const action of ["join", "watch", "external"]) {
			const response = await post(`/room/friends/${action}`, "{}");
			expect(response.headers.get("Cache-Control")).toBe("no-store");
			const raw = await response.json();
			const grant = action === "join" ? parseGrant(raw) : action === "watch" ? parseWatch(raw) : parseExternal(raw);
			expect(grant.relay).toBe("http://localhost:4443/v1/team/hang/friends");
			const token = "token" in grant ? grant.token : grant.publish;
			expect((await MoqAuth.Key.verify(key, token)).root).toBe("team/hang/friends");
		}
	}
});

test("invalid relay bindings leave all routes unavailable without returning key material", async () => {
	const { key, env } = await relay();
	using logged = spyOn(console, "error").mockImplementation(() => {});
	for (const invalid of [
		...["", "relative", "ftp://example.com"].map((RELAY_URL) => ({ RELAY_URL })),
		...["", "/hang", "hang/", "x//y", ".", "x/../y", "%2E", "x?y", "x#y", "**"].map((RELAY_PREFIX) => ({
			RELAY_PREFIX,
		})),
		{ RELAY_SECRET: "broken" },
		{ RELAY_SECRET: JSON.stringify({ ...key, key_ops: ["verify"] }) },
	]) {
		for (const action of ["join", "watch", "external"]) {
			const request = new Request(`https://hang.example/room/friends/${action}`, { method: "POST", body: "{}" });
			const response = await Room.route(request, { ...env, ...invalid });
			expect(response?.status).toBe(503);
			expect(response?.headers.get("content-type")).toStartWith("text/plain");
			expect(await response?.text()).toBe("Relay signing is unavailable");
			const message = logged.mock.calls.at(-1)?.[0];
			expect(message).toContain(Object.keys(invalid)[0]);
			expect(message).not.toContain(env.RELAY_SECRET);
		}
	}
});

const dotSegments = [".", "..", "%2e%2e", "%2E", ""];
const tooLong = "a".repeat(101);

test("room names are 1 to 100 URL-safe characters and never a dot segment", () => {
	for (const name of ["a", "friends", "my.room_1-x", "...", ".a", "a".repeat(100)])
		expect(isValidRoom(name)).toBe(true);
	for (const name of [...dotSegments, tooLong, "a/b", "a b"]) expect(isValidRoom(name)).toBe(false);
});

test("the join route refuses a name the form would refuse", async () => {
	const { call } = await routes();
	// The URL parser collapses dot segments before routing, so only these reach the schema.
	expect((await call({}, "..%2f")).status).toBe(400);
	expect((await call({}, "%zz")).status).toBe(400);
	expect((await call({}, tooLong)).status).toBe(400);
	expect((await call({}, "a".repeat(100))).status).toBe(200);
	// An escape a name does not need still names the same room.
	expect(await (await call({}, "%66riends")).json()).toMatchObject({ relay: "https://relay.example/hang/friends" });
});

test("a join body that is not a JSON object is refused", async () => {
	const { call, post } = await routes();
	expect((await post("/room/friends/join")).status).toBe(400);
	expect((await post("/room/friends/join", "{")).status).toBe(400);
	for (const body of [null, "secret", 42]) expect((await call(body)).status).toBe(400);
});

test("every other request is left to the static assets", async () => {
	const { env } = await relay();
	const route = (path: string, method: string) =>
		Room.route(new Request(`https://hang.example${path}`, { method }), env);
	for (const path of ["/", "/@friends", "/room/friends", "/room/a/b/join", "/room/friends/join/", "/join"])
		expect(await route(path, "POST")).toBeUndefined();
	expect(await route("/room/friends/join", "GET")).toBeUndefined();
});
