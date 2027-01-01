import { describe, expect, test } from "bun:test";
import { parse, path, relay } from "./broadcast";

const broadcast = { project: "cloudflare-token", name: "room/camera.hang" };
const fallback = "https://cdn.kixel.ai";

describe("relay", () => {
	test("uses the default relay", () => {
		expect(relay(broadcast, new URLSearchParams(), fallback)?.toString()).toBe("https://cdn.kixel.ai/cloudflare-token");
	});

	test("builds a Cloudflare relay from one subdomain label", () => {
		const params = new URLSearchParams({ cloudflare: "draft-16" });
		expect(relay(broadcast, params, fallback)?.toString()).toBe(
			"https://draft-16.cloudflare.mediaoverquic.com/cloudflare-token",
		);
	});

	test("rejects malformed Cloudflare labels", () => {
		for (const value of ["", "Draft-16", ".draft-16", "draft-16.example", "-draft-16", "draft-16-"]) {
			expect(relay(broadcast, new URLSearchParams({ cloudflare: value }), fallback)).toBeUndefined();
		}
	});

	test("rejects conflicting relay selectors", () => {
		const params = new URLSearchParams({ cloudflare: "draft-16", relay: "relay.example.com" });
		expect(relay(broadcast, params, fallback)).toBeUndefined();
	});

	test("preserves explicit relay and JWT support", () => {
		const params = new URLSearchParams({ relay: "http://localhost:4443/base", jwt: "token" });
		expect(relay(broadcast, params, fallback)?.toString()).toBe(
			"http://localhost:4443/base/cloudflare-token?jwt=token",
		);
	});
});

test("broadcast paths canonicalize empty segments and round trip escaped names", () => {
	for (const pathname of ["/demo/bbb.hang/", "//demo//bbb.hang//"]) {
		expect(parse(pathname)).toEqual({ project: "demo", name: "bbb.hang" });
	}
	const nested = { project: "demo?#", name: "one two/カメラ%.hang" };
	expect(path(nested)).toBe("/demo%3F%23/one%20two/%E3%82%AB%E3%83%A1%E3%83%A9%25.hang");
	expect(parse(path(nested))).toEqual(nested);
	expect(relay(nested, new URLSearchParams(), `${fallback}/prefix/`)?.pathname).toBe("/prefix/demo%3F%23");
});

test("malformed escapes, dot segments and encoded separators are not broadcast paths", () => {
	for (const pathname of [
		"/",
		"/demo//",
		"/demo/%",
		"/%FF/name",
		"/./name",
		"/demo/..",
		"/%2E%2e/foo",
		"/demo/.%2e/foo",
		"/de%2fmo/name",
		"/demo/a%2Fb",
		"/demo/%5C",
	]) {
		expect(parse(pathname)).toBeUndefined();
	}
});

test("an invalid selector never forwards a JWT to the fallback", () => {
	for (const value of [
		"",
		"bad",
		"https:missing",
		"https://[",
		"javascript:alert(1)",
		"ftp://relay.test",
		"https://user:pass@relay.test",
		"https://@relay.test",
		"https://relay.test?",
		"https://relay.test#fragment",
		"https://relay.test/?jwt=secret",
		"https://relay.test/base/%2e%2e",
		"https://relay.test/base/%2F",
	]) {
		expect(relay(broadcast, new URLSearchParams({ relay: value, jwt: "secret" }), fallback)).toBeUndefined();
	}
	for (const selector of [
		"relay=https://a&relay=https://b",
		"cloudflare=a&cloudflare=b",
		"cloudflare=a&relay=https://a",
	]) {
		expect(relay(broadcast, new URLSearchParams(`${selector}&jwt=secret`), fallback)).toBeUndefined();
	}
});
