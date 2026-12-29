import { expect, test } from "bun:test";
import { Signal } from "@moq/signals";
import { render } from "@solidjs/web";
import { createComponent, flush } from "solid-js";
import type { Demo } from "../room/demo";
import { DemoStream } from "./demo";

const settle = async () => {
	await new Promise<void>((resolve) => setImmediate(resolve));
	flush();
};

test("the demo control offers only what the room allows", async () => {
	const demo = {
		enabled: new Signal(false),
		alone: new Signal(false),
		crowded: new Signal(false),
		problem: new Signal<string | undefined>(undefined),
	};
	const root = document.body.appendChild(document.createElement("div"));
	const dispose = render(() => createComponent(DemoStream, { demo: demo as unknown as Demo }), root);
	const buttons = () => [...root.querySelectorAll("button")].map((button) => button.textContent?.trim());
	const press = async (index: number) => {
		root.querySelectorAll("button")[index]?.click();
		await settle();
	};
	const notice = () => root.querySelector('[role="status"]')?.textContent;
	try {
		expect(buttons()).toEqual([]);
		demo.alone.set(true);
		await settle();
		expect(buttons()).toEqual(["Add demo stream"]);

		await press(0);
		expect(demo.enabled.peek()).toBe(true);
		expect(buttons()).toEqual(["Remove demo stream"]);
		demo.problem.set("The demo stream is offline");
		await settle();
		expect(notice()).toBe("The demo stream is offline");

		demo.alone.set(false);
		demo.crowded.set(true);
		await settle();
		expect(notice()).toBe("Someone joined. Remove the demo stream?");
		expect(buttons()).toEqual(["Remove demo stream", "Keep it"]);
		demo.problem.set(undefined);
		await press(1);
		expect(notice()).toBe("");
		expect(buttons()).toEqual(["Remove demo stream"]);

		await press(0);
		expect(demo.enabled.peek()).toBe(false);
		expect(buttons()).toEqual([]);
	} finally {
		dispose();
		root.remove();
	}
});
