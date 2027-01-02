import { afterEach, expect, mock, test } from "bun:test";
import { GlobalRegistrator } from "@happy-dom/global-registrator";
import { Duration } from "@moq/clock";
import { Manual } from "@moq/clock/test";

GlobalRegistrator.register({ url: "https://moq.pub/" });
for (const pkg of ["@moq/publish", "@moq/watch"]) {
	mock.module(pkg, () => ({ assets: () => {} }));
	mock.module(`${pkg}/element`, () => ({}));
	mock.module(`${pkg}/ui`, () => ({}));
}

process.env.PUBLIC_WATCH_URL = "https://moq.watch";
process.env.PUBLIC_RELAY_URL = "https://relay.example/base";
process.env.PUBLIC_API_URL = "https://api.example";
const broadcast = "0123456789.hang";
const request = mock(async (_url: URL, _options: RequestInit) =>
	Response.json({
		project: "try",
		broadcast,
		watchToken: "subscribe",
		publishToken: "publish",
		expiresAt: "2099-01-01T00:00:00Z",
	}),
);
globalThis.fetch = request as unknown as typeof fetch;

afterEach(() => {
	window.dispatchEvent(new Event("pagehide"));
});

async function open(site: "pub" | "watch", path: string) {
	window.dispatchEvent(new Event("pagehide"));
	request.mockClear();
	document.body.replaceChildren();
	history.replaceState(null, "", path);
	// Each navigation executes the actual entrypoint with a fresh module instance.
	const ready = Promise.withResolvers<void>();
	const observer = new MutationObserver(() => {
		if (!document.querySelector('[role="status"]')) ready.resolve();
	});
	observer.observe(document.body, { childList: true });
	try {
		await import(`../${site}/src/main.ts?${encodeURIComponent(path)}`);
		await ready.promise;
	} finally {
		observer.disconnect();
	}
}

test("private publish keeps the reload credential out of the watch link and QR code", async () => {
	await open("pub", "/?source=camera");
	expect(request.mock.calls[0][0].pathname).toBe("/v1/try/token");
	expect(location.pathname).toBe(`/try/${broadcast}`);
	expect(new URLSearchParams(location.search).get("jwt")).toBe("publish");
	const publish = document.querySelector("moq-publish-ui moq-publish");
	expect(publish?.getAttribute("url")).toBe("https://relay.example/base/try?jwt=publish");
	expect(publish?.getAttribute("source")).toBe("camera");
	expect(publish?.querySelector("video")?.muted).toBe(true);
	expect(document.querySelector("a")?.href).toBe(`https://moq.watch/try/${broadcast}`);
	expect(document.querySelector("#share-qr svg")).not.toBeNull();
	expect(document.querySelector(".share")?.innerHTML).not.toContain("jwt=");
});

test("watching a shared path mints just its subscribe token", async () => {
	await open("watch", `/try//${broadcast}/`);
	const [url, options] = request.mock.calls[0];
	expect(url.pathname).toBe("/v1/try/watch");
	expect(JSON.parse(String(options.body))).toEqual({ broadcast });
	const watch = document.querySelector("moq-watch-ui moq-watch");
	expect(watch?.getAttribute("url")).toBe("https://relay.example/base/try?jwt=subscribe");
	expect(watch?.getAttribute("name")).toBe(broadcast);
	expect(watch?.querySelector("canvas")).not.toBeNull();
	expect(location.search).toBe("");
});

test("watch landing offers an example without minting", async () => {
	await open("watch", "/");
	expect(document.querySelector('a[href="/demo/bbb.hang"]')).not.toBeNull();
	expect(request).not.toHaveBeenCalled();
});

for (const site of ["pub", "watch"] as const) {
	const element = site === "pub" ? "moq-publish" : "moq-watch";
	test(`${site} supports an explicit broadcast on a custom relay`, async () => {
		await open(site, "/try//room/camera.hang/?relay=https://custom.example/base&jwt=explicit");
		expect(request).not.toHaveBeenCalled();
		expect(document.querySelector(element)?.getAttribute("url")).toBe("https://custom.example/base/try?jwt=explicit");
		expect(document.querySelector(element)?.getAttribute("name")).toBe("room/camera.hang");
		expect(document.querySelector(".share")).toBeNull();
	});
	test(`${site} refuses malformed relays without rendering or forwarding the token`, async () => {
		await open(site, `/try/${broadcast}?relay=bad&jwt=private-token`);
		expect(request).not.toHaveBeenCalled();
		expect(document.querySelector(element)).toBeNull();
		expect(document.querySelector('[role="alert"]')?.textContent).toContain("Invalid relay");
		expect(document.body.innerHTML).not.toContain("private-token");
	});
}

test("pub retries transient Unavailable responses when minting a private broadcast", async () => {
	const clock = new Manual();
	const installed = clock.install();
	let calls = 0;
	globalThis.fetch = mock(async () => {
		calls++;
		if (calls < 3) return Response.json({}, { status: 503 });
		return Response.json({
			project: "try",
			broadcast,
			watchToken: "subscribe",
			publishToken: "publish-retried",
			expiresAt: new Date(Manual.WALL_START.asUnixMillis() + 60_000).toISOString(),
		});
	}) as unknown as typeof fetch;
	try {
		await clock.drive(open("pub", "/?source=screen"));
		expect(calls).toBe(3);
		expect(document.querySelector("moq-publish")?.getAttribute("url")).toBe(
			"https://relay.example/base/try?jwt=publish-retried",
		);
	} finally {
		globalThis.fetch = request as unknown as typeof fetch;
		installed.close();
	}
});

test("watch retries transient Unavailable responses and renews try tokens before expiry", async () => {
	const clock = new Manual();
	const installed = clock.install();
	let calls = 0;
	globalThis.fetch = mock(async () => {
		calls++;
		if (calls === 1) return Response.json({}, { status: 503 });
		const seq = calls - 1;
		const expiresAt = new Date(clock.wall().asUnixMillis() + 60_000).toISOString();
		return Response.json({
			project: "try",
			broadcast,
			watchToken: `subscribe-${seq}`,
			expiresAt,
		});
	}) as unknown as typeof fetch;
	try {
		await clock.drive(open("watch", `/try/${broadcast}?renew=1`));
		expect(calls).toBe(2);
		const watch = document.querySelector("moq-watch");
		expect(watch?.getAttribute("url")).toBe("https://relay.example/base/try?jwt=subscribe-1");

		// Halfway to the 60 s expiry (30 s), watch renews the token and updates the url attribute.
		await clock.advance(Duration.secs(30));
		expect(calls).toBe(3);
		expect(watch?.getAttribute("url")).toBe("https://relay.example/base/try?jwt=subscribe-2");

		// Leaving the page stops further renewals.
		window.dispatchEvent(new Event("pagehide"));
		await clock.advance(Duration.secs(60));
		expect(calls).toBe(3);
	} finally {
		globalThis.fetch = request as unknown as typeof fetch;
		installed.close();
	}
});
