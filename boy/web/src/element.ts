/**
 * The `<moq-boy>` custom element: discovers Game Boy and NES sessions on a relay and renders them.
 *
 * Side-effectful: importing this registers the element.
 *
 * @module
 */

import { Duration } from "@moq/clock";
import { Attr, type BorrowedConnection, EMBED_ATTRIBUTES, EmbedElement } from "@moq/demo-ui/embed";
import * as Moq from "@moq/net";
import { Game } from "./game.ts";
import { mount } from "./ui/element.ts";
import css from "./ui/styles/index.css?inline";

const attributes = {
	prefix: Attr.path("boy"),
	"prefix-game": Attr.path(),
	"prefix-viewer": Attr.path(),
};

const GRACE = Duration.secs(1);

/**
 * `<moq-boy>` web component - discovers and manages Game Boy and NES streaming sessions,
 * and renders the interactive UI in a Shadow DOM.
 *
 * Attributes, beside `url`, `compact`, and `paused` of {@link EmbedElement}:
 *   - `prefix` - Base path prefix (default: "boy"). Derives prefix-game and prefix-viewer.
 *   - `prefix-game` - Path prefix for game broadcasts (default: `{prefix}/game`)
 *   - `prefix-viewer` - Path prefix for viewer broadcasts (default: `{prefix}/viewer`)
 *
 * While a viewer gives input to a game, it publishes a command broadcast at `{prefix-viewer}/{game}/{id}`.
 */
export default class MoqBoy extends EmbedElement<typeof attributes> {
	/** The attributes the browser reports changes to. */
	static observedAttributes = [...EMBED_ATTRIBUTES, ...Object.keys(attributes)];

	/** The session currently expanded, or undefined for the grid. */
	readonly expanded = new Moq.Signals.Signal<string | undefined>(undefined);

	/** Reactive map of active game sessions, read by the overlay. Emits on add/remove. @internal */
	readonly games = new Moq.Signals.Signal<ReadonlyMap<string, Game>>(new Map());

	constructor() {
		super({
			name: "MoQ Boy",
			css,
			attributes,
			connect: (enabled) => new Moq.Connection({ enabled, share: false }),
			play: ({ root, connection, compact }) => {
				const effect = new Moq.Signals.Effect();
				const expandedSeen = new Set<string>();
				effect.run((inner) => this.#runDiscovery(connection, inner));
				effect.run((inner) => this.#runExpandedGrace(compact, inner, expandedSeen));
				effect.cleanup(mount({ games: this.games, expanded: this.expanded, connection }, root, compact));
				return () => effect.close();
			},
		});
	}

	/** The base path prefix, mirrored by the `prefix` attribute. */
	get prefixPath(): string {
		return this.values.prefix.peek();
	}

	set prefixPath(value: string | undefined) {
		this.setValue("prefix", value);
	}

	/** The path prefix for game broadcasts, mirrored by the `prefix-game` attribute. */
	get prefixGame(): string {
		return this.values["prefix-game"].peek() ?? Moq.Path.from(this.prefixPath, "game");
	}

	set prefixGame(value: string | undefined) {
		this.setValue("prefix-game", value);
	}

	/** The path prefix for viewer broadcasts, mirrored by the `prefix-viewer` attribute. */
	get prefixViewer(): string {
		return this.values["prefix-viewer"].peek() ?? Moq.Path.from(this.prefixPath, "viewer");
	}

	set prefixViewer(value: string | undefined) {
		this.setValue("prefix-viewer", value);
	}

	#runDiscovery(connection: BorrowedConnection, effect: Moq.Signals.Effect) {
		const base = effect.get(this.values.prefix);
		const gamePrefix = effect.get(this.values["prefix-game"]) ?? Moq.Path.from(base, "game");
		const viewerPrefix = effect.get(this.values["prefix-viewer"]) ?? Moq.Path.from(base, "viewer");
		// Viewer broadcasts go into the connection's origin and the relay's games arrive in it.
		const origin = effect.get(connection.origin);
		if (!origin) return;

		// Games under the old prefixes go with them.
		const sessions = new Map<string, Game>();
		effect.cleanup(() => {
			for (const game of sessions.values()) game.close();
			this.games.set(new Map());
		});

		// The origin's stream spans reconnects: entries retract when the session dies and
		// return when the next one re-announces them, so this loop never needs to restart.
		const announced = origin.announced(gamePrefix);
		effect.cleanup(() => announced.close());

		effect.spawn(async () => {
			for (;;) {
				const entry = await effect.race([announced.next()]);
				if (!entry) break;

				// Each game is a direct child of the prefix; anything deeper or the prefix itself names none.
				const rest = Moq.Path.stripPrefix(gamePrefix, entry.prefix);
				if (!rest || Moq.Path.parts(rest).length !== 1) continue;

				const id: string = rest;
				if (entry.kind === "present" && !sessions.has(id)) {
					const { expanded } = this;
					sessions.set(id, new Game({ sessionId: id, connection, origin, expanded, gamePrefix, viewerPrefix }));
					this.games.set(new Map(sessions));
				} else if (entry.kind === "absent") {
					const game = sessions.get(id);
					if (game) {
						game.close();
						sessions.delete(id);
						this.games.set(new Map(sessions));
					}
				}
			}
		});
	}

	#runExpandedGrace(compact: boolean, effect: Moq.Signals.Effect, seen: Set<string>) {
		if (compact) return;
		// A session must have been discovered before its absence starts the grace period.
		// This keeps a slow initial connection from collapsing a preselected game.
		const id = effect.get(this.expanded);
		const games = effect.get(this.games);
		if (id === undefined) return;
		if (games.has(id)) {
			seen.add(id);
			return;
		}
		if (!seen.has(id)) return;
		effect.timer(() => {
			if (this.expanded.peek() === id && !this.games.peek().has(id)) this.expanded.set(undefined);
		}, GRACE);
	}
}

customElements.define("moq-boy", MoqBoy);

declare global {
	interface HTMLElementTagNameMap {
		"moq-boy": MoqBoy;
	}
}
