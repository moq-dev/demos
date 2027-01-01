import * as DOM from "@moq/demo-ui/dom";
import type { BorrowedConnection } from "@moq/demo-ui/embed";
import type { Dispose, Effect, Getter, Signal } from "@moq/signals";
import type { Game } from "../../game.ts";
import { gameCard } from "./game-card.ts";

/** What the grid reads from the element. */
export interface GridSource {
	games: Getter<ReadonlyMap<string, Game>>;
	expanded: Signal<string | undefined>;
	connection: Pick<BorrowedConnection, "status">;
}

/** Every discovered game, or why there is none. When `compact`, it takes focus and the game's keys. */
export function grid(parent: Effect, boy: GridSource, compact = false): HTMLElement {
	const root = DOM.create("div", { className: "boy__grid" });
	// Clicking anywhere on a compact stage must give it the keys.
	if (compact) root.tabIndex = 0;

	parent.run((effect) => {
		root.classList.toggle("boy__grid--expanded", effect.get(boy.expanded) !== undefined);
	});

	parent.run((effect) => {
		const status = effect.get(boy.connection.status);
		if (effect.get(boy.games).size > 0 || status === "disconnected") return;

		const text = status === "connecting" ? "Connecting..." : "No games found";
		DOM.render(effect, root, DOM.create("div", { className: "boy__empty" }, DOM.create("span", {}, text)));
	});

	// A card lives as long as its game, so others coming and going never disturb its canvas or a held button.
	// The map keeps insertion order, so appending each new card matches it.
	const cards = new Map<Game, Dispose>();
	parent.run((effect) => {
		const games = new Set(effect.get(boy.games).values());

		for (const [game, dispose] of cards) {
			if (games.has(game)) continue;
			dispose();
			cards.delete(game);
		}

		for (const game of games) {
			if (cards.has(game)) continue;
			cards.set(
				game,
				parent.run((card) => DOM.render(card, root, gameCard(card, game, compact ? root : undefined))),
			);
		}
	});

	// A disconnect can retract the expanded card before its grace period expires. Keep a usable
	// escape hatch visible during that interval instead of leaving the full layout blank.
	parent.run((effect) => {
		const id = effect.get(boy.expanded);
		if (id === undefined || effect.get(boy.games).has(id)) return;
		const back = DOM.create(
			"button",
			{ type: "button", className: "boy__back-btn", attributes: { "aria-label": "Back" } },
			"← Back",
		);
		effect.event(back, "click", () => boy.expanded.set(undefined));
		DOM.render(effect, root, back);
	});

	return root;
}
