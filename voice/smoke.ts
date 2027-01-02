// Calls a synthetic agent from headless Chromium through a private, authenticated relay, with the real token
// Worker minting the ticket. Run it with `just voice-smoke`.
import { strict as assert } from "node:assert";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import * as Auth from "@moq/auth";
import { chromium } from "playwright";
import { createServer, type Plugin } from "vite";
import { chromiumOptions } from "../shared/test/chromium.ts";
import { smoke } from "../shared/test/smoke.ts";
import type {} from "./test/agent.ts";
import { ticket, type VoiceEnv } from "./worker/voice.ts";

const PROJECT = "voicesmoke";
const SECRET = "turnstile-secret";
const CHALLENGE = "passes-the-challenge";

// Turnstile is the one party that can't run here.
const realFetch = globalThis.fetch;
const siteverify = async (url: Parameters<typeof fetch>[0], init?: RequestInit) => {
	if (String(url) !== "https://challenges.cloudflare.com/turnstile/v0/siteverify") return realFetch(url, init);
	const form = init?.body as FormData;
	const success = form.get("secret") === SECRET && form.get("response") === CHALLENGE;
	return Response.json({ success, hostname: "127.0.0.1" });
};
globalThis.fetch = Object.assign(siteverify, { preconnect: realFetch.preconnect });

/** Serve `/voice/token` from the Worker, as Cloudflare does in front of the page. */
function tokenEndpoint(env: VoiceEnv): Plugin {
	return {
		name: "voice-token",
		configureServer(server) {
			server.middlewares.use("/voice/token", async (req, res, next) => {
				try {
					const chunks: Uint8Array[] = [];
					for await (const chunk of req) chunks.push(chunk);
					const request = new Request(`http://${req.headers.host}/voice/token`, {
						method: req.method,
						headers: { "Content-Type": req.headers["content-type"] ?? "", "CF-Connecting-IP": "127.0.0.1" },
						body: chunks.length ? Buffer.concat(chunks) : undefined,
					});
					const response = await ticket(request, env);
					res.writeHead(response.status, Object.fromEntries(response.headers));
					res.end(await response.text());
				} catch (error) {
					next(error);
				}
			});
		},
	};
}

