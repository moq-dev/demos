import * as DOM from "@moq/demo-ui/dom";
import type { BorrowedConnection } from "@moq/demo-ui/embed";
import { pollGamepads } from "@moq/demo-ui/gamepad";
import { NetworkStatsHud } from "@moq/demo-ui/stats";
import { type Effect, Signal } from "@moq/signals";
import type { Game } from "../../game.ts";
import { KEY_MAP } from "../../game.ts";
import { GAMEPAD_BUTTONS, GamepadMask } from "../../gamepad.ts";
import { type CardState, cardState } from "../state.ts";
import { controls } from "./controls.ts";
import { DETAILS_ID, statsPanel } from "./stats-panel.ts";

/**
 * One game: its screen and players, plus the side panels while expanded.
 *
 * On a compact `stage`, which shares its page with others' controls, it plays only the keys aimed there.
 */
export function gameCard(parent: Effect, game: Game, connection: BorrowedConnection, stage?: HTMLElement): HTMLElement {
	const state = cardState(parent, game);

	const canvas = DOM.create("canvas", { className: "boy__video" });
	// A compact stage takes the focus itself.
	if (!stage) canvas.tabIndex = 0;
	parent.event(canvas, "click", () => game.expanded.set(game.sessionId));
	parent.event(canvas, "keydown", (e) => {
		if (e.key !== " ") return;
		e.preventDefault();
		game.expanded.set(game.sessionId);
	});

	const card = DOM.create(
		"div",
		{ className: "boy__card" },
		DOM.create("div", { className: "boy__screen" }, canvas, playerBar(parent, state)),
	);
	parent.event(card, "mouseenter", () => game.hovered.set(true));
	parent.event(card, "mouseleave", () => game.hovered.set(false));

	parent.run((effect) => {
		const expanded = effect.get(state.expanded);
		card.classList.toggle("boy__card--expanded", expanded);
		if (!expanded) return;

		// Folded again each time the game expands. Only the narrow layouts fold it.
		const details = new Signal(false);
		effect.run((nested) => {
			card.classList.toggle("boy__card--details-open", nested.get(details));
		});

		const hud = new NetworkStatsHud(effect, {
			connection: () => connection,
			media: () => {
				const status = game.status.peek();
				return {
					controlMs: game.controlMs.peek(),
					video: game.videoDecoder.out.stats.peek(),
					audio: game.audioDecoder.out.stats.peek(),
					delay: game.sync.out.delay.peek(),
					// The full layout shows these in its stats panel.
					extra: stage && { Emulator: status?.location, Uptime: status?.stats && `${status.stats.wall_secs} s` },
				};
			},
		});
		DOM.render(effect, card, [
			hud.element,
			DOM.create("div", { className: "boy__panel boy__panel--left" }, controls(effect, state, details)),
			DOM.create("div", { id: DETAILS_ID, className: "boy__panel boy__panel--right" }, statsPanel(effect, state)),
		]);
	});

	parent.run((effect) => {
		const native = effect.get(game.dimensions);
		card.style.setProperty("--boy-aspect", native ? `${native.width / native.height}` : "");
	});

	keysAndPads(parent, state, stage);

	// The game wires its canvas into the renderer.
	game.canvas.set(canvas);

	return card;
}

/**
 * Keys and gamepads play whichever game is expanded or hovered. With a `scope`, keys count only when
 * aimed within it, and gamepads only while it has focus.
 */
