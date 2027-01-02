import { afterEach, expect, spyOn, test } from "bun:test";
import * as Api from "./api";
import { ROOM_NAME_ERROR } from "./protocol";
import { Unavailable } from "./relay";

const fetched = spyOn(globalThis, "fetch");
afterEach(() => fetched.mockReset());

// The message a call fails with when the Worker answers with `body` as `type`.
async function failure(body: string, type: string, init: ResponseInit): Promise<string> {
	fetched.mockResolvedValueOnce(new Response(body, { ...init, headers: { "content-type": type } }));
	const error = await Api.external("friends").then(
		() => undefined,
		(error: unknown) => error,
	);
	if (!(error instanceof Error)) throw new Error("expected the call to fail");
	return error.message;
}

test("a refused call fails with the Worker's own explanation, whether or not HTTP names the status", async () => {
	for (const statusText of ["Bad Request", ""]) {
		const init = { status: 400, statusText };
		expect(await failure(ROOM_NAME_ERROR, "text/plain;charset=UTF-8", init)).toBe(ROOM_NAME_ERROR);
		expect(await failure("Expected a JSON object\n", "text/plain", init)).toBe("Expected a JSON object");
	}
});

test("an error page or an empty body leaves only the status to show", async () => {
	const page = "<!DOCTYPE html><h1>Worker threw exception</h1>";
	const named = { status: 500, statusText: "Internal Server Error" };
	expect(await failure(page, "text/html; charset=UTF-8", named)).toBe("Internal Server Error");
	expect(await failure(page, "text/html; charset=UTF-8", { status: 500 })).toBe("HTTP 500");
	expect(await failure(" \n", "text/plain", { status: 502 })).toBe("HTTP 502");
});

test("only an outage is worth asking again", async () => {
	const outcome = (signal = new AbortController().signal) =>
		Api.join("friends", signal).catch((error: unknown) => error instanceof Unavailable);
	for (const [status, unavailable] of [
		[400, false],
		[403, false],
		[404, false],
		[429, true],
		[500, true],
		[503, true],
	] as const) {
		fetched.mockResolvedValueOnce(new Response("", { status }));
		expect(await outcome()).toBe(unavailable);
	}
	fetched.mockRejectedValueOnce(new TypeError("Failed to fetch"));
	expect(await outcome()).toBe(true);
	// The headers arrive, then the connection drops.
	const dropped = (type: string, status: number) =>
		new Response(new ReadableStream({ start: (body) => body.error(new TypeError("network error")) }), {
			status,
			headers: { "content-type": type },
		});
	for (const [type, status, unavailable] of [
		["application/json", 200, true],
		["text/plain", 503, true],
		["text/plain", 403, false],
	] as const) {
		fetched.mockResolvedValueOnce(dropped(type, status));
		expect(await outcome()).toBe(unavailable);
	}
	fetched.mockResolvedValueOnce(new Response("{", { headers: { "content-type": "application/json" } }));
	expect(await outcome()).toBe(false);
	fetched.mockRejectedValueOnce(new DOMException("aborted", "AbortError"));
	expect(await outcome(AbortSignal.abort())).toBe(false);
});

test("invalid room names never reach fetch", async () => {
	for (const room of ["", ".", "..", "bad/name", "bad?name", "a".repeat(101)]) {
		await expect(Api.watch(room, new AbortController().signal)).rejects.toThrow(ROOM_NAME_ERROR);
		await expect(Api.join(room, new AbortController().signal)).rejects.toThrow(ROOM_NAME_ERROR);
		await expect(Api.external(room)).rejects.toThrow(ROOM_NAME_ERROR);
	}
	expect(fetched).not.toHaveBeenCalled();
});

test("watch and join grants cannot be interchanged and an older Worker cannot trigger a join", async () => {
	const signal = new AbortController().signal;
	const grant = { relay: "https://relay.example/hang/a", lifetime: 600, token: "jwt" };
	fetched.mockResolvedValueOnce(Response.json({ ...grant, future: true }));
	expect(await Api.watch("a", signal)).toEqual(grant);
	fetched.mockResolvedValueOnce(Response.json({ ...grant, path: "guest/a" }));
	await expect(Api.watch("a", signal)).rejects.toThrow("Invalid watch response");
	fetched.mockResolvedValueOnce(new Response("Not found", { status: 404 }));
	await expect(Api.watch("a", signal)).rejects.toThrow("HTTP 404");
	for (const [path, init] of fetched.mock.calls) {
		expect(path).toBe("/room/a/watch");
		expect(init).toEqual({ method: "POST", signal });
	}
	fetched.mockResolvedValueOnce(Response.json(grant));
	await expect(Api.join("a", signal)).rejects.toThrow("Invalid room response");
});

test("an older Worker's HTML fallback or invalid JSON fails with a clear upgrade message", async () => {
	const signal = new AbortController().signal;
	fetched.mockResolvedValueOnce(
		new Response("<!DOCTYPE html><html><body>hang</body></html>", {
			status: 200,
			headers: { "content-type": "text/html; charset=utf-8" },
		}),
	);
	await expect(Api.watch("a", signal)).rejects.toThrow("unavailable on the current server version");

	fetched.mockResolvedValueOnce(new Response("ok", { status: 200, headers: { "content-type": "text/plain" } }));
	await expect(Api.join("a", signal)).rejects.toThrow("unavailable on the current server version");

	fetched.mockResolvedValueOnce(
		new Response("{not-json", { status: 200, headers: { "content-type": "application/json; charset=utf-8" } }),
	);
	await expect(Api.external("a")).rejects.toThrow("unreadable response");
});

test("both endpoints check their response and tolerate added fields", async () => {
	const signal = new AbortController().signal;
	const grant = { relay: "https://relay.example/hang/a", lifetime: 600, path: "guest/a", token: "jwt" };
	const external = { relay: grant.relay, lifetime: 600, path: "external/a", publish: "pub", subscribe: "sub" };
	fetched.mockResolvedValueOnce(Response.json({ ...grant, future: true }));
	expect(await Api.join("a", signal)).toEqual(grant);
	expect(fetched).toHaveBeenCalledWith("/room/a/join", expect.objectContaining({ method: "POST", signal }));
	fetched.mockResolvedValueOnce(Response.json({ ...external, future: true }));
	expect(await Api.external("a")).toEqual(external);
	expect(fetched).toHaveBeenCalledWith("/room/a/external", { method: "POST" });

	for (const invalid of [
		{ relay: "ftp://example.com" },
		{ relay: "/relative" },
		{ path: "" },
		{ path: "guest/**" },
		{ path: "guest/.." },
		{ lifetime: 0 },
		{ lifetime: -1 },
		{ lifetime: "600" },
		{ lifetime: undefined },
	]) {
		fetched.mockResolvedValueOnce(Response.json({ ...grant, ...invalid }));
		await expect(Api.join("a", signal)).rejects.toThrow("Invalid room response");
		fetched.mockResolvedValueOnce(Response.json({ ...external, ...invalid }));
		await expect(Api.external("a")).rejects.toThrow("Invalid streaming response");
	}
	for (const token of ["", " ", 42, undefined]) {
		fetched.mockResolvedValueOnce(Response.json({ ...grant, token }));
		await expect(Api.join("a", signal)).rejects.toThrow("Invalid room response");
		for (const field of ["publish", "subscribe"]) {
			fetched.mockResolvedValueOnce(Response.json({ ...external, [field]: token }));
			await expect(Api.external("a")).rejects.toThrow("Invalid streaming response");
		}
	}
});
