/**
 * Gamepad API support: which console buttons the connected pads hold.
 *
 * @module
 */

/** The subset of `Gamepad` this module reads, so tests can pass plain objects. */
export interface PadLike {
	index: number;
	mapping: string;
	axes: readonly number[];
	buttons: readonly { pressed: boolean }[];
}

/** How far a stick leaves center before it counts as a direction. */
const STICK = 0.5;

/**
 * Buttons by position rather than by letter: the console's A is the right of its two, so it maps to
 * the right face button. The upper pair doubles them, and cheap USB pads number theirs to match.
 */
const BUTTONS: readonly (readonly [index: number, button: string])[] = [
	[0, "b"],
	[1, "a"],
	[2, "b"],
	[3, "a"],
	[8, "select"],
	[9, "start"],
];

/** The D-pad, which only the standard mapping places. Other pads report theirs as the stick. */
const DPAD: readonly (readonly [index: number, button: string])[] = [
	[12, "up"],
	[13, "down"],
	[14, "left"],
	[15, "right"],
];

/** Read the connected pads, tolerating browsers and embedding pages that offer none. */
function scanPads(): readonly (PadLike | null)[] {
	try {
		return navigator.getGamepads?.() ?? [];
	} catch {
		// An iframe without the gamepad permission throws.
		return [];
	}
}

function stick(pad: PadLike): string[] {
	const [x = 0, y = 0] = pad.axes;
	const held: string[] = [];
	if (y < -STICK) held.push("up");
	if (y > STICK) held.push("down");
	if (x < -STICK) held.push("left");
	if (x > STICK) held.push("right");
	return held;
}

/** Reads every connected pad as one controller. */
export class Gamepads {
	// The pads seen with the stick at rest. A pedal or throttle resting at full travel never is, so
	// it can't hold a direction forever.
	readonly #centered = new Set<number>();

	/** The buttons held right now on any pad. */
	poll(pads: readonly (PadLike | null)[] = scanPads()): Set<string> {
		const held = new Set<string>();
		const connected = new Set<number>();

		for (const pad of pads) {
			if (!pad) continue;
			connected.add(pad.index);

			const directions = stick(pad);
			if (directions.length === 0) this.#centered.add(pad.index);
			if (!this.#centered.has(pad.index)) continue;

			for (const button of directions) held.add(button);
			for (const [index, button] of pad.mapping === "standard" ? [...BUTTONS, ...DPAD] : BUTTONS) {
				if (pad.buttons[index]?.pressed) held.add(button);
			}
		}

		// A different pad can take over the index of one unplugged.
		for (const index of this.#centered) {
			if (!connected.has(index)) this.#centered.delete(index);
		}
		return held;
	}
}
