import * as Test from "bun:test";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import * as Path from "node:path";
import * as Util from "node:util";
import * as MoqAuth from "@moq/auth";
import * as Playwright from "playwright";
import * as Vite from "vite";
import { chromiumEnvironment } from "../../../shared/test/chromium.ts";
import { relayAddress, startAuth, startRelay } from "../../../shared/test/servers.ts";
import { parseGrant } from "../src/protocol";
import * as Room from "../worker/room";
import { LIFETIME } from "../worker/room";
import { isRenderError } from "./console.ts";
import type { Progress } from "./media.tsx";

type Kind = "camera" | "microphone";
const app = Path.resolve(import.meta.dir, "..");

Test.test("relay readiness accepts terminal styling in CI logs", () => {
	const record = 'INFO moq_relay::web: listening addr=127.0.0.1:60669 kind="http"';
	Test.expect(relayAddress(record)).toBe("127.0.0.1:60669");
	const colored = record
		.replace("addr=", "\u001b[3maddr\u001b[0m\u001b[2m=\u001b[0m")
		.replace("kind=", "\u001b[3mkind\u001b[0m\u001b[2m=\u001b[0m");
	Test.expect(relayAddress(colored)).toBe("127.0.0.1:60669");
	Test.expect(relayAddress('listening addr=127.0.0.1:444 kind="quic"')).toBeUndefined();
});

Test.test("Chromium's Linux socket path must fit in 107 bytes", () => {
	// Chromium appends 45 bytes to TMPDIR.
	const fits = "/".padEnd(62, "x");
	Test.expect(chromiumEnvironment({ TMPDIR: fits }, "linux").TMPDIR).toBe(fits);
	Test.expect(chromiumEnvironment({ TMPDIR: `${fits}/` }, "linux").TMPDIR).toBe(`${fits}/`);
	Test.expect(chromiumEnvironment({ TMPDIR: `${fits}x` }, "linux").TMPDIR).toBe("/tmp");
	Test.expect(chromiumEnvironment({ TMPDIR: `${fits.slice(0, -1)}é` }, "linux").TMPDIR).toBe("/tmp");
	Test.expect(chromiumEnvironment({ TMPDIR: `${fits}x` }, "darwin").TMPDIR).toBe(`${fits}x`);
});

Test.test("Chromium's Linux environment drops Wayland", () => {
	const fits = "/".padEnd(62, "x");
	const wayland = { WAYLAND_DISPLAY: "wayland-0", TMPDIR: fits };
	const normalized = chromiumEnvironment(wayland, "linux");
	Test.expect(normalized).toEqual({ TMPDIR: fits });
	Test.expect(wayland).toEqual({ WAYLAND_DISPLAY: "wayland-0", TMPDIR: fits });

	Test.expect(
		chromiumEnvironment({ WAYLAND_DISPLAY: "wayland-0", DISPLAY: ":0", TMPDIR: `${fits}x` }, "linux"),
	).toEqual({ DISPLAY: ":0", TMPDIR: "/tmp" });

	const darwin = { WAYLAND_DISPLAY: "wayland-0" };
	Test.expect(chromiumEnvironment(darwin, "darwin")).toBe(darwin);
	Test.expect(darwin).toEqual({ WAYLAND_DISPLAY: "wayland-0" });
});

// One relay and one Vite server for every browser test.
let relay: ReturnType<typeof startRelay>;
let relayUrl = "";
let server: Vite.ViteDevServer | undefined;
let base: URL;

Test.beforeAll(async () => {
	relay = startRelay();
	relayUrl = `ws://${await relay.ready}`;
	server = await Vite.createServer({
		root: app,
		configFile: Path.join(app, "vite.config.ts"),
		server: { host: "127.0.0.1", port: 0, strictPort: false, open: false },
	});
	await server.listen();
	const local = server.resolvedUrls?.local[0];
	if (!local) throw new Error("Vite did not report a local URL");
	base = new URL(local);
});

Test.afterAll(async () => {
	const cleanup = await Promise.allSettled([active?.browser.close(), server?.close(), relay?.close()]);
	const failures = cleanup.filter((result) => result.status === "rejected").map((result) => result.reason);
	if (failures.length) throw new AggregateError(failures, "Browser test cleanup failed");
});

// Fake capture devices stand in for cameras and a microphone. Chromium fixes each camera's format by its
// index: I420, then Y16 (a 16-bit depth camera, whose frames no VideoEncoder accepts), then MJPEG.
const FAKE_MEDIA = [
	"--use-fake-device-for-media-stream=device-count=3",
	"--use-fake-ui-for-media-stream",
	"--autoplay-policy=no-user-gesture-required",
];

const SWIFTSHADER = [
	...FAKE_MEDIA,
	"--use-angle=swiftshader",
	"--enable-unsafe-swiftshader",
	// The room page collects garbage before it reopens a camera.
	"--js-flags=--expose-gc",
];
const AUTOPLAY_BLOCKED = [
	"--use-fake-device-for-media-stream=device-count=3",
	"--use-fake-ui-for-media-stream",
	"--use-angle=swiftshader",
	"--enable-unsafe-swiftshader",
	"--autoplay-policy=document-user-activation-required",
];
const DEFAULT: string[] = [];

// These tests run serially, grouped by launch flags. Keep only one GPU process alive.
let active: { args: string[]; browser: Playwright.Browser } | undefined;
async function launch(args: string[]): Promise<Playwright.Browser> {
	if (active?.args === args && active.browser.isConnected()) return active.browser;
	await active?.browser.close();
	const browser = await Playwright.chromium.launch({
		channel: "chromium",
		headless: true,
		args,
		env: chromiumEnvironment(),
	});
	active = { args, browser };
	return browser;
}

// Track only this test's peers. A timed-out test can still be unwinding when the next one starts.
async function session(args: string[]) {
	const browser = await launch(args);
	const contexts: Playwright.BrowserContext[] = [];
	return {
		async newPage(options?: Playwright.BrowserContextOptions) {
			const context = await browser.newContext(options);
			contexts.push(context);
			return context.newPage();
		},
		pages: () => contexts.flatMap((context) => context.pages()),
		close: () => Promise.all(contexts.map((context) => context.close())),
	};
}

