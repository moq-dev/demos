import { Duration } from "@moq/clock";
import * as DOM from "@moq/demo-ui/dom";
import { type Effect, Signal } from "@moq/signals";
import type { GridSource } from "./grid.ts";

/**
 * How long a chosen game may take to appear. Games are discovered one at a time, on every mount and
 * reconnect, so another may well arrive before it.
 */
const GRACE = Duration.secs(1);

/**
 * Keep one game on a compact stage, and offer the next one.
 *
 * The chosen game stays until it leaves, so another coming online never interrupts play. Sound
 * starts off, since nobody asked a front page for it, and then follows the viewer across games.
 */
export function tuner(parent: Effect, { games, expanded }: Pick<GridSource, "games" | "expanded">): HTMLElement {
	const muted = new Signal(true);

	const tune = (id: string) => {
		// Before it is expanded, which is what starts its sound.
		games.peek().get(id)?.userMuted.set(muted.peek());
		expanded.set(id);
	};

	// The game this stage tuned, so one the page expanded beforehand is muted like any other.
	let tuned: unknown;
	parent.run((effect) => {
		const online = effect.get(games);
		const id = effect.get(expanded);
		const game = id === undefined ? undefined : online.get(id);
		if (!game) {
			const [first] = online.keys();
			if (first === undefined) return;
			if (id === undefined) tune(first);
			else effect.timer(() => tune(first), GRACE);
			return;
		}
		if (tuned !== game) {
			tuned = game;
			game.userMuted.set(muted.peek());
		}
		effect.watch(game.userMuted, (value) => muted.set(value));
	});

	const next = DOM.create("button", { type: "button", className: "boy__next" }, "Next game");
	parent.event(next, "click", () => {
		const ids = [...games.peek().keys()];
		if (ids.length === 0) return;
		tune(ids[(ids.indexOf(expanded.peek() ?? "") + 1) % ids.length]);
	});
	parent.run((effect) => {
		next.hidden = effect.get(games).size < 2;
	});
	return next;
}
