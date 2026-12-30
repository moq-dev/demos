import { expect, test } from "bun:test";
import "../../test/test-dom.ts";
import { create } from "./dom.ts";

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
