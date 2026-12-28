import type { Camera } from "./camera.ts";

/** Input stays on the canvas. A second finger pans and changes the orbit radius. */
export function controls(canvas: HTMLCanvasElement, current: () => Camera | undefined, signal: AbortSignal) {
	const pointers = new Map<number, PointerEvent>();
	const keys = new Map<string, string>();
	canvas.addEventListener(
		"pointerdown",
		(event) => {
			if (!current() || pointers.size >= 2) return;
			canvas.setPointerCapture(event.pointerId);
			pointers.set(event.pointerId, event);
		},
		{ signal },
	);
	canvas.addEventListener(
		"pointermove",
		(event) => {
			const camera = current();
			const previous = pointers.get(event.pointerId);
			if (!camera || !previous) return;
			pointers.delete(event.pointerId);
			const other = pointers.values().next().value;
			pointers.set(event.pointerId, event);
			const dx = (event.clientX - previous.clientX) / canvas.clientHeight;
			const dy = (event.clientY - previous.clientY) / canvas.clientHeight;
			if (other) {
				const distance = (p: PointerEvent) => Math.hypot(p.clientX - other.clientX, p.clientY - other.clientY);
				camera.pan(dx / 2, dy / 2);
				camera.zoom(Math.max(1, distance(previous)) / Math.max(1, distance(event)));
			} else if (event.shiftKey || event.buttons & 6) camera.pan(dx, dy);
			else if (dx || dy) camera.orbit(3.5 * dx, 2.5 * dy);
		},
		{ signal },
	);
	for (const type of ["pointerup", "lostpointercapture", "pointercancel"] as const) {
		canvas.addEventListener(type, (event) => pointers.delete(event.pointerId), { signal });
	}
	canvas.addEventListener("contextmenu", (event) => event.preventDefault(), { signal });
	canvas.addEventListener(
		"wheel",
		(event) => {
			const camera = current();
			if (!camera) return;
			event.preventDefault();
			const pixels = event.deltaY * (event.deltaMode === 0 ? 1 : 16);
			camera.zoom(Math.exp(Math.max(-0.5, Math.min(0.5, 0.0016 * pixels))));
		},
		{ signal, passive: false },
	);
	canvas.addEventListener(
		"keydown",
		(event) => {
			if (event.metaKey || event.ctrlKey || event.altKey) return;
			const camera = current();
			if (!camera) return;
			if (event.key === "Home") camera.reset();
			else if (event.key === "+" || event.key === "=") keys.set(event.code, "in");
			else if (event.key === "-") keys.set(event.code, "out");
			else if (["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown", "KeyW", "KeyA", "KeyS", "KeyD"].includes(event.code))
				keys.set(event.code, event.code);
			else return;
			event.preventDefault();
		},
		{ signal },
	);
	canvas.addEventListener("keyup", (event) => keys.delete(event.code), { signal });
	canvas.addEventListener("blur", () => keys.clear(), { signal });
	window.addEventListener("blur", () => keys.clear(), { signal });
	const axis = (a: string, b: string) => Number(keys.has(a)) - Number(keys.has(b));
	return (seconds: number) => {
		const camera = current();
		if (!camera || !keys.size) return;
		const step = camera.span * 0.25 * seconds;
		camera.move(step * axis("KeyD", "KeyA"), step * axis("KeyW", "KeyS"));
		camera.orbit(seconds * axis("ArrowRight", "ArrowLeft"), seconds * axis("ArrowDown", "ArrowUp"));
		const actions = [...keys.values()];
		const zoom = Number(actions.includes("out")) - Number(actions.includes("in"));
		if (zoom) camera.zoom(Math.exp(zoom * seconds));
	};
}
