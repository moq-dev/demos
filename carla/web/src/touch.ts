/**
 * Multi-touch pointer controller for CARLA's on-screen driving pads.
 *
 * Tracks each active pointer independently with pointer capture so a driver can
 * steer with the left thumb while holding throttle, brake, or reverse with the
 * right thumb, and cleanly releases any held key on `pointerup`, `pointercancel`,
 * or `lostpointercapture`.
 *
 * @module
 */

interface ActivePointer {
	key: string;
	button: HTMLButtonElement;
	pad: "steer" | "pedal";
}

export interface TouchDriveOptions {
	/** Container holding `.touch-steer` and `.touch-pedals` `button[data-key]` controls. */
	container: HTMLElement;
	/** Called on press to claim driving control; returning false rejects the press. */
	canDrive: () => boolean;
	/** Called whenever the set of held touch drive keys changes. */
	onChange: (keys: ReadonlySet<string>) => void;
}

/** Manage pointer capture and held drive keys for one truck's touch controls. */
export class TouchDrive {
	readonly #container: HTMLElement;
	readonly #buttons: HTMLButtonElement[];
	readonly #left?: HTMLButtonElement;
	readonly #right?: HTMLButtonElement;
	readonly #canDrive: () => boolean;
	readonly #onChange: (keys: ReadonlySet<string>) => void;
	readonly #pointers = new Map<number, ActivePointer>();
	readonly #abort = new AbortController();
	#disabled = false;

	constructor(options: TouchDriveOptions) {
		this.#container = options.container;
		this.#canDrive = options.canDrive;
		this.#onChange = options.onChange;
		this.#buttons = [...this.#container.querySelectorAll<HTMLButtonElement>("button[data-key]")];
		this.#left = this.#container.querySelector<HTMLButtonElement>('.touch-steer button[data-key="a"]') ?? undefined;
		this.#right = this.#container.querySelector<HTMLButtonElement>('.touch-steer button[data-key="d"]') ?? undefined;

		const listen = { signal: this.#abort.signal };
		this.#container.addEventListener("contextmenu", (event) => event.preventDefault(), listen);
		this.#container.addEventListener("click", (event) => event.stopPropagation(), listen);

		for (const button of this.#buttons) {
			button.addEventListener("pointerdown", (event) => this.#onPointerDown(button, event), listen);
			button.addEventListener("pointermove", (event) => this.#onPointerMove(event), listen);
			button.addEventListener("pointerup", (event) => this.#release(event.pointerId), listen);
			button.addEventListener("pointercancel", (event) => this.#release(event.pointerId), listen);
			button.addEventListener("lostpointercapture", (event) => this.#release(event.pointerId), listen);
		}
	}

	/** Currently held drive keys across all active touch pointers. */
	keys(): Set<string> {
		const active = new Set<string>();
		for (const entry of this.#pointers.values()) active.add(entry.key);
		return active;
	}

	/** Disable or enable every touch button, clearing active holds when disabled. */
	setDisabled(disabled: boolean) {
		this.#disabled = disabled;
		for (const button of this.#buttons) button.disabled = disabled;
		if (disabled) this.clear();
	}

	/** Release every active touch pointer and reset button visual states. */
	clear() {
		const hadPointers = this.#pointers.size > 0;
		this.#pointers.clear();
		for (const button of this.#buttons) this.#setPressed(button, false);
		if (hadPointers) this.#onChange(new Set());
	}

	/** Remove all DOM listeners and release active holds. */
	dispose() {
		this.clear();
		this.#abort.abort();
	}

	#onPointerDown(button: HTMLButtonElement, event: PointerEvent) {
		if (this.#disabled || button.disabled) return;
		if (event.pointerType === "mouse" && event.button !== 0) return;
		const key = button.dataset.key;
		if (!key) return;

		event.preventDefault();
		event.stopPropagation();
		if (!this.#canDrive()) return;

		try {
			button.setPointerCapture?.(event.pointerId);
		} catch {
			// Synthetic events or browsers without active capture still track pointerup/cancel.
		}

		const pad = button.closest(".touch-steer") ? "steer" : "pedal";
		this.#pointers.set(event.pointerId, { key, button, pad });
		this.#syncPressed();
		this.#onChange(this.keys());
	}

	#onPointerMove(event: PointerEvent) {
		const entry = this.#pointers.get(event.pointerId);
		if (entry?.pad !== "steer" || !this.#left || !this.#right) return;

		const leftRect = this.#left.getBoundingClientRect();
		const rightRect = this.#right.getBoundingClientRect();
		if (leftRect.width === 0 || rightRect.width === 0) return;

		let nextButton = entry.button;
		let nextKey = entry.key;
		if (entry.key === "a" && event.clientX >= rightRect.left) {
			nextButton = this.#right;
			nextKey = "d";
		} else if (entry.key === "d" && event.clientX <= leftRect.right) {
			nextButton = this.#left;
			nextKey = "a";
		}
		if (nextKey === entry.key) return;

		entry.key = nextKey;
		entry.button = nextButton;
		this.#syncPressed();
		this.#onChange(this.keys());
	}

	#release(pointerId: number) {
		if (!this.#pointers.delete(pointerId)) return;
		this.#syncPressed();
		this.#onChange(this.keys());
	}

	#syncPressed() {
		const pressedButtons = new Set<HTMLButtonElement>();
		for (const entry of this.#pointers.values()) pressedButtons.add(entry.button);
		for (const button of this.#buttons) this.#setPressed(button, pressedButtons.has(button));
	}

	#setPressed(button: HTMLButtonElement, pressed: boolean) {
		button.setAttribute("aria-pressed", String(pressed));
		if (pressed) button.dataset.pressed = "true";
		else delete button.dataset.pressed;
	}
}
