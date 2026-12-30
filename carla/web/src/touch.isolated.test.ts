import { afterEach, describe, expect, test } from "bun:test";
import "../../../shared/test/test-dom.ts";
import { TouchDrive } from "./touch.ts";

function mountControls(canDrive = () => true) {
	const container = document.createElement("div");
	container.className = "touch-controls";
	container.innerHTML = `
		<div class="touch-steer">
			<button class="touch-btn touch-left" type="button" data-key="a" aria-pressed="false">Left</button>
			<button class="touch-btn touch-right" type="button" data-key="d" aria-pressed="false">Right</button>
		</div>
		<div class="touch-pedals">
			<button class="touch-btn touch-gas" type="button" data-key="w" aria-pressed="false">Gas</button>
			<button class="touch-btn touch-brake" type="button" data-key=" " aria-pressed="false">Brake</button>
			<button class="touch-btn touch-rev" type="button" data-key="s" aria-pressed="false">Rev</button>
		</div>
	`;
	document.body.appendChild(container);

	const history: string[][] = [];
	const touch = new TouchDrive({
		container,
		canDrive,
		onChange: (keys) => history.push([...keys].sort()),
	});

	const btn = (selector: string) => {
		const el = container.querySelector<HTMLButtonElement>(selector);
		if (!el) throw new Error(`missing button ${selector}`);
		return el;
	};

	return {
		container,
		touch,
		history,
		left: btn(".touch-left"),
		right: btn(".touch-right"),
		gas: btn(".touch-gas"),
		brake: btn(".touch-brake"),
		rev: btn(".touch-rev"),
	};
}

function pointer(type: string, pointerId: number, init: PointerEventInit = {}) {
	return new PointerEvent(type, {
		bubbles: true,
		cancelable: true,
		pointerId,
		pointerType: "touch",
		isPrimary: pointerId === 1,
		...init,
	});
}

afterEach(() => {
	document.body.replaceChildren();
});

describe("TouchDrive", () => {
	test("captures pointers and supports simultaneous multi-touch steering and pedals", () => {
		const { touch, history, left, gas } = mountControls();
		const captured: number[] = [];
		left.setPointerCapture = (id) => captured.push(id);
		gas.setPointerCapture = (id) => captured.push(id);

		left.dispatchEvent(pointer("pointerdown", 1));
		expect(captured).toEqual([1]);
		expect(left.getAttribute("aria-pressed")).toBe("true");
		expect(left.dataset.pressed).toBe("true");
		expect([...touch.keys()]).toEqual(["a"]);

		gas.dispatchEvent(pointer("pointerdown", 2));
		expect(captured).toEqual([1, 2]);
		expect(gas.getAttribute("aria-pressed")).toBe("true");
		expect([...touch.keys()].sort()).toEqual(["a", "w"]);

		// Releasing left thumb keeps right thumb throttle engaged.
		left.dispatchEvent(pointer("pointerup", 1));
		expect(left.getAttribute("aria-pressed")).toBe("false");
		expect(left.dataset.pressed).toBeUndefined();
		expect(gas.getAttribute("aria-pressed")).toBe("true");
		expect([...touch.keys()]).toEqual(["w"]);

		gas.dispatchEvent(pointer("pointerup", 2));
		expect([...touch.keys()]).toEqual([]);
		expect(history).toEqual([["a"], ["a", "w"], ["w"], []]);
		touch.dispose();
	});

	test("cleanly releases keys on pointercancel and lostpointercapture", () => {
		const { touch, brake, rev } = mountControls();

		brake.dispatchEvent(pointer("pointerdown", 10));
		rev.dispatchEvent(pointer("pointerdown", 11));
		expect([...touch.keys()].sort()).toEqual([" ", "s"]);

		brake.dispatchEvent(pointer("pointercancel", 10));
		expect(brake.getAttribute("aria-pressed")).toBe("false");
		expect([...touch.keys()]).toEqual(["s"]);

		rev.dispatchEvent(pointer("lostpointercapture", 11));
		expect(rev.getAttribute("aria-pressed")).toBe("false");
		expect([...touch.keys()]).toEqual([]);
		touch.dispose();
	});

	test("supports sliding across the left thumb steering pad between left and right", () => {
		const { touch, left, right } = mountControls();
		left.getBoundingClientRect = () => DOMRect.fromRect({ x: 10, y: 100, width: 60, height: 60 });
		right.getBoundingClientRect = () => DOMRect.fromRect({ x: 76, y: 100, width: 60, height: 60 });

		left.dispatchEvent(pointer("pointerdown", 1, { clientX: 40, clientY: 130 }));
		expect([...touch.keys()]).toEqual(["a"]);

		// Drifting off the left outer edge keeps steering left.
		left.dispatchEvent(pointer("pointermove", 1, { clientX: 2, clientY: 130 }));
		expect([...touch.keys()]).toEqual(["a"]);

		// Sliding into the right steering button switches cleanly to right.
		left.dispatchEvent(pointer("pointermove", 1, { clientX: 90, clientY: 130 }));
		expect([...touch.keys()]).toEqual(["d"]);
		expect(left.getAttribute("aria-pressed")).toBe("false");
		expect(right.getAttribute("aria-pressed")).toBe("true");

		// Sliding back into left switches back.
		left.dispatchEvent(pointer("pointermove", 1, { clientX: 60, clientY: 130 }));
		expect([...touch.keys()]).toEqual(["a"]);
		expect(left.getAttribute("aria-pressed")).toBe("true");
		expect(right.getAttribute("aria-pressed")).toBe("false");

		left.dispatchEvent(pointer("pointerup", 1));
		expect([...touch.keys()]).toEqual([]);
		touch.dispose();
	});

	test("rejects presses when canDrive returns false or controls are disabled", () => {
		let allowed = false;
		const { touch, gas, history } = mountControls(() => allowed);

		gas.dispatchEvent(pointer("pointerdown", 1));
		expect([...touch.keys()]).toEqual([]);
		expect(gas.getAttribute("aria-pressed")).toBe("false");

		allowed = true;
		gas.dispatchEvent(pointer("pointerdown", 2));
		expect([...touch.keys()]).toEqual(["w"]);

		touch.setDisabled(true);
		expect(gas.disabled).toBe(true);
		expect(gas.getAttribute("aria-pressed")).toBe("false");
		expect([...touch.keys()]).toEqual([]);
		expect(history).toEqual([["w"], []]);

		gas.dispatchEvent(pointer("pointerdown", 3));
		expect([...touch.keys()]).toEqual([]);
		touch.dispose();
	});

	test("blocks long-press context menus and ignores non-primary mouse buttons", () => {
		const { container, touch, gas } = mountControls();
		const menu = new Event("contextmenu", { bubbles: true, cancelable: true });
		container.dispatchEvent(menu);
		expect(menu.defaultPrevented).toBe(true);

		gas.dispatchEvent(pointer("pointerdown", 1, { pointerType: "mouse", button: 2 }));
		expect([...touch.keys()]).toEqual([]);
		touch.dispose();
	});
});