Test.test(
	"input controls recover capture and remote decoded media",
	async () => {
		const peers = await session(FAKE_MEDIA);
		try {
			const publisher = await peers.newPage();
			const viewer = await peers.newPage();
			const errors: string[] = [];
			for (const page of [publisher, viewer]) page.on("pageerror", (error) => errors.push(error.message));
			// Both pages capture or play through this browser and the host's default audio output. Where its clock stands
			// still, no microphone check can ever pass, so name the host rather than time out on a decode.
			const clock = await viewer.evaluate(async () => {
				const context = new AudioContext({ latencyHint: "interactive" });
				try {
					// Opening the output device can take a while; only a running context's clock should move.
					await Promise.race([context.resume(), new Promise((resolve) => setTimeout(resolve, 5000))]);
					const start = { audio: context.currentTime, wall: performance.now() };
					await new Promise((resolve) => setTimeout(resolve, 1000));
					const rate = ((context.currentTime - start.audio) * 1000) / (performance.now() - start.wall);
					return { state: context.state, rate };
				} finally {
					await context.close();
				}
			});
			if (clock.rate < 0.25)
				throw new Error(
					`This host's audio output is stalled: a ${clock.state} AudioContext advanced at ${clock.rate.toFixed(2)}x real time, so no audio can play`,
				);
			const url = new URL("test/media.html", base);
			url.searchParams.set("relay", relayUrl);
			for (const kind of ["camera", "microphone"] as const) {
				const missing = await peers.newPage();
				url.searchParams.set("missing", kind);
				await missing.goto(url.href);
				await missing.waitForFunction(() => window.mediaTest);
				const input = missing.getByRole("switch", { name: `Toggle ${kind}`, exact: true });
				await input.click();
				// The capture's NotFoundError must not replace the unavailable state with Retry.
				await missing.waitForFunction((kind) => {
					const state = window.mediaTest.state();
					return state[`${kind}Devices`] === 0 && !!state[`${kind}Error`];
				}, kind);
				Test.expect(await input.getAttribute("data-state")).toBe("unavailable");
				Test.expect(await input.getAttribute("aria-busy")).toBe("false");
				Test.expect(await missing.getByRole("button", { name: `Retry ${kind}` }).count()).toBe(0);
				await missing.evaluate(() => window.mediaTest.close());
				await missing.context().close();
			}
			url.searchParams.delete("missing");
			await publisher.goto(url.href);
			url.searchParams.set("viewer", "");
			await viewer.goto(url.href);
			await Promise.all([publisher, viewer].map((page) => page.waitForFunction(() => window.mediaTest)));
			const control = (kind: Kind) => publisher.getByRole("switch", { name: `Toggle ${kind}`, exact: true });
			const live = async (kind: Kind) => {
				await publisher.waitForFunction((kind) => !!window.mediaTest.state()[kind], kind);
				Test.expect(await control(kind).getAttribute("data-state")).toBe("live");
			};
			const off = async (kind: Kind) => {
				await control(kind).click();
				await publisher.waitForFunction((kind) => !window.mediaTest.state()[kind], kind);
				Test.expect(await control(kind).getAttribute("aria-checked")).toBe("false");
			};
			// Wait until every term of `progress` holds on the viewer, naming on timeout those that never did.
			const reached = async (progress: Progress) => {
				try {
					await viewer.waitForFunction(
						(progress) => Object.values(window.mediaTest.reached(progress)).every(Boolean),
						progress,
						{ timeout: 15_000 },
					);
				} catch (error) {
					if (!(error instanceof Playwright.errors.TimeoutError)) throw error;
					const [terms, state] = await viewer.evaluate(
						(progress) => [window.mediaTest.reached(progress), window.mediaTest.state()] as const,
						progress,
					);
					const failed = Object.entries(terms).flatMap(([term, held]) => (held ? [] : [term]));
					throw new Error(
						`Viewer never reached ${failed.join(", ")} for ${JSON.stringify(progress)}, with AudioContext ${JSON.stringify(state.audioContext)}: ${JSON.stringify(state)}`,
						{ cause: error },
					);
				}
			};
			const decoded = async (kind: Kind) => {
				// Media encoded before this check may be an earlier capture's, so require newer media.
				const since = await publisher.evaluate((kind) => window.mediaTest.state().encoded[kind], kind);
				const before = await viewer.evaluate(() => window.mediaTest.state());
				if (kind === "camera") {
					await reached({ kind: "video", since, frames: before.videoFrames ?? 0 });
					return;
				}
				await reached({ kind: "audio", since, bytes: before.audioBytes ?? 0 });
				// Once the current capture is sounding, any later loud render quantum is its own.
				await reached({ kind: "sound", loud: await viewer.evaluate(() => window.mediaTest.state().loud) });
			};
			for (let cycle = 0; cycle < 3; cycle++) {
				for (const kind of ["camera", "microphone"] as const) {
					await control(kind).click();
					await live(kind);
				}
				await decoded("camera");
				await decoded("microphone");
				for (const kind of ["camera", "microphone"] as const) await off(kind);
				await publisher.waitForFunction(() => window.mediaTest.state().liveTracks === 0);
			}
			for (const stage of ["support", "flush", "final flush"] as const) {
				// Hold native codec promises while retaining real encoding, transport, and decoding.
				console.info(`Recovering from a held native codec ${stage}`);
				if (stage === "final flush") {
					await control("camera").click();
					await live("camera");
					await decoded("camera");
					await publisher.evaluate(() => window.mediaTest.codec("flush"));
					await off("camera");
				} else {
					await publisher.evaluate((stage) => window.mediaTest.codec(stage), stage);
					await control("camera").click();
					await publisher.waitForFunction(() => window.mediaTest.state().held > 0);
					await off("camera");
				}
				await publisher.waitForFunction(() => window.mediaTest.state().held > 0);
				await publisher.evaluate(() => window.mediaTest.codec(undefined));
				await control("camera").click();
				await live("camera");
				await decoded("camera");
				Test.expect(await publisher.evaluate(() => window.mediaTest.state().held)).toBeGreaterThan(0);
				await publisher.evaluate(() => window.mediaTest.release());
				await off("camera");
			}
			for (const kind of ["camera", "microphone"] as const) {
				// New intent must win even when the old browser permission request never settles.
				await publisher.evaluate((kind) => window.mediaTest.mode(kind, "hold"), kind);
				await control(kind).click();
				await publisher.waitForFunction(() => window.mediaTest.state().held === 1);
				Test.expect(await control(kind).getAttribute("data-state")).toBe("pending");
				await off(kind);
				await control(kind).click();
				await live(kind);
				await decoded(kind);
				await publisher.evaluate(() => window.mediaTest.release());
				await publisher.waitForFunction(() => window.mediaTest.state().liveTracks === 1);
				await off(kind);
				// A terminal refusal has an explicit retry without a reload or a two-click reset.
				await publisher.evaluate((kind) => window.mediaTest.mode(kind, "deny"), kind);
				await control(kind).click();
				const retry = publisher.getByRole("button", { name: `Retry ${kind}`, exact: true });
				await retry.waitFor({ state: "visible" });
				Test.expect(await control(kind).getAttribute("data-state")).toBe("failed");
				Test.expect(
					await retry.evaluate(
						(button) => document.getElementById(button.getAttribute("aria-describedby") ?? "")?.textContent,
					),
				).toContain("permission was refused.");
				await retry.click();
				await live(kind);
				await decoded(kind);
				// Switching between browser selection and an explicit device restarts capture too.
				const previous = await publisher.evaluate((kind) => window.mediaTest.state()[kind], kind);
				await publisher.evaluate((kind) => window.mediaTest.choose(kind), kind);
				await publisher.waitForFunction(
					({ kind, previous }) => {
						const track = window.mediaTest.state()[kind];
						return track && track !== previous;
					},
					{ kind, previous },
				);
				await decoded(kind);
				if (kind === "microphone") {
					// Selecting the current device can also cancel a pending request from the menu.
					const selected = await publisher.evaluate(() => window.mediaTest.state().selectedMicrophone);
					if (!selected) throw new Error("Missing selected microphone");
					await off(kind);
					await publisher.evaluate(() => window.mediaTest.mode("microphone", "hold"));
					await control(kind).click();
					await publisher.waitForFunction(() => window.mediaTest.state().held === 1);
					await publisher.getByLabel("Microphone settings", { exact: true }).click();
					await publisher.getByRole("button", { name: selected, exact: true }).click();
					Test.expect(await control(kind).getAttribute("aria-checked")).toBe("false");
					await publisher.evaluate(() => window.mediaTest.release());
					await publisher.waitForFunction(() => window.mediaTest.state().liveTracks === 0);
					await control(kind).click();
					await live(kind);
					await decoded(kind);
				}
				// Device loss opens a fresh track and the existing remote decoder follows it.
				const before = await publisher.evaluate((kind) => window.mediaTest.state()[kind], kind);
				await publisher.evaluate((kind) => window.mediaTest.end(kind), kind);
				await publisher.waitForFunction(
					({ kind, before }) => {
						const track = window.mediaTest.state()[kind];
						return track && track !== before;
					},
					{ kind, before },
				);
				await decoded(kind);
				await off(kind);
			}
			// Picking a camera opens only that one, whether capture is off or live on the other.
			const devices = await publisher.evaluate(() => window.mediaTest.state().cameras ?? []);
			Test.expect(devices).toHaveLength(3);
			// Skip the depth camera, which can't be encoded.
			const cameras = [devices[0], devices[2]];
			for (const enabled of [false, true]) {
				for (const label of [...cameras, ...cameras]) {
					const before = await publisher.evaluate(() => window.mediaTest.state());
					await publisher.getByRole("button", { name: "Camera settings", exact: true }).click();
					await publisher.getByRole("button", { name: label, exact: true }).click();
					await publisher.waitForFunction((previous) => {
						const track = window.mediaTest.state().camera;
						return track && track !== previous;
					}, before.camera);
					const opened = await publisher.evaluate(() => window.mediaTest.state().opened);
					Test.expect(opened.slice(before.opened.length)).toEqual([label]);
					if (!enabled) await off("camera");
					else await publisher.getByRole("button", { name: "Camera settings", exact: true }).click();
				}
				if (!enabled) {
					await control("camera").click();
					await live("camera");
				}
			}
			await decoded("camera");
			await off("camera");
			for (const kind of ["camera", "microphone"] as const) {
				await publisher.evaluate((kind) => window.mediaTest.mode(kind, "hold"), kind);
				await control(kind).click();
			}
			await publisher.waitForFunction(() => window.mediaTest.state().held === 2);
			await publisher.evaluate(() => {
				window.mediaTest.close();
				window.mediaTest.release();
			});
			await publisher.waitForFunction(() => window.mediaTest.state().liveTracks === 0);
			const final = await viewer.evaluate(() => window.mediaTest.state());
			Test.expect(final.videoError).toBeUndefined();
			Test.expect(final.audioError).toBeUndefined();
			await viewer.evaluate(() => window.mediaTest.close());
			Test.expect(errors).toEqual([]);
		} catch (error) {
			console.error(relay.log);
			throw error;
		} finally {
			await peers.close();
		}
	},
	90_000,
);

