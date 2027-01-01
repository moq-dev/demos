/**
 * Gamepad polling that costs nothing until a pad is connected and the player is aimed at the demo.
 *
 * @module
 */

import type { Effect } from "@moq/signals";

/** The connected pads, or none where the browser or the embedding page offers no gamepads. */
export function connectedGamepads(): Gamepad[] {
	try {
		return [...(navigator.getGamepads?.() ?? [])].filter((pad) => pad?.connected) as Gamepad[];
	} catch {
		// An iframe without the gamepad permission throws.
		return [];
	}
}

/** Options for {@link pollGamepads}. */
export interface GamepadOptions {
	/** Poll only while this element contains its root's focus. Unset, the window's focus is enough. */
	within?: HTMLElement;
	/** Takes the connected pads every frame, and an empty list once the last one disconnects. */
	onPoll: (pads: readonly Gamepad[]) => void;
	/** Let go of whatever the pads hold: focus left, the tab was hidden, or the effect closed. */
	onStop: () => void;
}

/**
 * Poll the connected gamepads each animation frame while the tab is visible and focused.
 *
 * With no pad connected, or nobody aimed here, no frame is scheduled. Pads report no input events,
 * but a page hears them connect, and the list is read again whenever the focus or the tab returns.
 */
export function pollGamepads(effect: Effect, { within, onPoll, onStop }: GamepadOptions): void {
	// Set exactly while polling, when a pad may hold something.
	let frame: number | undefined;
	const aimed = () =>
		!document.hidden &&
		document.hasFocus() &&
		(!within || within.contains((within.getRootNode() as Document | ShadowRoot).activeElement));
	const stop = () => {
		if (frame === undefined) return;
		cancelAnimationFrame(frame);
		frame = undefined;
		onStop();
	};
	const poll = () => {
		if (!aimed()) return stop();
		if (frame !== undefined) cancelAnimationFrame(frame);
		const pads = connectedGamepads();
		frame = pads.length ? requestAnimationFrame(poll) : undefined;
		onPoll(pads);
	};

	effect.cleanup(stop);
	effect.event(window, "gamepadconnected", poll);
	effect.event(window, "gamepaddisconnected", poll);
	effect.event(window, "focus", poll);
	effect.event(window, "blur", () => {
		stop();
		// Focus moving into a child frame blurs this window too, yet the page keeps it. Look again next
		// frame rather than now, so nothing is held if no frame ever comes.
		if (aimed() && connectedGamepads().length) frame = requestAnimationFrame(poll);
	});
	effect.event(document, "visibilitychange", poll);
	if (within) {
		effect.event(within, "focusin", poll);
		effect.event(within, "focusout", (event) => {
			const { relatedTarget } = event as FocusEvent;
			if (!(relatedTarget instanceof Node && within.contains(relatedTarget))) stop();
		});
	}
	poll();
}
