import * as DOM from "@moq/demo-ui/dom";
import type * as Moq from "@moq/net";
import { Paths } from "@moq/room";
import { Effect, Signal } from "@moq/signals";
import Settings from "../settings";
import type { Broadcast } from "./broadcast";
import { fallbackName } from "./name";
import { coarsePointer, passDrags } from "./pointer";
import type { WatchBroadcast } from "./watch";

/** The square volume button's size in CSS pixels, also the space a status badge leaves for it. */
export const VOLUME_SIZE = 32;
// The opened slider's width and the gap both controls keep from the tile's edges.
const SLIDER = 112;
const INSET = 8;

/** What this visitor hears of one remote tile: its level from 0 to 1, or nothing while muted. */
export interface PeerAudio {
	muted: Signal<boolean>;
	volume: Signal<number>;
}

/** Set `peer`'s level from a slider, where 0 mutes and keeps the last audible level for the next unmute. */
export function setPeerVolume(peer: PeerAudio, value: number) {
	if (!Number.isFinite(value) || value < 0 || value > 1) return;
	if (value > 0) peer.volume.set(value);
	peer.muted.set(value === 0);
}

/**
 * The visitor's mute and level for each remote tile, which outlive the tile for as long as the room, so a peer
 * stays muted when it reconnects, switches between path aliases, or shares its screen again.
 */
export class PeerVolumes {
	#peers = new Map<string, PeerAudio>();

	/** The mute and level of the broadcast at `path`, remembered after `effect` cleans up only if they were changed. */
	use(effect: Effect, path: Moq.Path.Valid): PeerAudio {
		const parsed = Paths.parse(path);
		const key = parsed ? `${parsed.identity}/${parsed.kind}` : path;

		const peer = this.#peers.get(key) ?? { muted: new Signal(false), volume: new Signal(1) };
		this.#peers.set(key, peer);
		// Peers choose their own identities, so an untouched one must not take memory once it left.
		effect.cleanup(() => {
			if (!peer.muted.peek() && peer.volume.peek() === 1) this.#peers.delete(key);
		});
		return peer;
	}
}

/** The mute button and volume slider over a remote tile's bottom-right corner. */
export class Volume {
	readonly #broadcast: Broadcast;
	readonly #source: WatchBroadcast;
	readonly #hovering = new Signal(false);
	readonly #detached = new Signal(false);
	readonly #signals = new Effect();

	/** Control what is heard of `source`, the remote side of `broadcast`. */
	constructor(broadcast: Broadcast, source: WatchBroadcast) {
		this.#broadcast = broadcast;
		this.#source = source;
		this.#signals.run(this.#render.bind(this));
	}

	/** Show the control while the pointer is over the tile. */
	setHovering(hovering: boolean) {
		this.#hovering.set(hovering);
	}