// What a room page last saw, and what its camera delivers now. A page whose main thread is stuck never answers, so
// give up after 3 s; the unanswered evaluate settles once its context closes.
async function report(page: Playwright.Page): Promise<unknown> {
	let timer: ReturnType<typeof setTimeout> | undefined;
	const silent = new Promise<string>((resolve) => {
		timer = setTimeout(() => resolve("no answer within 3 s"), 3_000);
	});
	const answer = page.evaluate(async () => {
		const room = window.roomTest;
		return room && { ...room.state(), direct: await room.direct() };
	});
	try {
		return await Promise.race([answer.catch(String), silent]);
	} finally {
		clearTimeout(timer);
	}
}

Test.test(
	"room tiles draw each peer through WebGL and again after a lost context",
	async () => {
		const peers = await session(SWIFTSHADER);
		const errors: string[] = [];
		const pages: Playwright.Page[] = [];
		try {
			// SwiftShader fills the full-page canvas on the CPU every frame, which at the default
			// 1280x720 starves both pages' encoders and decoders on a small CI runner.
			const viewport = { width: 320, height: 240 };
			const alice = await peers.newPage({ viewport });
			const bob = await peers.newPage({ viewport });
			pages.push(alice, bob);
			for (const page of pages) {
				page.on("pageerror", (error) => errors.push(error.message));
				page.on("console", (message) => {
					if (isRenderError(message.text())) errors.push(message.text());
				});
			}
			const url = new URL("test/room.html", base);
			url.searchParams.set("relay", relayUrl);
			for (const [page, name] of [
				[alice, "alice"],
				[bob, "bob"],
			] as const) {
				url.searchParams.set("name", name);
				await page.goto(url.href);
			}
			// Each page shows exactly the other's tile, drawn from a frame its peer encoded after this
			// check began, so neither a replayed nor an already buffered frame passes.
			const drawn = async (page: Playwright.Page, peer: Playwright.Page, previous?: number) => {
				const since = await peer.evaluate(() => window.roomTest.state().encoded);
				await page.waitForFunction(
					({ previous, since }) => {
						const { remotes } = window.roomTest.state();
						return remotes.length === 1 && remotes[0].textures !== previous && (remotes[0].drawn ?? -1) > since;
					},
					{ previous, since },
					{ timeout: 10_000 },
				);
			};
			await Promise.all([drawn(alice, bob), drawn(bob, alice)]);

			const before = await alice.evaluate(() => window.roomTest.state().remotes[0].textures);
			await alice.evaluate(() => window.roomTest.lose());
			await alice.waitForFunction(() => !window.roomTest.state().context, undefined, { timeout: 5_000 });
			Test.expect(await alice.evaluate(() => window.roomTest.state().outage)).toBe("lost");
			await alice.evaluate(() => window.roomTest.restore());
			// Restoration finishes in an async event, so sample bob's encoder only once it has, or a frame
			// encoded in between could seed the new textures and pass.
			await alice.waitForFunction(() => window.roomTest.state().context, undefined, { timeout: 5_000 });
			Test.expect(await alice.evaluate(() => window.roomTest.state().outage)).toBeUndefined();
			await drawn(alice, bob, before);

			for (const page of pages) {
				Test.expect(await page.evaluate(() => window.roomTest.state().errors)).toEqual([]);
				await page.evaluate(() => window.roomTest.close());
			}
			Test.expect(errors).toEqual([]);
		} catch (error) {
			// A timed out wait names no failing condition, so report what each page last saw. The error
			// and logs go first.
			console.error(error);
			console.error("page errors:", JSON.stringify(errors));
			console.error(relay.log);
			const states = await Promise.all(pages.map(report));
			for (const [index, state] of states.entries()) {
				console.error(`room page ${index} state:`, JSON.stringify(state));
			}
			throw error;
		} finally {
			await peers.close();
		}
	},
	// Above the waitForFunction timeouts (10 + 5 + 5 + 10 s) plus launch, page loads, and the 3 s
	// reports, so a timed out wait still prints its diagnostics before bun's limit.
	60_000,
);

