import { expect, test } from "bun:test";
import "../../test/test-dom.ts";
import { Effect } from "@moq/signals";
import { create, render, setClass } from "./dom.ts";

test("className and classList contribute to the same element", () => {
	const el = create("div", { className: "card active", classList: ["active", "online"] });
	expect([...el.classList]).toEqual(["card", "active", "online"]);
});

test("conflicting content fails before moving children", () => {
	const child = create("span", { textContent: "child" });
	const parent = create("div", {}, "first ", child);
	for (const options of [{ textContent: "" }, { innerHTML: "<b>lost</b>" }]) {
		expect(() => create("div", options, child)).toThrow("children");
	}
	expect(parent.textContent).toBe("first child");
	expect(parent.lastChild).toBe(child);
	expect(create("div", { innerHTML: "<b>ok</b>" }).textContent).toBe("ok");
});

test("render cleans up only its own remaining children, including fragments and primitives", () => {
	const effect = new Effect();
	const parent = create("div", {}, "host");
	const moved = create("span");
	const removed = create("em");
	const fragment = document.createDocumentFragment();
	fragment.append(moved, removed, "text");
	render(effect, parent, () => [fragment, [0, true, undefined, null]]);
	setClass(effect, parent, "playing", "active");
	expect(parent.textContent).toBe("hosttext0true");
	expect(parent.className).toBe("playing active");
	const other = create("div", {}, moved);
	removed.remove();
	effect.close();
	expect(parent.textContent).toBe("host");
	expect(parent.className).toBe("");
	expect(other.firstChild).toBe(moved);
});
