import { afterAll, beforeAll, beforeEach, expect, spyOn, test } from "bun:test";
import { render } from "@solidjs/web";
import { createComponent } from "solid-js";
import * as Api from "./api";
import type { Canvas } from "./room/canvas";
import Settings from "./settings";

const { Sup } = await import("./sup");

// The Worker never answers, so the page stays connecting and dials nothing.
const join = spyOn(Api, "join").mockImplementation(() => new Promise(() => {}));
const root = document.createElement("div");
const settle = () => new Promise<void>((resolve) => setImmediate(resolve));

beforeAll(() => {
	location.href = "https://hang.test/@friends";
	Object.defineProperty(navigator, "mediaDevices", {
		value: Object.assign(new EventTarget(), {
			enumerateDevices: async () => [],
			getUserMedia: () => new Promise(() => {}),
		}),
	});
	document.body.append(root);
});
afterAll(() => join.mockRestore());
beforeEach(() => join.mockClear());

const open = (room: string) =>
	render(() => createComponent(Sup, { canvas: { supported: true } as Canvas, room }), root);

function click(label: string) {
	const button = [...root.querySelectorAll("button")].find((el) => el.textContent?.trim() === label);
	if (!button) throw new Error(`Missing ${label}`);
	button.click();
}

test("a room link previews privately and joins muted with the edited name in one click", async () => {
	const leave = open("a");
	try {
		await settle();
		expect(join).not.toHaveBeenCalled();
		expect(Settings.camera.enabled.peek()).toBe(false);
		expect(Settings.microphone.enabled.peek()).toBe(false);
		const input = root.querySelector("input");
		if (!input) throw new Error("missing display name");
		input.value = "  Ada  ";
		input.dispatchEvent(new Event("input", { bubbles: true }));
		await settle();
		click("Join muted");
		await settle();
		expect(join.mock.calls.map(([room]) => room)).toEqual(["a"]);
		// A slow grant must not let a second click turn a muted join into a live one.
		expect(root.querySelector("fieldset")?.disabled).toBe(true);
		expect(Settings.account.name.peek()).toBe("Ada");
		expect(localStorage.getItem("settings.account.name")).toBe("Ada");
		expect(Settings.camera.enabled.peek()).toBe(false);
		expect(Settings.microphone.enabled.peek()).toBe(false);
	} finally {
		leave();
	}
});

test("muted entry discards preview choices and leaving resets both devices for the next room", async () => {
	const leave = open("a");
	try {
		Settings.camera.enabled.set(true);
		Settings.microphone.enabled.set(true);
		await settle();
		click("Join muted");
		expect(Settings.camera.enabled.peek()).toBe(false);
		expect(Settings.microphone.enabled.peek()).toBe(false);
		await settle();
		Settings.camera.enabled.set(true);
		Settings.microphone.enabled.set(true);
	} finally {
		leave();
	}
	const left = open("b");
	expect(join.mock.calls.map(([room]) => room)).toEqual(["a"]);
	expect(Settings.camera.enabled.peek()).toBe(false);
	expect(Settings.microphone.enabled.peek()).toBe(false);
	left();
});

test("a failed grant offers a way home and a fresh attempt without entering the room", async () => {
	join.mockRejectedValueOnce(new Error("Offline"));
	const leave = open("friends");
	try {
		click("Join muted");
		await settle();
		expect(root.querySelector('[role="alert"]')?.textContent).toContain("Offline");
		expect(root.querySelector("a")?.getAttribute("href")).toBe("/");
		click("Retry");
		await settle();
		expect(root.textContent).toContain("Connecting…");
		expect(join.mock.calls.map(([room]) => room)).toEqual(["friends", "friends"]);
	} finally {
		leave();
	}
});