Test.test(
	"room closes every video frame as cameras, peers, and the GL context come and go",
	async () => {
		const peers = await session(SWIFTSHADER);
		try {
			const viewport = { width: 320, height: 240 };
			const errors: string[] = [];
			const join = async (name: string) => {
				const page = await peers.newPage({ viewport });
				page.on("pageerror", (error) => errors.push(error.message));
				page.on("console", (message) => {
					if (isRenderError(message.text())) errors.push(message.text());
				});
				const url = new URL("test/room.html", base);
				url.searchParams.set("relay", relayUrl);
				// Named apart from the other tests' peers, since they share the relay.
				url.searchParams.set("name", `frames-${name}`);
				await page.goto(url.href);
				return page;
			};
			const state = (page: Playwright.Page) => page.evaluate(() => window.roomTest.state());
			// Wait for our tile and each peer's to show video past `since`, or the avatar when it is undefined.
			const shows = (page: Playwright.Page, local: boolean, remotes: (number | undefined)[]) =>
				page
					.waitForFunction(
						({ local, remotes }) => {
							const state = window.roomTest.state();
							return (
								state.local.showing === local &&
								state.remotes.length === remotes.length &&
								state.remotes.every(({ frame }, index) => {
									const since = remotes[index];
									return since === undefined ? frame === undefined : (frame ?? -1) > since;
								})
							);
						},
						{ local, remotes },
						{ timeout: 15_000 },
					)
					.catch(async (error) => {
						// A tile stuck on its last picture times out here, so name what holds each frame. A peer's
						// missing picture can be its own camera's fault, so report every page.
						const pages = peers.pages();
						const states = await Promise.all(
							pages.map(async (page) => [new URL(page.url()).searchParams.get("name"), await report(page)]),
						);
						const name = new URL(page.url()).searchParams.get("name");
						throw new Error(
							`${name} never showed ${JSON.stringify({ local, remotes })}: ${Util.inspect(Object.fromEntries(states), { depth: 6 })}`,
							{ cause: error },
						);
					});
			// With every camera off, nothing may still hold a frame.
			const drained = async (page: Playwright.Page, stage: string) => {
				await page
					.waitForFunction(() => window.roomTest.state().open.length === 0, undefined, { timeout: 5_000 })
					.catch(() => {});
				Test.expect({ stage, open: (await state(page)).open }).toEqual({ stage, open: [] });
			};
			const cameras = async (pages: [Playwright.Page, Playwright.Page], enabled: boolean) => {
				await Promise.all(pages.map((page) => page.evaluate((on) => window.roomTest.camera(on), enabled)));
				// Only media encoded after this point counts, not an earlier capture's.
				const encoded = await Promise.all(pages.map(async (page) => (await state(page)).encoded));
				const [first, second] = encoded.map((since) => (enabled ? since : undefined));
				await Promise.all([shows(pages[0], enabled, [second]), shows(pages[1], enabled, [first])]);
			};

			const alice = await join("alice");
			let bob = await join("bob");
			const both = (): [Playwright.Page, Playwright.Page] => [alice, bob];
			await cameras(both(), true);

			for (let cycle = 0; cycle < 3; cycle++) {
				await cameras(both(), false);
				for (const page of both()) await drained(page, `cameras off ${cycle}`);
				await cameras(both(), true);
			}

			// Skip the middle device, a depth camera that can't be encoded.
			const { devices } = await state(alice);
			Test.expect(devices).toHaveLength(3);
			for (const device of [devices[2], devices[0], devices[2]]) {
				await alice.evaluate((id) => window.roomTest.device(id), device);
				await alice.waitForFunction((id) => window.roomTest.state().local.device === id, device);
				await cameras(both(), true);
			}

			// Frames keep arriving while the context is lost, with no texture to take them.
			await alice.evaluate(() => window.roomTest.lose());
			await alice.waitForFunction(() => !window.roomTest.state().context);
			await cameras(both(), false);
			await drained(alice, "cameras off without a context");
			await cameras(both(), true);
			await alice.evaluate(() => window.roomTest.restore());
			await alice.waitForFunction(() => window.roomTest.state().context);

			for (let cycle = 0; cycle < 2; cycle++) {
				await bob.evaluate(() => window.roomTest.close());
				await drained(bob, `left ${cycle}`);
				await bob.context().close();
				await shows(alice, true, []);
				bob = await join("bob");
				await cameras(both(), true);
			}

			for (const page of both()) {
				await page.evaluate(() => window.roomTest.close());
				await drained(page, "closed");
				const { errors, stale } = await state(page);
				Test.expect({ errors, stale }).toEqual({ errors: [], stale: 0 });
			}
			Test.expect(errors).toEqual([]);
		} catch (error) {
			console.error(relay.log);
			throw error;
		} finally {
			await peers.close();
		}
	},
	90_000,
);

