/**
 * Gamepads and animation frames under a test's control, both restored when it ends.
 *
 * @module
 */

import { onTestFinished } from "bun:test";

/** What the demos read from a `Gamepad`. */
export interface Pad {
	connected: boolean;
	index: number;
	mapping: string;
	axes: number[];
	buttons: { pressed: boolean; value: number }[];
}

/** A connected pad at rest. */
export function restingPad(index = 0): Pad {
	return {
		connected: true,
		index,
		mapping: "standard",
		axes: [0, 0, 0, 0],
		buttons: Array.from({ length: 17 }, () => ({ pressed: false, value: 0 })),
	};
}

/** Replace `navigator.getGamepads`, returning the list it reports and ways to plug and unplug. */
export function stubPads(...pads: Pad[]) {
	const list: (Pad | null)[] = [null, null, null, null];
	for (const pad of pads) list[pad.index] = pad;
	const stub = {
		/** As in an iframe without the gamepad permission. */
		denied: false,
		/** Plug a pad in. Without `announce`, the page misses the event. */
		plug(pad: Pad, announce = true) {
			list[pad.index] = pad;
			if (announce) window.dispatchEvent(new Event("gamepadconnected"));
		},
		/** As the spec orders it, the pad is still listed while its event fires. */
		unplug(pad: Pad) {
			pad.connected = false;
			window.dispatchEvent(new Event("gamepaddisconnected"));
			list[pad.index] = null;
		},
	};
	const getGamepads = () => {
		if (stub.denied) throw new DOMException("Denied", "SecurityError");
		return [...list];
	};
	Object.defineProperty(navigator, "getGamepads", { value: getGamepads, configurable: true });
	onTestFinished(() => void Reflect.deleteProperty(navigator, "getGamepads"));
	return stub;
}

/** Hold animation frames until `run`, which runs those pending and returns how many there were. */
export function stubFrames() {
	const { requestAnimationFrame, cancelAnimationFrame } = globalThis;
	const pending = new Map<number, FrameRequestCallback>();
	let id = 0;
	globalThis.requestAnimationFrame = (callback) => {
		pending.set(++id, callback);
		return id;
	};
	globalThis.cancelAnimationFrame = (frame) => void pending.delete(frame);
	onTestFinished(() => void Object.assign(globalThis, { requestAnimationFrame, cancelAnimationFrame }));
	return {
		get pending() {
			return pending.size;
		},
		run() {
			const due = [...pending.values()];
			pending.clear();
			for (const callback of due) callback(0);
			return due.length;
		},
	};
}

/** Give or take the window's focus. */
export function focusWindow(focused: boolean): void {
	document.hasFocus = () => focused;
	onTestFinished(() => void Reflect.deleteProperty(document, "hasFocus"));
	window.dispatchEvent(new Event(focused ? "focus" : "blur"));
}
