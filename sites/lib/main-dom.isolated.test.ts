import { expect, mock, test } from "bun:test";
import { GlobalRegistrator } from "@happy-dom/global-registrator";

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

async function open(site: "pub" | "watch", path: string) {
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