Test.test(
	"a tile says when its video froze or failed, and a retry plays it again",
	async () => {
		const peers = await session(SWIFTSHADER);
		try {
			const join = async (name: string, params: Record<string, string> = {}) => {
				const page = await peers.newPage({ viewport: { width: 320, height: 240 } });
				page.setDefaultTimeout(15_000);
				const url = new URL("test/room.html", base);
				url.search = new URLSearchParams({ relay: relayUrl, name: `trouble-${name}`, ...params }).toString();
				await page.goto(url.href);
				return page;
			};
			const alice = await join("alice", { layout: "grid" });
			const bob = await join("bob", { broken: "", controls: "", layout: "grid" });
			const plays = async () => {
				const since = await alice.evaluate(() => window.roomTest.state().encoded);
				await bob.waitForFunction((since) => (window.roomTest.state().remotes[0]?.frame ?? -1) > since, since);
			};

			// A decoder that works again doesn't bring back a player that gave up, but a retry does.
			// The wrapped toolbar must leave the button reachable on a narrow screen.
			const failed = bob.getByText("Video failed", { exact: true });
			await failed.waitFor();
			const retry = bob.getByRole("button", { name: /^Retry / });
			// The tile animates into place. Measure all three controls in the same frame.
			const { retryBottom, muteTop, chatTop } = await bob.evaluate(
				({ retry, mute, chat }) => ({
					retryBottom: retry.getBoundingClientRect().bottom,
					muteTop: mute.getBoundingClientRect().top,
					chatTop: chat.getBoundingClientRect().top,
				}),
				{
					retry: await retry.elementHandle(),
					mute: await bob.getByRole("button", { name: /^Mute / }).elementHandle(),
					chat: await bob.locator("#chat").elementHandle(),
				},
			);
			Test.expect(retryBottom).toBeLessThanOrEqual(chatTop);
			Test.expect(retryBottom).toBeLessThanOrEqual(muteTop);
			// Opening a context menu during a drag can swallow mouseup. The first click must still retry.
			const duringDrag = await retry.evaluate((button) => {
				window.dispatchEvent(new MouseEvent("mousedown", { button: 0 }));
				const passthrough = getComputedStyle(button).pointerEvents;
				window.dispatchEvent(new MouseEvent("contextmenu"));
				window.roomTest.decoding("working");
				return passthrough;
			});
			Test.expect(duringDrag).toBe("none");
			await retry.click();
			await plays();
			await failed.waitFor({ state: "detached" });

			const buffering = bob.getByText("Buffering", { exact: true });
			await buffering.waitFor({ state: "hidden" });
			await bob.evaluate(() => window.roomTest.decoding("frozen"));
			await buffering.waitFor();
			await bob.evaluate(() => window.roomTest.decoding("working"));
			await buffering.waitFor({ state: "hidden" });
			await plays();

			for (const page of [alice, bob]) await page.evaluate(() => window.roomTest.close());
			Test.expect((await bob.evaluate(() => window.roomTest.state())).open.length).toBe(0);
		} catch (error) {
			console.error(relay.log);
			throw error;
		} finally {
			await peers.close();
		}
	},
	60_000,
);

Test.test(
	"WebSocket peers see the cursor and dragged tile before release",
	async () => {
		const peers = await session(SWIFTSHADER);
		try {
			const viewport = { width: 320, height: 240 };
			const alice = await peers.newPage({ viewport });
			const bob = await peers.newPage({ viewport, hasTouch: true });
			const errors: string[] = [];
			for (const page of [alice, bob]) page.on("pageerror", (error) => errors.push(error.message));
			const url = new URL("test/room.html", base);
			url.searchParams.set("relay", `${relayUrl}/motion`);
			url.searchParams.set("websocket", "");
			url.searchParams.set("name", "alice");
			await alice.goto(url.href);
			// The remote cursor overlay needs the room's pointer-events-none or it can end the drag.
			await alice.addStyleTag({ url: new URL("index.css", base).href });
			// Grab our tile while it is the only one in the room, so no other can cover it.
			await alice.waitForFunction(() => window.roomTest.motion().centered);
			await alice.mouse.move(160, 120);
			await alice.mouse.down();

			url.searchParams.set("name", "bob");
			await bob.goto(url.href);
			await alice.mouse.move(240, 60);
			// Both the pointer and the tile's target should track the press at (3/4, 1/4).
			await bob.waitForFunction(() => {
				const { cursor, drag, target } = window.roomTest.motion();
				return [cursor, drag, target].every((point) => point?.x === 0.25 && point.y === -0.25);
			});
			for (const page of [alice, bob]) {
				Test.expect(await page.evaluate(() => window.roomTest.motion().websocket)).toBe(true);
			}
			await alice.mouse.up();
			await bob.waitForFunction(() => {
				const { drag, snapshot } = window.roomTest.motion();
				return !drag && snapshot?.x === 0.25 && snapshot.y === -0.25;
			});
			for (const page of [alice, bob]) await page.evaluate(() => window.roomTest.close());
			Test.expect(errors).toEqual([]);
		} finally {
			await peers.close();
		}
	},
	// Allow for Chromium startup and both room pages, as in the other two-peer tests.
	60_000,
);

Test.test(
	"viewers label a screen share with its owner's name",
	async () => {
		// Fake UI also accepts the screen picker.
		const peers = await session(SWIFTSHADER);
		try {
			const join = async (name: string) => {
				const page = await peers.newPage({ viewport: { width: 320, height: 240 } });
				await page.addInitScript((name) => localStorage.setItem("settings.account.name", name), name);
				const url = new URL("test/room.html", base);
				url.searchParams.set("relay", relayUrl);
				url.searchParams.set("name", `share-${name}`);
				await page.goto(url.href);
				return page;
			};
			const ada = await join("Ada");
			const bob = await join("Bob");
			await ada.evaluate(() => window.roomTest.share());
			// Labels stay transparent until hovered, so wait for the text rather than for it to be visible.
			await bob
				.getByText("Ada's Screen (screen)", { exact: true })
				.first()
				.waitFor({ state: "attached", timeout: 15_000 });
			for (const page of [ada, bob]) await page.evaluate(() => window.roomTest.close());
		} catch (error) {
			console.error(relay.log);
			throw error;
		} finally {
			await peers.close();
		}
	},
	60_000,
);

