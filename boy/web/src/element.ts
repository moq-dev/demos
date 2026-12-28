/**
 * The `<moq-boy>` custom element: discovers Game Boy and NES sessions on a relay and renders them.
 *
 * Side-effectful: importing this registers the element.
 *
 * @module
 */

import * as Moq from "@moq/net";
import { EMBED_ATTRIBUTES, EmbedElement } from "@moq-demos/ui/embed";
import { Game } from "./game.ts";
import { mount } from "./ui/element.ts";
import css from "./ui/styles/index.css?inline";

/** The attributes the element observes. */
const OBSERVED = [...EMBED_ATTRIBUTES, "prefix", "prefix-game", "prefix-viewer"] as const;

const DEFAULT_PREFIX = Moq.Path.from("boy");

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
export default class MoqBoy extends EmbedElement {
	/** The attributes the browser reports changes to. */
	static observedAttributes: typeof OBSERVED = OBSERVED;

	/** The session currently expanded, or undefined for the grid. */
	readonly expanded = new Moq.Signals.Signal<string | undefined>(undefined);

	/** Reactive map of active game sessions, read by the overlay. Emits on add/remove. @internal */
	readonly games = new Moq.Signals.Signal<ReadonlyMap<string, Game>>(new Map());

	readonly #prefix = new Moq.Signals.Signal<Moq.Path.Valid>(DEFAULT_PREFIX);
	readonly #gamePrefixOverride = new Moq.Signals.Signal<Moq.Path.Valid | undefined>(undefined);
	readonly #viewerPrefixOverride = new Moq.Signals.Signal<Moq.Path.Valid | undefined>(undefined);

	constructor() {
		super({
			name: "MoQ Boy",
			css,
			connect: (enabled) => new Moq.Connection({ enabled, share: false }),
			play: ({ root, connection, compact }) => {
				const effect = new Moq.Signals.Effect();
				effect.run((inner) => this.#runDiscovery(connection, inner));
				effect.cleanup(mount(this, root, compact));
				return () => effect.close();
			},
		});
	}

	/** Called by the browser when an observed attribute changes. */
	override attributeChangedCallback(name: string, oldValue: string | null, newValue: string | null) {
		super.attributeChangedCallback(name, oldValue, newValue);
		if (name !== "prefix" && name !== "prefix-game" && name !== "prefix-viewer") return;

		// An invalid path leaves the element idle until fixed, with the error rethrown.
		let path: Moq.Path.Valid | undefined;
		try {
			path = newValue === null ? undefined : Moq.Path.from(newValue);
		} catch (error) {
			this.refuse(name, true);
			throw error;
		}

		if (name === "prefix") {
			this.#prefix.set(path ?? DEFAULT_PREFIX);
		} else if (name === "prefix-game") {
			this.#gamePrefixOverride.set(path);
		} else {
			this.#viewerPrefixOverride.set(path);
		}
		this.refuse(name, false);
	}

	/** The base path prefix, mirrored by the `prefix` attribute. */
	get prefixPath(): string {
		return this.#prefix.peek();
	}

	set prefixPath(value: string) {
		this.#prefix.set(Moq.Path.from(value));
		this.refuse("prefix", false);
	}

	/** The path prefix for game broadcasts, mirrored by the `prefix-game` attribute. */
	get prefixGame(): string {
		return this.#gamePrefixOverride.peek() ?? Moq.Path.from(this.#prefix.peek(), "game");
	}

	set prefixGame(value: string) {
		this.#gamePrefixOverride.set(Moq.Path.from(value));
		this.refuse("prefix-game", false);
	}

	/** The path prefix for viewer broadcasts, mirrored by the `prefix-viewer` attribute. */
	get prefixViewer(): string {
		return this.#viewerPrefixOverride.peek() ?? Moq.Path.from(this.#prefix.peek(), "viewer");
	}

	set prefixViewer(value: string) {
		this.#viewerPrefixOverride.set(Moq.Path.from(value));
		this.refuse("prefix-viewer", false);
	}

	#runDiscovery(connection: Moq.Connection, effect: Moq.Signals.Effect) {
		const base = effect.get(this.#prefix);
		const gamePrefix = effect.get(this.#gamePrefixOverride) ?? Moq.Path.from(base, "game");
		const viewerPrefix = effect.get(this.#viewerPrefixOverride) ?? Moq.Path.from(base, "viewer");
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
}

customElements.define("moq-boy", MoqBoy);

declare global {
	interface HTMLElementTagNameMap {
		"moq-boy": MoqBoy;
	}
}
