import { describe, expect, test } from "bun:test";
import jsQR from "jsqr";
import * as Share from "./share";

const site = "https://moq.watch";
const broadcast = { project: "try", name: "0123456789.hang" };
const watch = "https://moq.watch/try/0123456789.hang";

/** Rasterize the SVG's one-unit-per-module path and read it like a phone would. */
function scan(svg: string): string | undefined {
	const size = Number(svg.match(/viewBox="0 0 (\d+) \1"/)?.[1]);
	const pixels = new Uint8ClampedArray(size * size * 4).fill(255);
	const modules = [...svg.matchAll(/M(\d+),(\d+)h(\d+)v(\d+)h-\d+z/g)];
	expect(modules.length).toBeGreaterThan(0);
	for (const [, x, y, w, h] of modules.map((match) => match.map(Number))) {
		for (let row = y; row < y + h; row++) {
			for (let col = x; col < x + w; col++) pixels.fill(0, (row * size + col) * 4, (row * size + col) * 4 + 3);
		}
	}
	return jsQR(pixels, size, size)?.data;
}

describe("share", () => {
	test("the QR code scans as the bare watch URL, without the publish token", () => {
		const params = new URLSearchParams({ jwt: "publish-secret", source: "camera" });
		const url = Share.url(broadcast, params, site);
		if (!url) throw new Error("expected a watch URL");
		expect(url.href).toBe(watch);

		const scanned = scan(Share.qr(url));
		expect(scanned).toBe(watch);
		expect(scanned).not.toContain("jwt");
		expect(scanned).not.toContain("publish-secret");
	});

	test("only try broadcasts on the default relay have a watch link", () => {
		const jwt = new URLSearchParams({ jwt: "publish-secret" });
		expect(Share.url({ project: "demo", name: "bbb" }, jwt, site)).toBeUndefined();
		expect(Share.url(broadcast, new URLSearchParams({ relay: "https://relay.example.com" }), site)).toBeUndefined();
		expect(Share.url(broadcast, new URLSearchParams({ cloudflare: "draft-16" }), site)).toBeUndefined();
	});
});

test("only names accepted by the try API can be shared", () => {
	for (const name of [
		"abc123/camera.hang",
		"012345678i.hang",
		"0123456789",
		"0123456789.hang/child",
		"012345678.hang",
	]) {
		expect(Share.url({ project: "try", name }, new URLSearchParams(), site)).toBeUndefined();
	}
});
