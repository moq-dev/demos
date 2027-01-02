/**
 * Gamepad polling that costs nothing until a pad is connected and the player is aimed at the demo.
 *
 * @module
 */

import type { Effect } from "@moq/signals";

function fillConnectedGamepads(out: Gamepad[]): Gamepad[] {
	out.length = 0;
	try {
		const raw = navigator.getGamepads?.();
		if (raw) {
			for (let i = 0; i < raw.length; i++) {
				const pad = raw[i];
				if (pad?.connected) out.push(pad);
			}
		}
	} catch {
		// An iframe without the gamepad permission throws.
	}
	return out;
}

/** The connected pads, or none where the browser or the embedding page offers no gamepads. */
export function connectedGamepads(): Gamepad[] {
	return fillConnectedGamepads([]);
}

/** Options for {@link pollGamepads}. */
export interface GamepadOptions {
	/** Poll only while this element contains its root's focus. Unset, anywhere on the page outside a child frame counts. */
	within?: HTMLElement;
	/**
	 * Takes the connected pads every frame, and an empty list once the last one disconnects.
	 * The array is borrowed for the duration of the callback and reused across frames; copy it if retained.
	 */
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
		// A child frame takes the keys, and may be playing the same pad.
		document.activeElement?.tagName !== "IFRAME" &&
		(!within ||
			(within.isConnected && within.contains((within.getRootNode() as Document | ShadowRoot).activeElement ?? null)));
	const stop = () => {
		if (frame === undefined) return;
		cancelAnimationFrame(frame);
		frame = undefined;
		onStop();
	};
	const pads: Gamepad[] = [];
	const poll = () => {
		if (!aimed()) return stop();
		const wasPolling = frame !== undefined;
		if (frame !== undefined) cancelAnimationFrame(frame);
		fillConnectedGamepads(pads);
		frame = pads.length ? requestAnimationFrame(poll) : undefined;
		if (wasPolling || pads.length) onPoll(pads);
	};

	effect.cleanup(stop);
	effect.event(window, "gamepadconnected", poll);
	effect.event(window, "gamepaddisconnected", poll);
	effect.event(window, "focus", poll);
	effect.event(window, "blur", stop);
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
