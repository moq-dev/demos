import { expect, test } from "bun:test";
import { ObsConfigError, parse, relay, sanitize } from "./obs-config";

const at = (pathname: string, search = "", hash = "") => ({ pathname, search, hash }) as Location;
test("fragment credentials and query credentials", () => {
	const config = parse(at("/try/0123456789.hang", "?obs=1", "#foo=bar&jwt=secret"));
	expect(config.jwt).toBe("secret");
	expect(() => parse(at("/try/0123456789.hang", "?jwt=secret"))).toThrow(ObsConfigError);
	expect(() => parse(at("/try/0123456789.hang", "", "#jwt=  "))).toThrow(ObsConfigError);
});
test("strict relay protocol and override rules", () => {
	const local = parse(at("/demo/name.hang", "?relay=http://localhost:4443"));
	expect(relay(local, "https://relay.example", true).hostname).toBe("localhost");
	expect(() =>
		relay(parse(at("/demo/name.hang", "?relay=http://relay.example")), "https://relay.example", true),
	).toThrow();
	expect(() => parse(at("/demo/name.hang", "?relay=https://relay.example/?jwt=secret"))).toThrow();
	expect(() => parse(at("/demo/name.hang", "?relay=https://relay.example&cloudflare=foo"))).toThrow();
	expect(() => parse(at("/demo/name.hang", "?relay=https://relay.example&relay=https://other.example"))).toThrow();
	expect(relay(parse(at("/demo/name.hang", "?relay=http://[::1]:4443")), "https://relay.example", true).hostname).toBe(
		"[::1]",
	);
	expect(() => relay(parse(at("/demo/name.hang")), "https://relay.example/?jwt=secret", true)).toThrow();
});
test("drag hints are tolerated and errors are sanitized", () => {
	const config = parse(
		at("/demo/name.hang", "?obs=1&layer-name=CEF&layer-width=1920&layer-height=1080", "#jwt=secret"),
	);
	expect(config.params.get("layer-width")).toBe("1920");
	const diagnostic = "failed https://relay.example/?jwt=secret#jwt=secret token=secret";
	expect(sanitize(diagnostic)).toBe("failed [redacted] [redacted]");
	expect(sanitize(Object.assign(new Error(), { name: diagnostic }))).toBe("failed [redacted] [redacted]");
	expect(sanitize("eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxMjMifQ.signature")).not.toContain("eyJ");
});

test("try-token minting is skipped for static credentials and relay overrides", () => {
	expect(parse(at("/try/0123456789.hang", "", "#jwt=secret")).needsTryToken).toBe(false);
	expect(parse(at("/try/0123456789.hang", "?relay=https://relay.example")).needsTryToken).toBe(false);
	expect(parse(at("/try/0123456789.hang", "?cloudflare=tenant")).needsTryToken).toBe(false);
	expect(parse(at("/try/0123456789.hang")).needsTryToken).toBe(true);
});
