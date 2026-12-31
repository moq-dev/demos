import { afterEach, expect, test } from "bun:test";
import "../../../shared/test/test-dom.ts";
import { TouchControls } from "./touch.ts";

afterEach(() => document.body.replaceChildren());
const event = (type: string, id: number, init: PointerEventInit = {}) =>
	new PointerEvent(type, { bubbles: true, cancelable: true, pointerId: id, pointerType: "touch", ...init });

function mount() {
	const container = document.createElement("div");
	container.innerHTML = `<button data-touch="left" data-touch-group="steer"></button><button data-touch="right" data-touch-group="steer"></button><button data-touch="forward" data-touch-group="pedal"></button><button data-touch="brake" data-touch-group="pedal"></button>`;
	document.body.append(container);
	const history: string[][] = [];
	const touch = new TouchControls({ container, onChange: (held) => history.push([...held].sort()) });
	const button = (value: string) => {
		const found = container.querySelector<HTMLButtonElement>(`[data-touch="${value}"]`);
		if (!found) throw new Error(`missing ${value}`);
		return found;
	};
	return {
		container,
		touch,
		history,
		left: button("left"),
		right: button("right"),
		forward: button("forward"),
		brake: button("brake"),
	};
}

test("tracks simultaneous fingers and releases each independently", () => {
	const { touch, left, forward } = mount();
	left.dispatchEvent(event("pointerdown", 1));
	forward.dispatchEvent(event("pointerdown", 2));
	expect([...touch.controls()].sort()).toEqual(["forward", "left"]);
	left.dispatchEvent(event("pointercancel", 1));
	expect([...touch.controls()]).toEqual(["forward"]);
	forward.dispatchEvent(event("lostpointercapture", 2));
	expect([...touch.controls()]).toEqual([]);
});

test("slides the steering finger between left and right", () => {
	const { touch, left, right } = mount();
	left.getBoundingClientRect = () => DOMRect.fromRect({ x: 0, y: 0, width: 40, height: 40 });
	right.getBoundingClientRect = () => DOMRect.fromRect({ x: 50, y: 0, width: 40, height: 40 });
	left.dispatchEvent(event("pointerdown", 1, { clientX: 10, clientY: 10 }));
	left.dispatchEvent(event("pointermove", 1, { clientX: 60, clientY: 10 }));
	expect([...touch.controls()]).toEqual(["right"]);
});

test("blur clears every held pointer", () => {
	const { touch, brake } = mount();
	brake.dispatchEvent(event("pointerdown", 7));
	window.dispatchEvent(new Event("blur"));
	expect([...touch.controls()]).toEqual([]);
});