Test.test(
	"multi-tile spatial SwiftShader keeps every remote video decoder live without falling behind",
	async () => {
		const peers = await session(SWIFTSHADER);
		const errors: string[] = [];
		const pages: Playwright.Page[] = [];
		try {
			const join = async (name: string, viewport: { width: number; height: number }) => {
				const page = await peers.newPage({ viewport });
				pages.push(page);
				page.on("pageerror", (error) => errors.push(error.message));
				page.on("console", (message) => {
					if (isRenderError(message.text())) errors.push(message.text());
				});
				const url = new URL("test/room.html", base);
				url.searchParams.set("relay", `${relayUrl}/multitile`);
				url.searchParams.set("name", name);
				await page.goto(url.href);
				return page;
			};
			// Viewer renders 4 live video tiles continuously over the animated spatial background in SwiftShader.
			const viewer = await join("viewer", { width: 960, height: 540 });
			const publishers = await Promise.all([
				join("pub-1", { width: 320, height: 240 }),
				join("pub-2", { width: 320, height: 240 }),
				join("pub-3", { width: 320, height: 240 }),
			]);

			await viewer.waitForFunction(
				() => {
					const { remotes } = window.roomTest.state();
					return remotes.length === 3 && remotes.every((remote) => remote.drawn !== undefined);
				},
				undefined,
				{ timeout: 15_000 },
			);

			const windowMs = 2_500;
			await viewer.evaluate(() => window.roomTest.resetMetrics());
			await new Promise((resolve) => setTimeout(resolve, windowMs));
			const [metrics, state] = await viewer.evaluate(
				() => [window.roomTest.decodeMetrics(), window.roomTest.state()] as const,
			);

			Test.expect(metrics.draws).toBeGreaterThan(0);
			Test.expect(metrics.uploads).toBeGreaterThan(0);
			Test.expect(metrics.decoders).toHaveLength(3);
			for (const stream of metrics.decoders) {
				// Every remote decoder must keep advancing with live media without accumulating a backlog.
				Test.expect(stream.frames).toBeGreaterThanOrEqual(10);
				Test.expect(stream.spanMs).toBeGreaterThanOrEqual(windowMs * 0.5);
				Test.expect(stream.endQueue).toBeLessThanOrEqual(5);
			}
			Test.expect(state.errors).toEqual([]);
			Test.expect(state.stale).toBe(0);

			for (const page of [viewer, ...publishers]) await page.evaluate(() => window.roomTest.close());
			Test.expect(errors).toEqual([]);
		} catch (error) {
			console.error(relay.log);
			throw error;
		} finally {
			await peers.close();
		}
	},
	60_000,
);

// Direct media tests dial WebSocket, while the room API supplies an HTTP relay URL.
function roomGrant(relay: string, id: string) {
	return parseGrant({ relay: relay.replace(/^ws:/, "http:"), path: `guest/${id}`, token: "test", lifetime: LIFETIME });
}

function refusingRelay(onDial: () => void) {
	return Bun.serve({
		hostname: "127.0.0.1",
		port: 0,
		fetch: () => {
			onDial();
			return new Response("refused", { status: 403 });
		},
	});
}

// These budgets include launching Chromium, which a loaded host can stretch past bun's 5 s default.
Test.test(
	"the private preview hands live devices to the room without opening them again",
	async () => {
		const peers = await session(SWIFTSHADER);
		try {
			const page = await peers.newPage({ viewport: { width: 390, height: 844 } });
			let joins = 0;
			await page.route("**/room/preview/join", (route) => {
				joins++;
				return route.fulfill({ json: roomGrant(relayUrl, "preview") });
			});
			await page.goto(new URL("@preview", base).href);
			await page.getByRole("button", { name: "Join muted" }).waitFor();
			const tracks = await page.evaluateHandle(() => {
				const opened: MediaStreamTrack[] = [];
				const media = navigator.mediaDevices;
				const capture = media.getUserMedia.bind(media);
				media.getUserMedia = async (constraints) => {
					const stream = await capture(constraints);
					opened.push(...stream.getTracks());
					return stream;
				};
				return opened;
			});
			for (const kind of ["camera", "microphone"]) {
				await page.getByRole("switch", { name: `Toggle ${kind}` }).click();
				await page.locator(`[aria-label="Toggle ${kind}"][data-state="live"]`).waitFor();
			}
			await page.waitForFunction(() => (document.querySelector("video")?.videoWidth ?? 0) > 0);
			await page.getByRole("meter", { name: "Microphone level" }).waitFor();
			Test.expect(joins).toBe(0);
			const devices = () => tracks.evaluate((all) => all.map((track) => [track.id, track.readyState]));
			const before = await devices();
			Test.expect(before.length).toBeGreaterThanOrEqual(2);
			await page.getByRole("button", { name: "Join room" }).click();
			await page.getByRole("textbox", { name: "Chat message" }).waitFor();
			await page.locator('[aria-label="Toggle microphone"][data-state="live"]').waitFor();
			await page.locator('[aria-label="Toggle camera"][data-state="live"]').waitFor();
			Test.expect(await devices()).toEqual(before);
			Test.expect(joins).toBe(1);
			await page.getByRole("link", { name: "Leave room" }).click();
			await page.getByRole("textbox", { name: "Room name" }).waitFor();
			await page.waitForFunction((tracks) => tracks.every((track) => track.readyState === "ended"), tracks);
		} finally {
			await peers.close();
		}
	},
	30_000,
);