await smoke(async (t) => {
	const dir = mkdtempSync(join(tmpdir(), "voice-smoke-"));
	t.defer(() => rmSync(dir, { recursive: true, force: true }));
	const file = join(dir, "root.jwk");
	await t.run("moq", "auth", "generate", "--out", file);
	const jwk = readFileSync(file, "utf8");
	const key = Auth.Key.parse(jwk);
	const relay = await t.relay(file);

	/** The project's relay URL, for a party with these grants. */
	const access = async (grants: { publish?: string[]; subscribe?: string[] }) => {
		const url = new URL(`/${PROJECT}`, relay);
		const expires = Math.floor(Date.now() / 1000) + 600;
		url.searchParams.set("jwt", await Auth.Key.sign(key, { root: PROJECT, ...grants, expires }));
		return encodeURIComponent(url.href);
	};

	const origin = await t.serve((server) =>
		createServer({
			root: import.meta.dir,
			plugins: [
				tokenEndpoint({
					VOICE_PROJECT: PROJECT,
					VOICE_KEY: jwk,
					TURNSTILE_SECRET_KEY: SECRET,
					VOICE_RATE_LIMIT: { limit: async () => ({ success: true }) },
				}),
			],
			server: { middlewareMode: true, open: false, ws: { server } },
		}),
	);
	const browser = await t.open(() =>
		chromium.launch(
			chromiumOptions(
				"--use-fake-device-for-media-stream",
				"--use-fake-ui-for-media-stream",
				"--autoplay-policy=no-user-gesture-required",
			),
		),
	);

	const agent = await browser.newPage();
	t.observe("agent", agent);
	const calls = () => agent.evaluate(() => window.voiceCalls);
	await agent.goto(
		`${origin}/test/agent.html?url=${await access({ publish: ["voice"], subscribe: ["viewer/voice"] })}`,
	);

	const page = await browser.newPage();
	t.observe("caller", page);
	await page.addInitScript((challenge) => {
		let micOpens = 0;
		const devices = navigator.mediaDevices;
		const getUserMedia = devices.getUserMedia.bind(devices);
		devices.getUserMedia = (constraints) => {
			micOpens++;
			return getUserMedia(constraints);
		};
		Object.defineProperty(window, "__voiceMicOpens", { get: () => micOpens });
		window.turnstile = {
			render: (_container, { callback }) => {
				callback(challenge);
				return "widget";
			},
			remove: () => {},
		};
	}, CHALLENGE);
	const voice = page.locator("moq-voice");
	const status = async (text: RegExp) => {
		await voice
			.locator('[role="status"]', { hasText: text })
			.waitFor()
			.catch(async (cause) => {
				const actual = await voice.locator('[role="status"]').textContent();
				throw new Error(`the call shows "${actual}", not ${text}. Agent: ${JSON.stringify(await calls())}`, { cause });
			});
	};
	const lead = async () => Number.parseFloat((await voice.locator(".buffer-lead__value").textContent()) ?? "");
	const leads = (secs: number) =>
		page.waitForFunction((secs) => {
			const value = document.querySelector("moq-voice")?.shadowRoot?.querySelector(".buffer-lead__value");
			return Number.parseFloat(value?.textContent ?? "") >= secs;
		}, secs);
	const button = (name: string) => voice.getByRole("button", { name, exact: true });
	/** The AI's word, once its underline shows this much of its audio's journey. */
	const underlined = (word: string, packet: string) =>
		voice.locator(`.turn--ai p span[style*="--_${packet}"]`, { hasText: word }).waitFor();

	const call = async (index: number) => {
		await button("Start talking").click();
		await status(/^Live\./);
		await leads(5);
		// Each word is its own element, with no text between them.
		await voice.locator(".turn--you", { hasText: "Isthison?" }).waitFor();
		await voice.locator(".turn--ai", { hasText: "Loudandclear" }).waitFor();
		// The reply plays through its first word while its last is still ahead.
		await Promise.all([underlined("Loud", "delivered"), underlined("clear", "buffered")]);
		const before = await lead();
		await page.waitForFunction((before) => {
			const value = document.querySelector("moq-voice")?.shadowRoot?.querySelector(".buffer-lead__value");
			const lead = Number.parseFloat(value?.textContent ?? "");
			return lead > 0 && lead < before - 0.5;
		}, before);
		assert((await calls())[index].microphone, "the agent heard no microphone audio");
		const micOpens = await page.evaluate(() => (window as unknown as { __voiceMicOpens: number }).__voiceMicOpens);
		assert.equal(micOpens, index + 1, `expected ${index + 1} getUserMedia open(s), got ${micOpens}`);
	};
	const hangup = async (index: number) => {
		await button("Stop").click();
		await button("Start talking").waitFor();
		await page.waitForFunction(() => {
			const value = document.querySelector("moq-voice")?.shadowRoot?.querySelector(".buffer-lead__value");
			return Number.parseFloat(value?.textContent ?? "") === 0;
		});
		// Withdrawal and the final group travel on different streams. Observe both outcomes.
		await agent.waitForFunction(
			(index) => {
				const call = window.voiceCalls[index];
				return call.gone && (call.ended || call.error !== undefined);
			},
			index,
			{ timeout: 5_000 },
		);
		const { error, messages, ended } = (await calls())[index];
		assert.equal(error, undefined);
		assert.equal(ended, true);
		assert.deepEqual(messages, ["client-ready", "session-ending"]);
	};

	await t.step("the agent is on call", async () => {
		const query = new URLSearchParams({ full: "", "site-key": "smoke", "token-url": "/voice/token" });
		await page.goto(`${origin}/?${query}&url=${await access({ subscribe: ["voice/status"] })}`);
		await status(/^5 minutes, English, self-hosted preview \(0\/4 active\)/);
	});
	await t.step("a call is picked up and its reply plays from the buffer", () => call(0));
	await t.step("hanging up tells the agent and withdraws the caller", () => hangup(0));
	await t.step("a second call gets a fresh session", async () => {
		await call(1);
		await hangup(1);
		const ids = (await calls()).map(({ id }) => id);
		assert.equal(new Set(ids).size, 2);
	});
});