	#render(parent: Effect) {
		// A departing tile must not carry its button offscreen.
		if (!parent.get(this.#broadcast.visible)) return;

		const source = this.#source;
		const icon = DOM.create("span", { attributes: { "aria-hidden": "true" } });
		const button = DOM.create("button", { type: "button" }, icon);
		const slider = DOM.create("input", {
			type: "range",
			min: "0",
			max: "1",
			step: "0.01",
			className: "w-full cursor-pointer",
		});
		const panel = DOM.create(
			"div",
			{
				className:
					"absolute inset-y-0 flex items-center px-2 rounded-full bg-black/60 transition-[opacity,visibility] duration-200",
				style: { width: `${SLIDER}px` },
			},
			slider,
		);
		const root = DOM.create(
			"div",
			{
				className: "fixed left-0 top-0 select-none transition-opacity duration-200",
				style: { width: `${VOLUME_SIZE}px`, height: `${VOLUME_SIZE}px` },
			},
			button,
			panel,
		);

		parent.run((effect) => {
			const name = effect.get(source.user.name) || fallbackName(this.#broadcast.path);
			button.ariaLabel = `Mute ${name}`;
			slider.ariaLabel = `Volume of ${name}`;
		});
		parent.run((effect) => {
			const muted = effect.get(source.muted);
			const volume = effect.get(source.volume);
			button.ariaPressed = `${muted}`;
			// Red or ringed, so a tile that sounds quieter than it should stands out.
			const [color, glyph] = muted
				? ["bg-red-700 hover:bg-red-600", "icon-[mdi--volume-off]"]
				: volume < 1
					? ["bg-black/60 hover:bg-black/90 ring-2 ring-amber-400", "icon-[mdi--volume-medium]"]
					: ["bg-black/60 hover:bg-black/90", "icon-[mdi--volume-high]"];
			button.className = `size-full cursor-pointer flex items-center justify-center rounded-full text-lg text-white outline-offset-2 focus-visible:outline-2 focus-visible:outline-white ${color}`;
			icon.className = glyph;

			const heard = muted ? 0 : volume;
			slider.value = `${heard}`;
			slider.ariaValueText = `${Math.round(heard * 100)}%`;
		});
		const resume = () => {
			const context = source.audio?.root?.peek()?.context ?? source.audio?.context?.peek();
			if (context instanceof AudioContext && context.state !== "running" && context.state !== "closed") {
				void context.resume().catch((error) => console.warn("Could not resume remote audio", error));
			}
		};
		parent.event(button, "click", () => {
			const muted = !source.muted.peek();
			source.muted.set(muted);
			if (!muted && Settings.audio.enabled.peek()) resume();
		});
		parent.event(slider, "input", () => {
			const value = Number(slider.value);
			setPeerVolume(source, value);
			if (value > 0 && Settings.audio.enabled.peek()) resume();
		});

		this.#runVisibility(parent, root, panel);

		// The slider opens toward the middle of the tile, or away from it where that would leave the window.
		const side = new Signal<"left" | "right">("left");
		parent.run((effect) => {
			DOM.setClass(effect, panel, effect.get(side) === "left" ? "right-full" : "left-full");
		});
		let lastX = Number.NaN;
		let lastY = Number.NaN;
		this.#broadcast.overlay(parent, root, (tile, area, canvas) => {
			const left = Math.max(area.left, Math.min(tile.right, area.right) - INSET - VOLUME_SIZE);
			// Prefer the tile, but stay above the toolbar even on a very short stage.
			const top = Math.min(area.bottom - VOLUME_SIZE, Math.max(area.top, tile.top, tile.bottom - INSET - VOLUME_SIZE));
			// Across a gap the mouse loses tile hover before it can reach the button.
			// A joining tile starts offscreen, where it needs no floating button.
			const onscreen =
				tile.right > canvas.left && tile.left < canvas.right && tile.bottom > canvas.top && tile.top < canvas.bottom;
			const detached =
				top + VOLUME_SIZE < tile.top || top > tile.bottom || left + VOLUME_SIZE < tile.left || left > tile.right;
			this.#detached.set(onscreen && detached);
			const x = Math.round(left);
			const y = Math.round(top);
			if (x !== lastX || y !== lastY) {
				lastX = x;
				lastY = y;
				root.style.transform = `translate3d(${x}px, ${y}px, 0)`;
			}
			side.set(left - SLIDER < area.left ? "right" : "left");
		});

		DOM.render(parent, document.body, root);
	}

	// Show the button while it is in reach or marks a tile turned down, and the slider while the button is in use.
	#runVisibility(parent: Effect, root: HTMLElement, panel: HTMLElement) {
		const inside = new Signal(false);
		const focused = new Signal(false);
		const pressed = new Signal(false);
		const tapped = new Signal(false);

		// A finger lifts without leaving, so its tap opens the slider until the next one elsewhere.
		parent.event(root, "pointerenter", (e) => {
			if (e.pointerType !== "touch") inside.set(true);
		});
		parent.event(root, "pointerleave", () => inside.set(false));
		parent.event(window, "pointerdown", (e) => {
			const within = e.target instanceof Node && root.contains(e.target);
			pressed.set(within);
			tapped.set(within && e.pointerType === "touch");
		});
		// Dragging the slider may wander off it.
		for (const type of ["pointerup", "pointercancel", "blur"] as const) {
			parent.event(window, type, () => pressed.set(false));
		}

		// A click focuses the button too, which must not hold it open once the pointer left.
		parent.event(root, "focusin", (e) => {
			focused.set(e.target instanceof Element && e.target.matches(":focus-visible"));
		});
		parent.event(root, "focusout", (event) => {
			const e = event as FocusEvent;
			if (!(e.relatedTarget instanceof Node && root.contains(e.relatedTarget))) focused.set(false);
		});

		// Pressing the control must not reach the tile beneath it.
		const stop = (e: Event) => e.stopPropagation();
		for (const type of ["mousedown", "touchstart", "wheel"]) parent.event(root, type, stop, { passive: true });
		const interactive = passDrags(parent, root);
		const coarse = coarsePointer(parent, "any-pointer");
		parent.run((effect) => {
			const open = effect.get(inside) || effect.get(focused) || effect.get(pressed) || effect.get(tapped);
			panel.classList.toggle("invisible", !open);
			panel.classList.toggle("opacity-0", !open);
			// Over every other tile's overlay while it is used.
			if (open) DOM.setClass(effect, root, "z-[999]!");

			const changed = effect.get(this.#source.muted) || effect.get(this.#source.volume) < 1;
			const shown = open || changed || effect.get(this.#detached) || effect.get(coarse) || effect.get(this.#hovering);
			// Faded rather than hidden, so the keyboard can still reach it, but nothing presses what it can't see.
			root.classList.toggle("opacity-0", !shown);
			interactive(shown);
		});
	}

	close() {
		this.#signals.close();
	}
}