Test.test(
	"Inspect MoQ stays below a wrapped room header and Retry redials with the same grant",
	async () => {
		const peers = await session(SWIFTSHADER);
		try {
			let refused = Promise.withResolvers<void>();
			await using refusing = refusingRelay(() => refused.resolve());
			const page = await peers.newPage({ viewport: { width: 390, height: 844 } });
			let joins = 0;
			await page.route("**/room/offline/join", (route) => {
				joins++;
				return route.fulfill({
					json: roomGrant(`http://127.0.0.1:${refusing.port}/offline`, "offline"),
				});
			});
			await page.goto(new URL("@offline", base).href);
			await page.getByRole("button", { name: "Join muted" }).click();
			const banner = page.getByRole("alert").filter({ hasText: "Couldn't connect to this hang" });
			await Promise.all([banner.waitFor(), refused.promise]);
			await page.getByRole("button", { name: /Offline.*Inspect MoQ/ }).click();
			const panel = page.getByRole("region", { name: "Network diagnostics" });
			const top = await panel.evaluate((el) => el.getBoundingClientRect().top);
			Test.expect(top).toBeGreaterThanOrEqual(await banner.evaluate((el) => el.getBoundingClientRect().bottom));

			refused = Promise.withResolvers<void>();
			await banner.getByRole("button", { name: "Retry" }).click();
			await refused.promise;
			await banner.waitFor();
			Test.expect(joins).toBe(1);
		} finally {
			await peers.close();
		}
	},
	30_000,
);

Test.test(
	"a browser without WebGL2 gets the room page's fallback",
	async () => {
		const peers = await session(["--disable-webgl"]);
		try {
			const page = await peers.newPage();
			const errors: string[] = [];
			page.on("pageerror", (error) => errors.push(error.message));
			await page.goto(new URL("@smoke", base).href);
			Test.expect(await page.evaluate(() => !document.createElement("canvas").getContext("webgl2"))).toBe(true);
			await page.getByRole("heading", { name: "WebGL2 is required" }).waitFor();
			Test.expect(errors).toEqual([]);
		} finally {
			await peers.close();
		}
	},
	30_000,
);

// Whether the page's document came from a reload and finished loading; runs inside the page.
const reloaded = () =>
	document.readyState === "complete" &&
	(performance.getEntriesByType("navigation")[0] as PerformanceNavigationTiming).type === "reload";

// Like the fallback test, these budgets include launching Chromium.
// While a deploy spreads, the single-page fallback answers a bundle the serving version lacks with index.html.
Test.test(
	"a page whose entry bundle fails to load reloads once",
	async () => {
		const peers = await session(DEFAULT);
		try {
			const page = await peers.newPage();
			const documents: string[] = [];
			page.on("request", (request) => {
				if (request.isNavigationRequest()) documents.push(request.url());
			});
			await page.route("**/src/index.tsx", (route) =>
				route.fulfill({ status: 200, contentType: "text/html", body: "<!doctype html>" }),
			);
			await page.goto(base.href, { waitUntil: "commit" });
			await page.waitForFunction(reloaded);
			// The reloaded page failed the same way, and its error handler ran before its load event, without reloading.
			Test.expect(documents).toEqual([base.href, base.href]);
			Test.expect(await page.evaluate(() => sessionStorage.getItem("hang-reload"))).toContain(
				new URL("src/index.tsx", base).href,
			);
		} finally {
			await peers.close();
		}
	},
	30_000,
);

Test.test(
	"a lazy chunk failing to load reloads once per entry bundle",
	async () => {
		const peers = await session(DEFAULT);
		try {
			const page = await peers.newPage();
			// A guard left by another entry bundle, as from the deploy before, must not block this page's reload.
			await page.addInitScript(() => {
				if ((performance.getEntriesByType("navigation")[0] as PerformanceNavigationTiming).type !== "reload") {
					sessionStorage.setItem("hang-reload", JSON.stringify(["https://hang.live/assets/index-previous.js"]));
				}
			});
			await page.goto(base.href);
			// Vite's preload helper dispatches this event when a lazy chunk's import rejects, and throws unless it is prevented.
			const fail = () =>
				page.evaluate(() => {
					const event = new Event("vite:preloadError", { cancelable: true });
					window.dispatchEvent(event);
					return event.defaultPrevented;
				});
			Test.expect(await fail()).toBe(true);
			await page.waitForFunction(reloaded);
			Test.expect(await fail()).toBe(false);
		} finally {
			await peers.close();
		}
	},
	30_000,
);

