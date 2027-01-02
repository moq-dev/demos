import * as DOM from "@moq/demo-ui/dom";
import type { Effect, Signal } from "@moq/signals";
import type { CardState } from "../state.ts";
import { DETAILS_ID } from "./stats-panel.ts";

// Listeners here let events bubble: the game resumes audio on the first gesture that reaches the document.

/** All game controls: controller picker, D-pad, A/B, Start/Select, Mute, Reset, Disclosure, Key hints. */
export function controls(parent: Effect, state: CardState, details: Signal<boolean>): HTMLElement {
	const { game } = state;

	const back = DOM.create(
		"button",
		{ type: "button", className: "boy__back-btn", attributes: { "aria-label": "Back" } },
		DOM.create("span", { attributes: { "aria-hidden": "true" } }, "←"),
		DOM.create("span", { className: "boy__back-label" }, " Back"),
	);
	parent.event(back, "click", () => game.expanded.set(undefined));

	const button = (className: string, label: string, name: string) =>
		gameButton(parent, state, { className, label, name });

	const mute = DOM.create("button", { type: "button", className: "boy__util-btn" });
	parent.event(mute, "click", () => game.userMuted.update((muted) => !muted));
	parent.run((effect) => {
		const muted = effect.get(game.userMuted);
		mute.classList.toggle("boy__util-btn--unmuted", !muted);
		mute.textContent = muted ? "Unmute" : "Mute";
	});

	const reset = DOM.create("button", { type: "button", className: "boy__util-btn boy__util-btn--reset" });
	parent.event(reset, "click", () => game.sendCommand({ type: "reset" }));
	const voteLabel = parent.computed((effect) => {
		const current = effect.get(game.status)?.reset;
		return current ? `Reset ${current.votes}/${current.needed}` : "Reset";
	});
	parent.run((effect) => {
		reset.textContent = effect.get(voteLabel) ?? "Reset";
	});
	parent.run((effect) => {
		reset.title =
			effect.get(game.controllers) > 1
				? "Requires every player to vote. Votes expire after 30 seconds. Resets have a 30-second cooldown."
				: "";
	});

	const disclosureLabel = DOM.create("span", { className: "boy__disclosure-label" }, "Audio & stats");
	const disclosureChevron = DOM.create(
		"span",
		{ className: "boy__disclosure-chevron", attributes: { "aria-hidden": "true" } },
		"\u25BE",
	);
	const disclosure = DOM.create(
		"button",
		{
			type: "button",
			className: "boy__disclosure-btn",
			attributes: { "aria-controls": DETAILS_ID, "aria-expanded": "false" },
		},
		disclosureLabel,
		disclosureChevron,
	);
	parent.event(disclosure, "click", () => details.update((open) => !open));
	parent.run((effect) => {
		const open = effect.get(details);
		disclosure.setAttribute("aria-expanded", `${open}`);
		disclosure.classList.toggle("boy__disclosure-btn--open", open);
	});

	return DOM.create(
		"div",
		{ className: "boy__controls" },
		back,
		controllerPicker(parent, state),
		DOM.create(
			"div",
			{ className: "boy__dpad" },
			button("boy__dpad-btn boy__dpad-up", "\u25B2", "up"),
			button("boy__dpad-btn boy__dpad-left", "\u25C4", "left"),
			button("boy__dpad-btn boy__dpad-right", "\u25BA", "right"),
			button("boy__dpad-btn boy__dpad-down", "\u25BC", "down"),
		),
		DOM.create(
			"div",
			{ className: "boy__ab-buttons" },
			button("boy__ab-btn", "B", "b"),
			button("boy__ab-btn", "A", "a"),
		),
		DOM.create(
			"div",
			{ className: "boy__meta-buttons" },
			button("boy__meta-btn", "Select", "select"),
			button("boy__meta-btn", "Start", "start"),
		),
		DOM.create("div", { className: "boy__util-buttons" }, mute, reset),
		disclosure,
		DOM.create(
			"div",
			{ className: "boy__key-hints" },
			DOM.create("div", {}, "Arrows or WASD: D-pad"),
			DOM.create("div", {}, "Z: B \u00a0 X: A"),
			DOM.create("div", {}, "Enter: Start \u00a0 Shift: Select"),
			DOM.create("div", {}, "Or use a gamepad"),
			DOM.create("div", {}, "Esc: Back"),
		),
	);
}

