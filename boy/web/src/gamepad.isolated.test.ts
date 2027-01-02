import { expect, test } from "bun:test";
import { stubGlobals } from "../../../shared/test/test.ts";
import { GAMEPAD_BUTTONS, GamepadMask, Gamepads, type PadLike } from "./gamepad.ts";

function pad(pressed: number[], { axes = [0, 0], mapping = "standard", index = 0 }: Partial<PadLike> = {}): PadLike {
	return { index, mapping, axes, buttons: Array.from({ length: 17 }, (_, i) => ({ pressed: pressed.includes(i) })) };
}

test("a standard pad maps by position, with the stick doubling the D-pad", () => {
	const pads = new Gamepads();
	expect([...pads.poll([null, pad([])])]).toEqual([]);
	expect([...pads.poll([pad([0, 9])])]).toEqual(["b", "start"]);
	expect([...pads.poll([pad([1, 8])])]).toEqual(["a", "select"]);
	expect([...pads.poll([pad([12, 15])])]).toEqual(["up", "right"]);
	expect([...pads.poll([pad([14], { axes: [-1, 1] })])]).toEqual(["down", "left"]);
	// Drift is not a direction.
	expect([...pads.poll([pad([], { axes: [0.3, -0.3] })])]).toEqual([]);
	// Shoulder buttons do nothing, and a pad may report fewer buttons than the mapping names.
	expect([...pads.poll([pad([4, 5, 6, 7])])]).toEqual([]);
	expect([...pads.poll([{ index: 0, mapping: "standard", axes: [], buttons: [{ pressed: true }] }])]).toEqual(["b"]);
});

test("an unmapped pad uses its stick, never guessed D-pad buttons", () => {
	const pads = new Gamepads();
	pads.poll([pad([], { mapping: "" })]);
	expect([...pads.poll([pad([1, 12], { mapping: "", axes: [1, 0] })])]).toEqual(["right", "a"]);
});

test("a pad counts once its stick has been centered", () => {
	const pads = new Gamepads();
	const pedals = (y: number) => pad([1], { axes: [0, y], mapping: "" });
	expect([...pads.poll([pedals(1)])]).toEqual([]);
	expect([...pads.poll([pedals(0)])]).toEqual(["a"]);
	expect([...pads.poll([pedals(1)])]).toEqual(["down", "a"]);
	// Unplugging it forgets that, and releases what it held.
	expect([...pads.poll([null])]).toEqual([]);
	expect([...pads.poll([pedals(1)])]).toEqual([]);
});

test("several pads play together", () => {
	expect([...new Gamepads().poll([pad([0]), pad([1], { index: 1 })])]).toEqual(["b", "a"]);
});

test("a browser or page without gamepads holds nothing", () => {
	{
		using _none = stubGlobals({ navigator: {} });
		expect(new Gamepads().poll().size).toBe(0);
	}
	using _denied = stubGlobals({
		navigator: {
			getGamepads() {
				throw new Error("SecurityError");
			},
		},
	});
	expect(new Gamepads().poll().size).toBe(0);
});

test("GamepadMask returns the exact 8-bit bitmask and handles unplugging and high pad indices", () => {
	const pads = new GamepadMask();
	const bit = (name: (typeof GAMEPAD_BUTTONS)[number]) => 1 << GAMEPAD_BUTTONS.indexOf(name);
	expect(pads.poll([pad([0, 9]), pad([1, 12], { index: 35 })])).toBe(bit("b") | bit("start") | bit("a") | bit("up"));
	// Unplugging the high-index pad drops its centered state cleanly.
	expect(pads.poll([pad([])])).toBe(0);
	expect(pads.poll([pad([1], { index: 35, axes: [0, 1], mapping: "" })])).toBe(0);
});