Test.test(
	"autoplay-blocked spectators unlock audio in one click and watch errors stay above the canvas",
	async () => {
		const dir = mkdtempSync(Path.join(tmpdir(), "hang-autoplay-"));
		const keyPath = Path.join(dir, "root.jwk");
		const key = await MoqAuth.Key.generate("HS256");
		const secret = JSON.stringify(key);
		writeFileSync(keyPath, secret);
		const auth = startAuth(keyPath);
		const authedRelay = startRelay(await auth.ready);
		const env: Room.Relay = {
			RELAY_URL: `http://${await authedRelay.ready}`,
			RELAY_PREFIX: "demo",
			RELAY_SECRET: secret,
		};
		const peers = await session(AUTOPLAY_BLOCKED);
		try {
			const viewport = { width: 480, height: 360 };
			const trackContexts = () => {
				const contexts: AudioContext[] = [];
				(window as unknown as { __audioContexts?: AudioContext[] }).__audioContexts = contexts;
				const Native = window.AudioContext;
				window.AudioContext = new Proxy(Native, {
					construct(target, args, newTarget) {
						const ctx = Reflect.construct(target, args, newTarget) as AudioContext;
						contexts.push(ctx);
						return ctx;
					},
				});
			};
			const routeRoom = (page: Playwright.Page) =>
				page.route("**/room/autoplay/*", async (route) => {
					const req = route.request();
					const res = await Room.route(
						new Request(req.url(), { method: req.method(), headers: req.headers(), body: req.postData() ?? undefined }),
						env,
					);
					if (!res) return route.fallback();
					return route.fulfill({
						status: res.status,
						headers: Object.fromEntries(res.headers),
						body: await res.text(),
					});
				});

			const pub = await peers.newPage({ viewport });
			await pub.addInitScript(() => localStorage.setItem("settings.account.name", "Speaker"));
			await routeRoom(pub);
			await pub.goto(new URL("@autoplay", base).href);
			await pub.getByRole("switch", { name: "Toggle microphone", exact: true }).click();
			await pub.locator('[role="switch"][aria-label="Toggle microphone"][data-state="live"]').waitFor();
			await pub.getByRole("button", { name: "Join room", exact: true }).click();
			await pub.getByRole("textbox", { name: "Chat message", exact: true }).waitFor();
			await pub.locator('[role="switch"][aria-label="Toggle microphone"][data-state="live"]').waitFor();

			// Playwright's evaluate/waitFor pass CDP userGesture: true, which activates autoplay policy.
			// Read DOM and AudioContext state with userGesture: false until the real mouse click lands.
			const passive = async (page: Playwright.Page) => {
				const cdp = await page.context().newCDPSession(page);
				const read = async <T>(expression: string): Promise<T> => {
					const reply = await cdp.send("Runtime.evaluate", {
						expression: `(${expression})`,
						userGesture: false,
						returnByValue: true,
						awaitPromise: true,
					});
					if (reply.exceptionDetails) {
						throw new Error(reply.exceptionDetails.exception?.description ?? reply.exceptionDetails.text);
					}
					return reply.result.value as T;
				};
				const waitFor = async <T>(expression: string, timeoutMs = 15_000): Promise<T> => {
					const deadline = Date.now() + timeoutMs;
					for (;;) {
						const value = await read<T | undefined>(expression);
						if (value) return value;
						if (Date.now() >= deadline) throw new Error(`Timed out waiting for passive condition: ${expression}`);
						await new Promise((resolve) => setTimeout(resolve, 50));
					}
				};
				return { read, waitFor };
			};

			// Spectator 1 arrives unmuted with zero user gestures: Tap to enable sound appears in a live region and unlocks.
			const viewer1 = await peers.newPage({ viewport });
			await viewer1.addInitScript(trackContexts);
			await routeRoom(viewer1);
			const p1 = await passive(viewer1);
			await viewer1.goto(new URL("@autoplay?watch", base).href);
			const ready1 = await p1.waitFor<{
				active: boolean;
				watchingRole: string | null;
				states: AudioContextState[];
				rect: { x: number; y: number };
			}>(`(() => {
				const states = (window.__audioContexts ?? []).map((c) => c.state);
				const watching = [...document.querySelectorAll("nav span")].find((el) => el.textContent?.trim() === "Watching");
				const button = [...document.querySelectorAll('[role="status"] button')].find(
					(el) => el.textContent?.trim() === "Tap to enable sound",
				);
				if (!watching || !button || states.length === 0) return undefined;
				const r = button.getBoundingClientRect();
				return {
					active: navigator.userActivation.hasBeenActive,
					watchingRole: watching.getAttribute("role"),
					states,
					rect: { x: r.left + r.width / 2, y: r.top + r.height / 2 },
				};
			})()`);
			Test.expect(ready1.active).toBe(false);
			Test.expect(ready1.watchingRole).toBeNull();
			Test.expect(ready1.states.some((state) => state === "suspended")).toBe(true);
			await viewer1.mouse.click(ready1.rect.x, ready1.rect.y);
			await p1.waitFor<boolean>(`(() => {
				const states = (window.__audioContexts ?? []).map((c) => c.state);
				const button = [...document.querySelectorAll("button")].find(
					(el) => el.textContent?.trim() === "Tap to enable sound",
				);
				return !button && states.length > 0 && states.every((s) => s === "running");
			})()`);

			// Spectator 2 arrives muted with zero user gestures: one click on Toggle mute unlocks audio immediately.
			const viewer2 = await peers.newPage({ viewport });
			await viewer2.addInitScript(trackContexts);
			await viewer2.addInitScript(() => localStorage.setItem("settings.audio.enabled", "false"));
			await routeRoom(viewer2);
			const p2 = await passive(viewer2);
			await viewer2.goto(new URL("@autoplay?watch", base).href);
			const ready2 = await p2.waitFor<{
				active: boolean;
				states: AudioContextState[];
				unlockCount: number;
				checked: string | null;
				rect: { x: number; y: number };
			}>(`(() => {
				const states = (window.__audioContexts ?? []).map((c) => c.state);
				const speaker = [...document.querySelectorAll("li")].some((el) => el.textContent?.trim() === "Speaker");
				const mute = document.querySelector('button[role="switch"][aria-label="Toggle mute"]');
				if (!speaker || !mute || states.length === 0) return undefined;
				const r = mute.getBoundingClientRect();
				const unlockCount = [...document.querySelectorAll("button")].filter(
					(el) => el.textContent?.trim() === "Tap to enable sound",
				).length;
				return {
					active: navigator.userActivation.hasBeenActive,
					states,
					unlockCount,
					checked: mute.getAttribute("aria-checked"),
					rect: { x: r.left + r.width / 2, y: r.top + r.height / 2 },
				};
			})()`);
			Test.expect(ready2.active).toBe(false);
			Test.expect(ready2.states.some((state) => state === "suspended")).toBe(true);
			Test.expect(ready2.unlockCount).toBe(0);
			Test.expect(ready2.checked).toBe("false");
			await viewer2.mouse.click(ready2.rect.x, ready2.rect.y);
			await p2.waitFor<boolean>(`(() => {
				const states = (window.__audioContexts ?? []).map((c) => c.state);
				const mute = document.querySelector('button[role="switch"][aria-label="Toggle mute"]');
				const unlock = [...document.querySelectorAll("button")].some(
					(el) => el.textContent?.trim() === "Tap to enable sound",
				);
				return mute?.getAttribute("aria-checked") === "true" && !unlock && states.length > 0 && states.every((s) => s === "running");
			})()`);

			// Watch error renders inside WebLayout above the fixed .room-canvas so header/footer stay clickable.
			const failed = await peers.newPage({ viewport });
			await failed.route("**/room/broken/watch", (route) =>
				route.fulfill({ status: 503, contentType: "text/plain", body: "Relay signing is unavailable" }),
			);
			await failed.goto(new URL("@broken?watch", base).href);
			const alert = failed.getByRole("alert");
			await alert.waitFor();
			Test.expect(await alert.textContent()).toContain("@broken");
			Test.expect(await failed.getByRole("link", { name: "Join call" }).getAttribute("href")).toBe("/@broken");
			const hits = await failed.evaluate(() => {
				const hit = (selector: string) => {
					const el = document.querySelector(selector);
					if (!el) return null;
					const rect = el.getBoundingClientRect();
					const top = document.elementFromPoint(rect.left + rect.width / 2, rect.top + rect.height / 2);
					return !!top && (el === top || el.contains(top));
				};
				return { header: hit("header a"), footer: hit('footer a[href="/privacy"]') };
			});
			Test.expect(hits).toEqual({ header: true, footer: true });
		} finally {
			await Promise.allSettled([peers.close(), authedRelay.close(), auth.close()]);
			rmSync(dir, { recursive: true, force: true });
		}
	},
	60_000,
);
