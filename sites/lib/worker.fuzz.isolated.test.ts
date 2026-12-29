// Hostile URLs against the static Workers. The seed is fixed so CI is deterministic; stress with
// FUZZ_CASES and FUZZ_SEED.

import { expect, spyOn, test } from "bun:test";
import * as fc from "fast-check";
import * as Broadcast from "./broadcast";
import { isObs } from "./obs";
import worker, { createWorker } from "./worker";

fc.configureGlobal({ seed: Number(process.env.FUZZ_SEED ?? 1), numRuns: Number(process.env.FUZZ_CASES ?? 1000) });

const ORIGIN = "https://moq.watch";
// moq.pub deploys the shared Worker, and moq.watch the one that also serves the OBS page.
const WORKERS = { pub: worker, watch: createWorker({ obs: true }) };
const CANARY = "canary-token-never-echo";

const text = fc.oneof(
	{ weight: 2, arbitrary: fc.stringMatching(/^[a-z0-9./-]{1,12}$/) },
	{ weight: 1, arbitrary: fc.string({ unit: "binary", maxLength: 12 }) },
	{ weight: 1, arbitrary: fc.string({ unit: fc.constantFrom(..."./%2eEfF5c*\\@:?#&\r\n\0"), maxLength: 12 }) },
	{
		weight: 1,
		arbitrary: fc.constantFrom(
			"",
			"/",
			"//evil.example",
			"\\\\evil.example",
			"..",
			"https://evil.example",
			"a".repeat(5000),
		),
	},
);
const path = fc.oneof(
	{ weight: 3, arbitrary: fc.constant("/") },
	{
		weight: 1,
		arbitrary: fc.array(text, { maxLength: 4 }).map((parts) => `/${parts.join("/").replaceAll(/[?#]/g, "")}`),
	},
);
const query = fc.record(
	{ project: text, name: text, source: text, obs: fc.oneof(fc.constantFrom("1", "", " TRUE ", "0", "false"), text) },
	{ requiredKeys: [] },
);

test("tokens leave only in an uncached same-origin redirect", async () => {
	const seen = { redirected: 0, served: 0, obs: 0 };
	await fc.assert(
		fc.asyncProperty(path, query, fc.boolean(), fc.constantFrom("pub", "watch"), async (path, query, NOINDEX, site) => {
			const params = new URLSearchParams();
			// URLSearchParams stores USVStrings, as any real query would.
			for (const [name, value] of Object.entries(query)) params.set(name, value.toWellFormed());
			params.set("jwt", CANARY);
			const url = new URL(`${ORIGIN}${path}?${params}#jwt=${CANARY}`);

			const assets: Request[] = [];
			const env = {
				NOINDEX,
				ASSETS: {
					fetch: async (request: Request) => {
						assets.push(request);
						const page = { "/": "player", "/obs": "obs player" }[new URL(request.url).pathname];
						return new Response(page ?? "not found", { status: page ? 200 : 404 });
					},
				},
			};
			using error = spyOn(console, "error").mockImplementation(() => {});
			using warn = spyOn(console, "warn").mockImplementation(() => {});
			using log = spyOn(console, "log").mockImplementation(() => {});
			const response = await WORKERS[site].fetch(new Request(url), env);
			const body = await response.text();
			for (const spy of [error, warn, log]) expect(spy).not.toHaveBeenCalled();

			const location = response.headers.get("Location");
			const headers = [...response.headers].filter(([name]) => name !== "location");
			expect(`${body}${JSON.stringify(headers)}`).not.toContain(CANARY);

			// An OBS page's URL holds its token, so it must never become a referrer.
			const obs = site === "watch" && isObs(url);
			expect(response.headers.get("Referrer-Policy")).toBe(obs ? "no-referrer" : null);

			const { project, name } = Object.fromEntries(params);
			if (Broadcast.parse(url.pathname) || !project || !name) {
				seen.served++;
				if (obs) seen.obs++;
				// A path that names a real asset is served as itself.
				const player = obs || url.pathname === "/obs" ? "obs player" : "player";
				expect([response.status, body, location]).toEqual([200, player, null]);
				// The fallback page is fetched without the visitor's query.
				if (assets.length > 1 || (obs && url.pathname === "/"))
					expect(assets.at(-1)?.url).toBe(`${ORIGIN}${obs ? "/obs" : "/"}`);
				return;
			}
			seen.redirected++;
			expect([response.status, body, assets.length]).toEqual([302, "", 0]);
			expect(response.headers.get("Cache-Control")).toBe("no-store");
			const target = new URL(location as string, url);
			expect(location).toMatch(/^\/[^/\\]/);
			expect(target.origin).toBe(ORIGIN);
			expect(target.hash).toBe("");
			expect(target.searchParams.getAll("jwt")).toEqual([CANARY]);
			expect(target.pathname).not.toContain(CANARY);
			// It names one page, so a browser cannot be bounced twice.
			expect([target.searchParams.has("project"), target.searchParams.has("name")]).toEqual([false, false]);
		}),
	);
	// A generator that stopped reaching any outcome would prove nothing.
	for (const count of Object.values(seen)) expect(count).toBeGreaterThan(0);
});
