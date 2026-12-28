/**
 * The base of every demo's custom element: when it may play, and over which connection.
 *
 * The contract host pages rely on is in `EMBED.md`.
 *
 * @module
 */

import * as Moq from "@moq/net";

/** The attributes every embed observes, for a subclass to list beside its own. */
export const EMBED_ATTRIBUTES = ["url", "compact", "paused"] as const;

/** Where a player renders, and over what. */
export interface Stage {
	/** The shadow root, holding only the element's stylesheet. Emptied after the player stops. */
	root: ShadowRoot;
	/** The connection to play over. It may be the page's, so never configure or close it. */
	connection: Moq.Connection;
	/** Whether to fill a small stage instead of laying out a page section. */
	compact: boolean;
}

/** What a demo supplies to become an embed. */
export interface EmbedProps {
	/** The demo's name, for its play button. */
	name: string;
	/** The stylesheet, which imports `@moq-demos/ui/embed.css`. */
	css: string;
	/** Create the element's own connection, which may dial only while `enabled`. */
	connect: (enabled: Moq.Signals.Signal<boolean>) => Moq.Connection;
	/** Play on `stage` until the returned function is called. */
	play: (stage: Stage) => () => void;
}

/**
 * The own connection's `enabled`, which the page may also write. The page's writes set what it
 * wants and the element sets whether it may run; it reads as on only while both hold. Kept apart, a
 * page's disable survives the element suspending and resuming: an explicit page choice wins.
 */
class Enabled extends Moq.Signals.Signal<boolean> {
	#wanted = true;
	#running = false;

	constructor() {
		super(false);
	}

	override set(value: boolean, force?: true): void {
		this.#wanted = value;
		super.set(value && this.#running, force);
	}

	run(running: boolean): void {
		this.#running = running;
		super.set(this.#wanted && running);
	}
}

// Closes the connection of an element collected while still open. The held value
// must not reach the element, or the registry would keep it alive.
const cleanup = new FinalizationRegistry<Moq.Connection>((connection) => connection.close());

/**
 * A demo element that plays only while it should: in a document, not `paused`, every attribute
 * valid, and, when `compact`, on screen in a visible tab. Otherwise it dials nothing, subscribes to
 * nothing, and listens for no input.
 *
 * Attributes:
 *   - `url` - relay URL of the element's own connection
 *   - `compact` - fill a 16:9 stage the host page sizes, without page chrome
 *   - `paused` - stay idle, showing a play button that removes the attribute
 */
export abstract class EmbedElement extends HTMLElement {
	readonly #props: EmbedProps;
	readonly #enabled = new Enabled();
	readonly #own: Moq.Connection;
	#lent?: Moq.Connection;

	#attached = false;
	#compact = false;
	#paused = false;
	// The attributes holding an invalid value, which idle the element until each is fixed.
	readonly #refused = new Set<string>();

	#onScreen = false;
	#unobserve?: () => void;
	#playing?: { connection: Moq.Connection; compact: boolean; stop: () => void };

	constructor(props: EmbedProps) {
		super();
		this.#props = props;
		this.#own = props.connect(this.#enabled);
		cleanup.register(this, this.#own);
	}

	/** Called by the browser when the element joins a document. */
	connectedCallback(): void {
		this.#attached = true;
		this.#update();
	}

	/** Called by the browser when the element leaves its document. */
	disconnectedCallback(): void {
		this.#attached = false;
		this.#update();
	}

	/** Called by the browser when an observed attribute changes. */
	attributeChangedCallback(name: string, _oldValue: string | null, newValue: string | null): void {
		if (name === "url") {
			this.url = newValue ?? undefined;
		} else if (name === "compact") {
			this.#compact = newValue !== null;
			this.#update();
		} else if (name === "paused") {
			this.#paused = newValue !== null;
			this.#update();
		}
	}

	/**
	 * The connection to play over: the element's own, or one the page lends by assigning it.
	 *
	 * A lent connection is never dialed, configured, or closed here, and the element's own stays
	 * idle meanwhile. Assigning undefined returns to the element's own.
	 */
	get connection(): Moq.Connection {
		return this.#lent ?? this.#own;
	}

	set connection(value: Moq.Connection | undefined) {
		this.#lent = value;
		this.#update();
	}

	/** The relay URL of the element's own connection. The `url` attribute sets it. */
	get url(): URL | undefined {
		return this.#own.url.peek();
	}

	set url(value: string | URL | undefined) {
		this.#own.url.set(value ? new URL(value) : undefined);
	}

	/** Whether the element fills a small stage, mirrored by the `compact` attribute. */
	get compact(): boolean {
		return this.#compact;
	}

	set compact(value: boolean) {
		this.toggleAttribute("compact", value);
	}

	/** Whether the element stays idle, mirrored by the `paused` attribute. */
	get paused(): boolean {
		return this.#paused;
	}

	set paused(value: boolean) {
		this.toggleAttribute("paused", value);
	}

	/** Idle the element while the attribute `name` holds an invalid value. */
	protected refuse(name: string, refused: boolean): void {
		if (refused) this.#refused.add(name);
		else this.#refused.delete(name);
		this.#update();
	}

	#update(): void {
		this.#observe();
		const { connection } = this;
		const compact = this.#compact;
		const play = this.#attached && !this.#paused && this.#refused.size === 0 && (!compact || this.#onScreen);

		const playing = this.#playing;
		const keep = play && playing?.connection === connection && playing.compact === compact;
		// The player before the connection, so what it publishes ends rather than being cut off.
		if (playing && !keep) {
			this.#playing = undefined;
			playing.stop();
		}
		this.#enabled.run(play && !this.#lent);
		if (keep || !this.#attached) return;

		const root = this.shadowRoot ?? this.attachShadow({ mode: "open" });
		const style = document.createElement("style");
		style.textContent = this.#props.css;
		root.replaceChildren(style);
		if (play) {
			this.#playing = { connection, compact, stop: this.#props.play({ root, connection, compact }) };
		} else if (this.#paused) {
			root.append(this.#button());
		}
	}

	#button(): HTMLButtonElement {
		const button = document.createElement("button");
		button.type = "button";
		button.className = "embed__play";
		button.ariaLabel = `Play ${this.#props.name}`;
		button.innerHTML = `<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M8 4v16l12-8Z" /></svg>`;
		button.addEventListener("click", () => {
			this.paused = false;
		});
		return button;
	}

	/** Track whether a compact element can be seen, while it is in a document. */
	#observe(): void {
		const wanted = this.#attached && this.#compact;
		if (wanted === (this.#unobserve !== undefined)) return;
		if (!wanted) {
			this.#unobserve?.();
			this.#unobserve = undefined;
			this.#onScreen = false;
			return;
		}

		let intersecting = false;
		const changed = () => {
			const onScreen = intersecting && !document.hidden;
			if (onScreen === this.#onScreen) return;
			this.#onScreen = onScreen;
			this.#update();
		};
		const observer = new IntersectionObserver((entries) => {
			intersecting = entries[entries.length - 1].isIntersecting;
			changed();
		});
		observer.observe(this);
		document.addEventListener("visibilitychange", changed);
		this.#unobserve = () => {
			observer.disconnect();
			document.removeEventListener("visibilitychange", changed);
		};
	}
}