/** Picks which controller to play, with how many players each has. Hidden while there is only one. */
function controllerPicker(parent: Effect, { game, players }: CardState): HTMLElement {
	const root = DOM.create("div", {
		className: "boy__slots",
		attributes: { role: "group", "aria-label": "Controller" },
	});

	parent.run((effect) => {
		const controllers = effect.get(game.controllers);
		root.hidden = controllers <= 1;
		if (root.hidden) return;

		for (let slot = 0; slot < controllers; slot++) {
			const count = DOM.create("span", { className: "boy__slot-count" });
			const button = DOM.create("button", { type: "button", className: "boy__slot" }, `P${slot + 1}`, count);
			effect.event(button, "click", () => game.selectController(slot));
			effect.run((nested) => {
				const selected = nested.get(game.controller) === slot;
				button.classList.toggle("boy__slot--selected", selected);
				button.ariaPressed = `${selected}`;
			});
			const playing = effect.computed((nested) => nested.get(players).count(slot));
			effect.run((nested) => {
				const total = nested.get(playing) ?? 0;
				count.textContent = `${total}`;
				button.ariaLabel = `Controller ${slot + 1}, ${total} playing`;
			});
			DOM.render(effect, root, button);
		}
	});

	return root;
}

/** A local press fills the key. A remote press adds a ring and a count. */
function gameButton(
	parent: Effect,
	{ game, players }: CardState,
	{ className, label, name }: { className: string; label: string; name: string },
): HTMLElement {
	const count = DOM.create("span", { className: "boy__press-count" });
	const button = DOM.create(
		"button",
		{ type: "button", className, dataset: { button: name }, attributes: { "aria-label": name } },
		label,
		count,
	);

	const pointers = new Set<number>();
	const source = (event: Event) => `pointer:${(event as PointerEvent).pointerId}`;
	const press = (event: Event) => {
		const pointer = event as PointerEvent;
		if (pointer.pointerType === "mouse" && pointer.button !== 0) return;
		if (pointer.pointerType === "mouse") button.focus?.();
		event.preventDefault();
		if (Number.isInteger(pointer.pointerId)) {
			pointers.add(pointer.pointerId);
			button.setPointerCapture?.(pointer.pointerId);
		}
		game.hold(source(event), name);
	};
	const release = (event: Event) => {
		event.preventDefault();
		pointers.delete((event as PointerEvent).pointerId);
		game.release(source(event));
	};

	parent.event(button, "pointerdown", press);
	parent.event(button, "pointerup", release);
	parent.event(button, "pointercancel", release);
	parent.event(button, "lostpointercapture", release);
	parent.event(button, "contextmenu", (event) => event.preventDefault());
	parent.event(window, "blur", () => {
		for (const pointer of pointers) game.release(`pointer:${pointer}`);
		pointers.clear();
	});
	parent.cleanup(() => {
		for (const pointer of pointers) game.release(`pointer:${pointer}`);
	});

	const input = parent.computed((effect) => effect.get(players).button(name));
	parent.run((effect) => {
		const { selfPressed = false, combined = false, otherPlayers: others = [] } = effect.get(input) ?? {};

		button.classList.toggle("boy__btn--active", selfPressed);
		button.classList.toggle("boy__btn--combined", combined && !selfPressed);
		button.classList.toggle("boy__btn--remote", others.length > 0);
		button.style.setProperty("--player", others[0]?.color ?? "");
		button.ariaPressed = `${selfPressed}`;

		if (others.length > 0) {
			button.setAttribute("aria-description", `Held on command routes ${others.map((p) => p.id).join(", ")}`);
		} else {
			button.removeAttribute("aria-description");
		}

		count.hidden = others.length === 0;
		count.textContent = `+${others.length}`;
	});

	return button;
}
