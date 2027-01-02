import { Derived, type Effect, type Getter, Signal } from "@moq/signals";
import type { Game } from "../game.ts";
import { players } from "../players.ts";
import type { GameStatus } from "../schemas.ts";

/** What one card's components share. */
export interface CardState {
	/** The game the card shows. */
	game: Game;
	/** Whether this game is the expanded one. */
	expanded: Getter<boolean>;
	/** Who is playing, and the buttons each holds. */
	players: Getter<ReturnType<typeof players>>;
}

interface PlayersInput {
	viewerId: string | undefined;
	controller: number;
	localButtons: readonly string[];
	buttons: readonly string[] | undefined;
	inputs: Record<string, string[]> | undefined;
	slots: Record<string, Record<string, string[]>> | undefined;
	latencyIds: readonly string[] | undefined;
}

function sameStringList(a: readonly string[] | undefined, b: readonly string[] | undefined): boolean {
	if (a === b) return true;
	if (!a || !b || a.length !== b.length) return false;
	for (let i = 0; i < a.length; i++) {
		if (a[i] !== b[i]) return false;
	}
	return true;
}

function sameButtonMap(a: Record<string, string[]> | undefined, b: Record<string, string[]> | undefined): boolean {
	if (a === b) return true;
	if (!a || !b) return false;
	const keysA = Object.keys(a);
	const keysB = Object.keys(b);
	if (keysA.length !== keysB.length) return false;
	for (let i = 0; i < keysA.length; i++) {
		const key = keysA[i];
		if (!Object.hasOwn(b, key) || !sameStringList(a[key], b[key])) return false;
	}
	return true;
}

function sameSlots(
	a: Record<string, Record<string, string[]>> | undefined,
	b: Record<string, Record<string, string[]>> | undefined,
): boolean {
	if (a === b) return true;
	if (!a || !b) return false;
	const keysA = Object.keys(a);
	const keysB = Object.keys(b);
	if (keysA.length !== keysB.length) return false;
	for (let i = 0; i < keysA.length; i++) {
		const key = keysA[i];
		if (!Object.hasOwn(b, key) || !sameButtonMap(a[key], b[key])) return false;
	}
	return true;
}

function extractPlayersInput(
	status: GameStatus | undefined,
	viewerId: string | undefined,
	localButtons: readonly string[],
	controller: number,
): PlayersInput {
	return {
		viewerId,
		controller,
		localButtons,
		buttons: status?.buttons,
		inputs: status?.inputs,
		slots: status?.slots,
		latencyIds: status ? Object.keys(status.latency) : undefined,
	};
}

function samePlayersInput(a: PlayersInput, b: PlayersInput): boolean {
	return (
		a.viewerId === b.viewerId &&
		a.controller === b.controller &&
		sameStringList(a.localButtons, b.localButtons) &&
		sameStringList(a.buttons, b.buttons) &&
		sameStringList(a.latencyIds, b.latencyIds) &&
		sameButtonMap(a.inputs, b.inputs) &&
		sameSlots(a.slots, b.slots)
	);
}

/** Derive a card's shared state from its game. */
export function cardState(parent: Effect, game: Game): CardState {
	// Leaving a hovered card withdraws the command route before the server reports the release.
	let lastViewerId = game.viewerId.peek();
	const initialStatus = game.status.peek();
	const initialLocal = game.localButtons.peek();
	const initialController = game.controller.peek();
	let prevInput = extractPlayersInput(initialStatus, lastViewerId, initialLocal, initialController);
	const current = new Signal(players(initialStatus, lastViewerId, initialLocal, undefined, initialController));

	parent.run((effect) => {
		lastViewerId = effect.get(game.viewerId) ?? lastViewerId;
		const status = effect.get(game.status);
		const localButtons = effect.get(game.localButtons);
		const controller = effect.get(game.controller);
		const nextInput = extractPlayersInput(status, lastViewerId, localButtons, controller);
		// Stats ticks (1 Hz) replace the GameStatus object without changing players or holds.
		if (samePlayersInput(prevInput, nextInput)) return;
		prevInput = nextInput;
		current.set(players(status, lastViewerId, localButtons, current.peek().localIds, controller));
	});

	return {
		game,
		expanded: new Derived([game.expanded], (id) => id === game.sessionId),
		players: current,
	};
}
