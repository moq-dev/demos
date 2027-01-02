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
import type * as Watch from "@moq/watch";
import { Game } from "./game.ts";
import { mount } from "./ui/element.ts";
import css from "./ui/styles/index.css?inline";

const attributes = {
	prefix: Attr.path("boy"),
	"prefix-game": Attr.path(),
	"prefix-viewer": Attr.path(),
};

const GRACE = Duration.secs(1);

interface GamePrefs {
	muted: boolean;
	volume: number;
	controller: number;
	delay: Watch.Delay;
}

/** Whether any discovered game (or an expanded game in its reconnect grace window) has sound on. */
function audibleGames(
	games: Moq.Signals.Getter<ReadonlyMap<string, Game>>,
	expanded: Moq.Signals.Getter<string | undefined>,
	graceAudible: (id: string) => boolean,
	markSeen: (id: string) => void,
): Moq.Signals.Getter<boolean> {
	const read = () => {
		const id = expanded.peek();
		if (id !== undefined) {
			const game = games.peek().get(id);
			if (game) {
				const playing = !game.userMuted.peek() && game.volume.peek() > 0;
				if (playing) markSeen(id);
				return playing;
			}
			return graceAudible(id);
		}
		for (const game of games.peek().values()) {
			if (game.hovered.peek() && !game.userMuted.peek() && game.volume.peek() > 0) return true;
		}
		return false;
	};
	const subscribe = (fn: (value: boolean) => void) => {
		let initialized = false;
		const effect = new Moq.Signals.Effect((inner) => {
			const current = inner.get(games);
			const id = inner.get(expanded);
			let playing = false;
			if (id !== undefined) {
				const game = current.get(id);
				if (game) {
					playing = !inner.get(game.userMuted) && inner.get(game.volume) > 0;
					if (playing) markSeen(id);
				} else {
					playing = graceAudible(id);
				}
			} else {
				for (const game of current.values()) {
					if (inner.get(game.hovered) && !inner.get(game.userMuted) && inner.get(game.volume) > 0) {
						playing = true;
						break;
					}
				}
			}
			if (initialized) fn(playing);
			else initialized = true;
		});
		return () => effect.close();
	};
	const changed = ((fn?: (value: boolean) => void) => {
		if (fn) {
			const stop = subscribe((value) => {
				stop();
				fn(value);
			});
			return stop;
		}
		return new Promise<boolean>((resolve) => {
			const stop = subscribe((value) => {
				stop();
				resolve(value);
			});
		});
	}) as Moq.Signals.Getter<boolean>["changed"];
	const watch = (fn: (value: boolean) => void) => {
		let disposed = false;
		let notified = false;
		const stop = subscribe((value) => {
			notified = true;
			fn(value);
		});
		queueMicrotask(() => {
			if (!disposed && !notified) fn(read());
		});
		return () => {
			disposed = true;
			stop();
		};
	};
	return { peek: read, subscribe, watch, changed };
}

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
	readonly expanded: Moq.Signals.Signal<string | undefined>;

	/** Reactive map of active game sessions, read by the overlay. Emits on add/remove. @internal */
	readonly games: Moq.Signals.Signal<ReadonlyMap<string, Game>>;

	// Non-default full-mode game preferences preserved across hidden-tab park/resume.
	readonly #prefs: Map<string, GamePrefs>;
	#defaultVolume = 0.25;

	constructor() {
		const expanded = new Moq.Signals.Signal<string | undefined>(undefined);
		const games = new Moq.Signals.Signal<ReadonlyMap<string, Game>>(new Map());
		const prefs = new Map<string, GamePrefs>();
		let seen: Set<string> | undefined;
		let defaultVolume = 0.25;
		super({
			name: "MoQ Boy",
			css,
			attributes,
			backgroundAudio: audibleGames(
				games,
				expanded,
				(id) => {
					if (!seen?.has(id)) return false;
					const saved = prefs.get(id);
					return !saved?.muted && (saved?.volume ?? defaultVolume) > 0;
				},
				(id) => seen?.add(id),
			),
			connect: (enabled) => new Moq.Connection({ enabled, share: false }),
			play: ({ root, connection, compact }) => {
				const effect = new Moq.Signals.Effect();
				const expandedSeen = new Set<string>();
				seen = expandedSeen;
				effect.cleanup(() => {
					if (seen === expandedSeen) seen = undefined;
				});
				effect.run((inner) =>
					this.#runDiscovery(connection, compact, inner, (vol) => {
						defaultVolume = vol;
						this.#defaultVolume = vol;
					}),
				);
				effect.run((inner) => this.#runExpandedGrace(compact, inner, expandedSeen));
				effect.cleanup(mount({ games: this.games, expanded: this.expanded, connection }, root, compact));
				return () => effect.close();
			},
		});
		this.expanded = expanded;
		this.games = games;
		this.#prefs = prefs;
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

	#rememberPrefs(id: string, game: Game) {
		const muted = game.userMuted.peek();
		const volume = game.volume.peek();
		const controller = game.controller.peek();
		const delay = game.delay.peek();
		if (!muted && volume === this.#defaultVolume && controller === 0 && delay === "auto") this.#prefs.delete(id);
		else this.#prefs.set(id, { muted, volume, controller, delay });
	}

	#runDiscovery(
		connection: BorrowedConnection,
		compact: boolean,
		effect: Moq.Signals.Effect,
		onDefaultVolume: (volume: number) => void,
	) {
		const base = effect.get(this.values.prefix);
		const gamePrefix = effect.get(this.values["prefix-game"]) ?? Moq.Path.from(base, "game");
		const viewerPrefix = effect.get(this.values["prefix-viewer"]) ?? Moq.Path.from(base, "viewer");
		// Viewer broadcasts go into the connection's origin and the relay's games arrive in it.
		const origin = effect.get(connection.origin);
		if (!origin) return;

		// Games under the old prefixes go with them.
		const sessions = new Map<string, Game>();
		effect.cleanup(() => {
			for (const [id, game] of sessions) {
				if (!compact) this.#rememberPrefs(id, game);
				game.close();
			}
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
					const game = new Game({ sessionId: id, connection, origin, expanded, gamePrefix, viewerPrefix });
					onDefaultVolume(game.volume.peek());
					if (!compact) {
						const saved = this.#prefs.get(id);
						if (saved) {
							game.userMuted.set(saved.muted);
							game.volume.set(saved.volume);
							game.controller.set(saved.controller);
							game.delay.set(saved.delay);
						}
					}
					sessions.set(id, game);
					this.games.set(new Map(sessions));
				} else if (entry.kind === "absent") {
					const game = sessions.get(id);
					if (game) {
						if (!compact) this.#rememberPrefs(id, game);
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
