import type { HeldControls } from "./controls.ts";

export type TouchControl =
	"left" | "right" | "forward" | "reverse" | "brake" | "up" | "down" | "yaw-left" | "yaw-right";
interface ActivePointer {
	control: TouchControl;
	button: HTMLButtonElement;
	group?: string;
}
export interface TouchControlsOptions {
	container: HTMLElement;
	onChange: (controls: ReadonlySet<TouchControl>) => void;
	canDrive?: () => boolean;
}

/** Captures each touch independently, including a thumb sliding between steering buttons. */
export class TouchControls {
	readonly #container: HTMLElement;
	readonly #buttons: HTMLButtonElement[];
	readonly #onChange: (controls: ReadonlySet<TouchControl>) => void;
	readonly #canDrive: () => boolean;
	readonly #pointers = new Map<number, ActivePointer>();
	readonly #abort = new AbortController();
	constructor(options: TouchControlsOptions) {
		this.#container = options.container;
		this.#buttons = [...options.container.querySelectorAll<HTMLButtonElement>("button[data-touch]")];
		this.#onChange = options.onChange;
		this.#canDrive = options.canDrive ?? (() => true);
		const listen = { signal: this.#abort.signal };
		this.#container.addEventListener("contextmenu", (event) => event.preventDefault(), listen);
		this.#container.addEventListener("pointermove", (event) => this.#move(event), listen);
		for (const button of this.#buttons) {
			button.addEventListener("pointerdown", (event) => this.#down(button, event), listen);
			button.addEventListener("pointerup", (event) => this.release(event.pointerId), listen);
			button.addEventListener("pointercancel", (event) => this.release(event.pointerId), listen);
			button.addEventListener("lostpointercapture", (event) => this.release(event.pointerId), listen);
		}
		window.addEventListener("blur", () => this.clear(), listen);
		document.addEventListener(
			"visibilitychange",
			() => {
				if (document.hidden) this.clear();
			},
			listen,
		);
	}
	controls(): Set<TouchControl> {
		return new Set([...this.#pointers.values()].map((entry) => entry.control));
	}
	clear(): void {
		if (!this.#pointers.size) return;
		this.#pointers.clear();
		this.#sync();
		this.#onChange(new Set());
	}
	release(pointerId: number): void {
		if (!this.#pointers.delete(pointerId)) return;
		this.#sync();
		this.#onChange(this.controls());
	}
	dispose(): void {
		this.clear();
		this.#abort.abort();
	}
	#down(button: HTMLButtonElement, event: PointerEvent): void {
		if (event.pointerType === "mouse" && event.button !== 0) return;
		const value = button.dataset.touch as TouchControl | undefined;
		if (!value || !this.#canDrive()) return;
		event.preventDefault();
		try {
			button.setPointerCapture(event.pointerId);
		} catch {
			/* Synthetic events have no active pointer. */
		}
		this.#pointers.set(event.pointerId, { control: value, button, group: button.dataset.touchGroup });
		this.#sync();
		this.#onChange(this.controls());
	}
	#move(event: PointerEvent): void {
		const entry = this.#pointers.get(event.pointerId);
		if (entry?.group !== "steer") return;
		// A thumb slides in an arc, so it takes the nearest pad rather than having to stay inside one.
		let target: HTMLButtonElement | undefined;
		let nearest = Number.POSITIVE_INFINITY;
		for (const button of this.#buttons) {
			if (button.dataset.touchGroup !== "steer") continue;
			const { left, top, width, height } = button.getBoundingClientRect();
			if (!width) continue;
			const distance = Math.hypot(event.clientX - left - width / 2, event.clientY - top - height / 2);
			if (distance >= nearest) continue;
			nearest = distance;
			target = button;
		}
		if (!target || target === entry.button) return;
		const value = target.dataset.touch as TouchControl | undefined;
		if (!value) return;
		entry.button = target;
		entry.control = value;
		this.#sync();
		this.#onChange(this.controls());
	}
	#sync(): void {
		const pressed = new Set([...this.#pointers.values()].map((entry) => entry.button));
		for (const button of this.#buttons) {
			const active = pressed.has(button);
			button.setAttribute("aria-pressed", String(active));
			if (active) button.dataset.pressed = "true";
			else delete button.dataset.pressed;
		}
	}
}

export function mapTouch(kind: "car" | "robot" | "drone", controls: ReadonlySet<TouchControl>): HeldControls {
	const down = (name: TouchControl) => controls.has(name);
	const signed = (positive: TouchControl, negative: TouchControl) =>
		(down(positive) ? 1 : 0) - (down(negative) ? 1 : 0);
	if (kind === "drone")
		return {
			forward: signed("forward", "reverse"),
			lateral: signed("right", "left"),
			vertical: signed("up", "down"),
			yaw: signed("yaw-right", "yaw-left"),
			brake: false,
		};
	return {
		forward: signed("forward", "reverse"),
		lateral: signed("right", "left"),
		vertical: 0,
		yaw: 0,
		brake: down("brake"),
	};
}
