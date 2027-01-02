/**
 * Gamepad API support: which console buttons the connected pads hold.
 *
 * @module
 */

import { connectedGamepads } from "@moq/demo-ui/gamepad";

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
 * Package-internal bit order (bits 0..7) used by {@link GamepadMask}.
 * Not exported from `@moq/demo-boy/embed`.
 */
export const GAMEPAD_BUTTONS = ["up", "down", "left", "right", "b", "a", "select", "start"] as const;

const BIT_UP = 1 << 0;
const BIT_DOWN = 1 << 1;
const BIT_LEFT = 1 << 2;
const BIT_RIGHT = 1 << 3;
const BIT_B = 1 << 4;
const BIT_A = 1 << 5;
const BIT_SELECT = 1 << 6;
const BIT_START = 1 << 7;

/**
 * Buttons by position rather than by letter: the console's A is the right of its two, so it maps to
 * the right face button. The upper pair doubles them, and cheap USB pads number theirs to match.
 */
const BUTTONS: readonly (readonly [index: number, bit: number])[] = [
	[0, BIT_B],
	[1, BIT_A],
	[2, BIT_B],
	[3, BIT_A],
	[8, BIT_SELECT],
	[9, BIT_START],
];

/** The D-pad, which only the standard mapping places. Other pads report theirs as the stick. */
const DPAD: readonly (readonly [index: number, bit: number])[] = [
	[12, BIT_UP],
	[13, BIT_DOWN],
	[14, BIT_LEFT],
	[15, BIT_RIGHT],
];

/** Hoisted mapping for standard pads so per-rAF polling allocates nothing. */
const STANDARD_BUTTONS: readonly (readonly [index: number, bit: number])[] = [...BUTTONS, ...DPAD];

function stickMask(pad: PadLike): number {
	const x = pad.axes[0] ?? 0;
	const y = pad.axes[1] ?? 0;
	let mask = 0;
	if (y < -STICK) mask |= BIT_UP;
	if (y > STICK) mask |= BIT_DOWN;
	if (x < -STICK) mask |= BIT_LEFT;
	if (x > STICK) mask |= BIT_RIGHT;
	return mask;
}

/**
 * Package-internal zero-allocation gamepad poller returning an 8-bit bitmask matching
 * {@link GAMEPAD_BUTTONS}. Not part of the public `@moq/demo-boy/embed` surface.
 */
export class GamepadMask {
	// The pads seen with the stick at rest. A pedal or throttle resting at full travel never is, so
	// it can't hold a direction forever. Pads 0..30 use a 31-bit bitmask to avoid per-rAF Sets.
	#centeredMask = 0;
	#centeredHigh?: Set<number>;

	/**
	 * The buttons held right now on any pad, as an 8-bit bitmask matching {@link GAMEPAD_BUTTONS}.
	 * Allocates nothing in steady state (0..30 pad indices).
	 */
	poll(pads: readonly (PadLike | null)[] = connectedGamepads()): number {
		let held = 0;
		let connectedMask = 0;
		let connectedHigh: Set<number> | undefined;

		for (let i = 0; i < pads.length; i++) {
			const pad = pads[i];
			if (!pad) continue;
			const idx = pad.index;
			const directions = stickMask(pad);

			let centered: boolean;
			if (idx >= 0 && idx < 31) {
				const bit = 1 << idx;
				connectedMask |= bit;
				if (directions === 0) this.#centeredMask |= bit;
				centered = (this.#centeredMask & bit) !== 0;
			} else {
				connectedHigh ??= new Set<number>();
				connectedHigh.add(idx);
				if (directions === 0) {
					this.#centeredHigh ??= new Set<number>();
					this.#centeredHigh.add(idx);
				}
				centered = this.#centeredHigh?.has(idx) ?? false;
			}
			if (!centered) continue;

			held |= directions;
			const mapping = pad.mapping === "standard" ? STANDARD_BUTTONS : BUTTONS;
			const buttons = pad.buttons;
			for (let j = 0; j < mapping.length; j++) {
				const [btnIndex, bit] = mapping[j];
				if (buttons[btnIndex]?.pressed) held |= bit;
			}
		}

		// A different pad can take over the index of one unplugged.
		this.#centeredMask &= connectedMask;
		if (this.#centeredHigh) {
			if (!connectedHigh) {
				this.#centeredHigh.clear();
			} else {
				for (const idx of this.#centeredHigh) {
					if (!connectedHigh.has(idx)) this.#centeredHigh.delete(idx);
				}
			}
		}
		return held;
	}
}

/** Reads every connected pad as one controller. */
export class Gamepads {
	#mask = new GamepadMask();

	/** The buttons held right now on any pad. */
	poll(pads: readonly (PadLike | null)[] = connectedGamepads()): Set<string> {
		const mask = this.#mask.poll(pads);
		const held = new Set<string>();
		for (let bit = 0; bit < GAMEPAD_BUTTONS.length; bit++) {
			if (mask & (1 << bit)) held.add(GAMEPAD_BUTTONS[bit]);
		}
		return held;
	}
}
