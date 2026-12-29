// Hostile OBS URLs. The seed is fixed so CI is deterministic; stress with FUZZ_CASES and FUZZ_SEED.

import { expect, test } from "bun:test";
import * as fc from "fast-check";
import { ObsConfigError, parse, relay } from "./obs-config";

fc.configureGlobal({ seed: Number(process.env.FUZZ_SEED ?? 1), numRuns: Number(process.env.FUZZ_CASES ?? 1000) });

const CANARY = "canary-token-never-echo";
const FALLBACK = "https://relay.example";

const text = fc.oneof(
	fc.stringMatching(/^[a-z0-9-]{1,12}$/),
	fc.string({ unit: "binary", maxLength: 12 }).map((text) => text.toWellFormed()),
	fc.string({ unit: fc.constantFrom(..."./%2eEfF5c*\\@:?#&"), maxLength: 12 }),
);
const override = fc.oneof(
	{ weight: 1, arbitrary: text },
	fc.constantFrom(
		"https://other.example/base/",
		"http://localhost:4443",
		"http://[::1]:4443",
		"http://other.example",
		"javascript:alert(1)",
		`https://user:${CANARY}@other.example`,
		`https://other.example/?jwt=${CANARY}`,
		`https://other.example/#jwt=${CANARY}`,
	),
);
const query = fc.record({ relay: override, cloudflare: text, jwt: fc.constant(CANARY) }, { requiredKeys: [] });
const path = fc.array(text, { maxLength: 4 }).map((parts) => `/${parts.join("/").replaceAll(/[?#]/g, "")}`);

test("a token comes only from the fragment and reaches neither an error nor the relay URL", () => {
	const seen = { accepted: 0, refused: 0 };
	fc.assert(
		fc.property(path, fc.option(query, { freq: 2, nil: {} }), fc.boolean(), (path, query, token) => {
			const params = new URLSearchParams(query as Record<string, string>);
			const url = new URL(`https://moq.watch${path}?${params}${token ? `#jwt=${CANARY}` : ""}`);
			let connect: URL;
			try {
				const config = parse(url);
				expect(params.has("jwt")).toBe(false);
				expect(config.jwt).toBe(token ? CANARY : undefined);
				expect(config.needsTryToken && (token || config.hasRelayOverride)).toBe(false);
				connect = relay(config, FALLBACK);
			} catch (error) {
				if (!(error instanceof ObsConfigError)) throw error;
				seen.refused++;
				expect(`${error.message}${error.stack}`).not.toContain(CANARY);
				return;
			}
			seen.accepted++;
			expect(connect.href).not.toContain(CANARY);
			expect([connect.username, connect.password, connect.search, connect.hash]).toEqual(["", "", "", ""]);
			if (token && connect.protocol !== "https:") expect(["localhost", "[::1]"]).toContain(connect.hostname);
		}),
	);
	for (const count of Object.values(seen)) expect(count).toBeGreaterThan(0);
});
