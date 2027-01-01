import { expect, test } from "bun:test";
import worker from "./worker.ts";

const metadata = { size: 3, httpEtag: '"abc"', uploaded: new Date("2026-01-01T00:00:00Z") };

function bucket() {
	const calls: string[] = [];
	let cancelled = false;
	const ROM = {
		async head(key: string) {
			calls.push(`head ${key}`);
			return key === "missing.gb" ? null : metadata;
		},
		async get(key: string, { onlyIf }: { onlyIf: Headers }) {
			calls.push(`get ${key}`);
			if (key === "missing.gb") return null;
			if (onlyIf.get("If-None-Match") === metadata.httpEtag || onlyIf.has("If-Match")) return metadata;
			const body = new ReadableStream<Uint8Array>({
				start(controller) {
					controller.enqueue(new Uint8Array([1, 2, 3]));
				},
				pull(controller) {
					controller.close();
				},
				cancel() {
					cancelled = true;
				},
			});
			return { ...metadata, body };
		},
	};
	return {
		calls,
		cancelled: () => cancelled,
		fetch(path: string, method = "GET", headers = {}) {
			const request = new Request("https://rom.moq.dev/", { method, headers });
			// Preserve raw paths a URL constructor would normalize before the Worker sees them.
			Object.defineProperty(request, "url", { value: `https://rom.moq.dev/${path}` });
			return worker.fetch(request, { ROM });
		},
	};
}

test("GET decodes one ROM key and streams its bytes with metadata", async () => {
	const rom = bucket();
	for (const ext of ["gb", "GBC", "nes"]) {
		const response = await rom.fetch(`A%20game.${ext}?v=2`);
		expect(response.status).toBe(200);
		expect(response.headers.get("Content-Type")).toBe(
			ext === "nes" ? "application/x-nes-rom" : "application/octet-stream",
		);
		expect(response.headers.get("Content-Length")).toBe("3");
		expect(response.headers.get("ETag")).toBe(metadata.httpEtag);
		expect(response.headers.get("X-Content-Type-Options")).toBe("nosniff");
		expect(await response.bytes()).toEqual(new Uint8Array([1, 2, 3]));
	}
	expect(rom.calls).toEqual(["get A game.gb", "get A game.GBC", "get A game.nes"]);
});

test("HEAD opens no R2 body, including cache hits and missing objects", async () => {
	const rom = bucket();
	const response = await rom.fetch("x.gb", "HEAD");
	expect(response.status).toBe(200);
	expect(response.body).toBeNull();
	expect(response.headers.get("Content-Length")).toBe("3");
	expect((await rom.fetch("x.gb", "HEAD", { "If-None-Match": 'W/"abc"' })).status).toBe(304);
	expect((await rom.fetch("missing.gb", "HEAD")).status).toBe(404);
	expect(rom.calls).toEqual(["head x.gb", "head x.gb", "head missing.gb"]);
});

test("conditional GET passes validators to R2 and never leaks a body", async () => {
	const rom = bucket();
	const response = await rom.fetch("x.gb", "GET", { "If-None-Match": metadata.httpEtag });
	expect(response.status).toBe(304);
	expect(response.body).toBeNull();
	expect(response.headers.get("ETag")).toBe(metadata.httpEtag);
	expect(response.headers.get("X-Content-Type-Options")).toBe("nosniff");
	expect(rom.cancelled()).toBe(false);
	expect((await rom.fetch("x.gb", "GET", { "If-Match": '"old"' })).status).toBe(412);
	expect((await rom.fetch("x.gb", "GET", { "If-Modified-Since": metadata.uploaded.toUTCString() })).status).toBe(304);
	expect(rom.cancelled()).toBe(true);
	expect((await rom.fetch("missing.gb")).status).toBe(404);
});

test("method and key checks run before storage", async () => {
	const rom = bucket();
	const refused = await rom.fetch("x.gb", "POST");
	expect(refused.status).toBe(405);
	expect(refused.headers.get("Allow")).toBe("GET, HEAD");
	for (const path of [
		"",
		"/",
		".",
		"..",
		".gb",
		"private",
		"x.exe",
		"x.gb.txt",
		"x.gba",
		"/x.gb",
		"a//x.gb",
		"dir/x.gb",
		"a/../x.gb",
		"%2e%2e/x.gb",
		"..%2fx.gb",
		"..%5Cx.gb",
		"%252fsecret.gb",
		"a\\x.gb",
		"%00.gb",
		"x%0a.gb",
		"%.gb",
		"%ff.gb",
	]) {
		for (const method of ["GET", "HEAD"]) {
			const response = await rom.fetch(path, method);
			expect(response.status, path).toBe(404);
			expect(response.headers.get("X-Content-Type-Options")).toBe("nosniff");
		}
	}
	expect(rom.calls).toEqual([]);
});
