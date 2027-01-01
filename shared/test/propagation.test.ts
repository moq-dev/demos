import { expect, test } from "bun:test";
import { awaitPropagation, type Route, retryPropagation } from "./propagation.ts";

test("propagation only retries same-origin asset GETs and HEADs", async () => {
	const origin = "https://example.org";
	let intercept: ((route: Route) => Promise<void>) | undefined;
	await awaitPropagation(
		{
			async route(matches, handler) {
				expect(matches(new URL("/main.js", origin))).toBe(true);
				expect(matches(new URL("/favicon.ico", origin))).toBe(false);
				expect(matches(new URL("https://other.org/main.js"))).toBe(false);
				intercept = handler;
			},
		},
		origin,
	);
	if (!intercept) throw new Error("missing route");
	for (const [method, type, retry, path = "/api"] of [
		["GET", "script", true],
		["HEAD", "document", true],
		["POST", "document", false],
		["PUT", "script", false],
		["DELETE", "document", false],
		["GET", "xhr", false],
		["GET", "fetch", false],
		["GET", "other", true, "/assets/capture-worker.js"],
		["GET", "fetch", true, "/assets/code.wasm"],
		["POST", "fetch", false, "/assets/script.js"],
	] as const) {
		const calls: string[] = [];
		await intercept({
			request: () => ({ method: () => method, resourceType: () => type, url: () => origin + path }),
			async continue() {
				calls.push("continue");
			},
			async fetch() {
				calls.push("fetch");
				return { status: () => (calls.length === 1 ? 404 : 200) };
			},
			async fulfill({ response }) {
				calls.push(String(response.status()));
			},
			async abort() {
				calls.push("abort");
			},
		});
		expect(calls).toEqual(retry ? ["fetch", "fetch", "200"] : ["continue"]);
	}
});

test("propagation returns the last response at the deadline and skips loopback", async () => {
	expect(
		await retryPropagation(
			async () => 404,
			() => false,
			0,
		),
	).toBe(404);
	await awaitPropagation(
		{
			async route() {
				throw new Error("intercepted local HTTP");
			},
		},
		"http://localhost",
	);
});