function keysAndPads(parent: Effect, { game, expanded }: CardState, scope?: HTMLElement) {
	// Each physical key and gamepad button has its own source, so a pointer or another device can
	// continue holding the same console button independently.
	const sources = new Set<string>();
	const hold = (key: string, button: string) => {
		const source = key.startsWith("gamepad:") ? key : `keyboard:${key}`;
		sources.add(source);
		game.hold(source, button);
	};
	const drop = (key: string) => {
		const source = key.startsWith("gamepad:") ? key : `keyboard:${key}`;
		sources.delete(source);
		game.release(source);
	};
	const release = () => {
		for (const source of sources) game.release(source);
		sources.clear();
	};

	parent.event(document, "keydown", (e) => {
		if (!game.active.peek()) return;
		if (scope && !e.composedPath().includes(scope)) return;
		if (isEditable(e.target) || isEditable(e.composedPath()[0])) return;
		if (e.ctrlKey || e.metaKey || e.altKey) return;

		const button = KEY_MAP[e.key];
		if (button) {
			e.preventDefault();
			if (e.repeat) return;
			hold(e.code || e.key.toLowerCase(), button);
		} else if (e.key === "Escape" && expanded.peek() && !scope) {
			game.expanded.set(undefined);
			e.preventDefault();
		}
	});

	parent.event(document, "keyup", (e) => {
		if (!game.active.peek()) return;

		const key = e.code || e.key.toLowerCase();
		const source = `keyboard:${key}`;
		if (!sources.has(source)) return;
		e.preventDefault();
		drop(key);
	});

	parent.event(window, "blur", release);
	// Keys stop arriving once focus leaves, so let go of what is held.
	if (scope) {
		parent.event(scope, "focusout", (event) => {
			const { relatedTarget } = event as FocusEvent;
			if (!(relatedTarget instanceof Node && scope.contains(relatedTarget))) release();
		});
	}

	// An inactive card gets no key-up.
	parent.run((effect) => {
		if (!effect.get(game.active)) release();
	});

	parent.run((effect) => {
		if (!effect.get(game.active)) return;

		const pads = new GamepadMask();
		let last = 0;
		const play = (next: number) => {
			const diff = last ^ next;
			if (diff === 0) return;
			for (let bit = 0; bit < GAMEPAD_BUTTONS.length; bit++) {
				const mask = 1 << bit;
				if ((diff & mask) === 0) continue;
				const button = GAMEPAD_BUTTONS[bit];
				if (next & mask) hold(`gamepad:${button}`, button);
				else drop(`gamepad:${button}`);
			}
			last = next;
		};
		// Another window's game may be using the same pad, or another player on this page.
		pollGamepads(effect, {
			within: scope,
			onPoll: (connected) => play(pads.poll(connected)),
			onStop: () => play(0),
		});
	});
}

/** Host-page editors must retain their keyboard shortcuts when a full Boy element is mounted. */
function isEditable(target: EventTarget | null | undefined): boolean {
	if (!target || typeof target !== "object") return false;
	const element = target as HTMLElement;
	const tag = typeof element.tagName === "string" ? element.tagName.toLowerCase() : "";
	if (tag === "input") {
		const type = typeof (element as HTMLInputElement).type === "string" ? (element as HTMLInputElement).type : "text";
		return !["button", "checkbox", "color", "file", "image", "radio", "range", "reset", "submit"].includes(
			type.toLowerCase(),
		);
	}
	return tag === "textarea" || tag === "select" || element.isContentEditable === true;
}

const arrows = new Map([
	["up", "↑"],
	["down", "↓"],
	["left", "←"],
	["right", "→"],
]);

/** The same live inputs preview a game on the grid and identify players while playing. */
function playerBar(parent: Effect, { game, expanded, players }: CardState): HTMLElement {
	const mode = DOM.create("span", { className: "boy__mode" });
	const hasStatus = parent.computed((effect) => effect.get(game.status) !== undefined);
	parent.run((effect) => {
		const { others, total, sharing } = effect.get(players);
		const playing = effect.get(expanded);
		mode.hidden = !playing && others === 0;
		if (!playing) {
			mode.textContent = `${total} playing`;
		} else if (effect.get(game.controllers) > 1) {
			mode.textContent = `P${effect.get(game.controller) + 1}${company(sharing)}`;
		} else {
			mode.textContent = effect.get(hasStatus) ? `Shared controls${company(others)}` : "Shared controls";
		}
	});

	const inputs = DOM.create("div", { className: "boy__inputs" });
	const remote = parent.computed((effect) => effect.get(players).remote);
	parent.run((effect) => {
		const playing = effect.get(expanded);
		inputs.replaceChildren(
			...(effect.get(remote) ?? []).map((player) => {
				const held = player.buttons.map((button) => arrows.get(button) ?? button.toUpperCase()).join(" ");
				const slot = effect.get(game.controllers) > 1 ? `P${player.controller + 1} ` : "";
				const row = DOM.create("span", { className: "boy__player", title: `Command route ${player.id}` });
				row.style.setProperty("--player", player.color);
				if (playing) row.append(DOM.create("span", { className: "boy__id" }, player.id));
				row.append(slot + held);
				return row;
			}),
		);
	});

	return DOM.create(
		"div",
		{ className: "boy__players" },
		DOM.create(
			"div",
			{ className: "boy__heading" },
			DOM.create("span", { className: "boy__name" }, game.sessionId),
			mode,
		),
		inputs,
	);
}

/** Who else is on this viewer's controller. */
function company(others: number): string {
	if (others === 0) return " · Solo";
	return ` · +${others} other player${others === 1 ? "" : "s"}`;
}
