import { type Effect, Signal } from "@moq/signals";

/** An overlay must not end a canvas drag by taking the pointer. Keep its current visibility on release. */
export function passDrags(effect: Effect, el: HTMLElement) {
	let normal = el.style.pointerEvents;
	let dragging = false;
	const update = () => {
		el.style.pointerEvents = dragging ? "none" : normal;
	};
	effect.event(window, "mousedown", (event) => {
		if (event.button !== 0 || (event.target instanceof Node && el.contains(event.target))) return;
		dragging = true;
		update();
	});
	const restore = () => {
		dragging = false;
		update();
	};
	effect.event(window, "mouseup", (e) => {
		if (e.button === 0) restore();
	});
	effect.event(window, "contextmenu", restore);
	effect.event(window, "blur", restore);
	effect.cleanup(restore);
	return (interactive: boolean) => {
		normal = interactive ? "auto" : "none";
		update();
	};
}

/** Follow pointer changes, including connecting or removing a touchscreen. */
export function coarsePointer(effect: Effect, query: "pointer" | "any-pointer") {
	const media = window.matchMedia?.(`(${query}: coarse)`);
	const coarse = new Signal(!!media?.matches);
	if (media) effect.event(media, "change", () => coarse.set(media.matches));
	return coarse;
}
