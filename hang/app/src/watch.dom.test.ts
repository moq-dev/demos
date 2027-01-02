import { expect, mock, spyOn, test } from "bun:test";
import { yieldNow } from "@moq/clock";
import * as Catalog from "@moq/hang/catalog";
import * as Moq from "@moq/net";
import { Signal } from "@moq/signals";
import * as Api from "./api";
import { Join } from "./join";
import { Canvas } from "./room/canvas";

// Supply a room origin without a network or GPU. Keep the actual router, grants, roster and tiles.
const origin = new Moq.Origin.Producer();
let canvas: Canvas;
let session: ConstructorParameters<typeof Join>[0];
mock.module("./room/canvas", () => ({
	Canvas: class extends Canvas {
		override readonly supported = true;
		constructor(element: HTMLCanvasElement) {
			super(element);
			canvas = this;
		}
	},
}));
mock.module("./join", () => ({
	Join: class extends Join {
		constructor(props: ConstructorParameters<typeof Join>[0]) {
			super(props);
			props.connection.enabled?.set(false);
			Object.assign(props.connection, { origin: new Signal(origin) });
			session = props;
		}
	},
}));

test("watch skips prejoin and devices, follows real announcements, and leaves before Join call previews", async () => {
	const capture = mock(async () => {
		throw new Error("unexpected capture");
	});
	const enumerateDevices = mock(async () => []);
	Object.defineProperty(navigator, "mediaDevices", {
		value: Object.assign(new EventTarget(), { enumerateDevices, getUserMedia: capture, getDisplayMedia: capture }),
	});
	const watch = spyOn(Api, "watch").mockResolvedValue({ relay: "https://relay.test/a", token: "read", lifetime: 600 });
	const join = spyOn(Api, "join").mockImplementation(() => new Promise(() => {}));
	location.href = "https://hang.test/@a?watch";
	const page = document.body.appendChild(document.createElement("div"));
	page.id = "hang";
	await import("./index");
	await yieldNow();
	expect(watch).toHaveBeenCalledTimes(1);
	expect(session.identity.peek()).toBeUndefined();
	expect(page.textContent).toContain("Watching");
	const watchingBadge = [...page.querySelectorAll("nav span")].find((el) => el.textContent?.trim() === "Watching");
	expect(watchingBadge?.getAttribute("role")).toBeNull();
	// Polite live region for autoplay unlock must exist in the DOM before the button appears.
	const soundRegion = [...page.querySelectorAll('[role="status"]')].find((el) => !el.closest("nav, header"));
	expect(soundRegion).toBeDefined();
	expect(soundRegion?.textContent).toBe("");
	expect(page.querySelector(".prejoin, #chat, moq-publish-support")).toBeNull();
	expect(canvas.scene.peek()).toBeUndefined();
	origin.route(Moq.Path.from("guest/alice/camera")).broadcast.createTrack(Catalog.TRACK);
	await yieldNow();
	expect(page.querySelector("li")?.textContent).toBe("guest/alice");
	expect(canvas.scene.peek()).toBeDefined();
	expect(capture).not.toHaveBeenCalled();
	expect(enumerateDevices).not.toHaveBeenCalled();
	const link = page.querySelector<HTMLAnchorElement>('nav a[href="/@a"]');
	expect(link?.textContent).toBe("Join call");
	link?.click();
	await yieldNow();
	expect(watch.mock.calls[0][1].aborted).toBe(true);
	expect(page.textContent).toContain("Join muted");
	expect(page.textContent).not.toContain("Watching");
	expect(join).not.toHaveBeenCalled();
	expect(canvas.scene.peek()).toBeUndefined();
	expect(capture).not.toHaveBeenCalled();
	origin.close();
});
