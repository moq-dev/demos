/**
 * The base of every demo's custom element: when it may play, and over which connection.
 *
 * The contract host pages rely on is in `EMBED.md`.
 *
 * @module
 */

import * as Moq from "@moq/net";
import frame from "./embed.css?inline";
import { findShadowedTokens } from "./theme.ts";

/** The attributes every embed observes, for a subclass to list beside its own. */
export const EMBED_ATTRIBUTES = ["url", "compact", "paused", "full"] as const;

/** The part of a connection a player can use, whoever owns it. */
export interface BorrowedConnection
	extends Pick<Moq.Connection, "status" | "error" | "origin" | "probe" | "viewers" | "allocator" | "announced"> {
	readonly url: Moq.Signals.Getter<URL | undefined>;
}

function borrow(connection: Moq.Connection): BorrowedConnection {
	// A Getter may be a writable Signal at runtime. Derived exposes only reads, and each URL
	// is a copy so even editing its pathname or searchParams cannot retarget the page.
	const read = <T>(source: Moq.Signals.Getter<T>) => new Moq.Signals.Derived([source], (value) => value);
	return Object.freeze({
		url: new Moq.Signals.Derived([connection.url], (url) => url && new URL(url)),
		status: read(connection.status),
		error: read(connection.error),
		origin: read(connection.origin),
		probe: read(connection.probe),
		viewers: read(connection.viewers),
		allocator: read(connection.allocator),
		announced: connection.announced.bind(connection),
	});
}

type Parser<T> = (value: string | null) => T;
type Attributes = Record<string, Parser<unknown>>;
type Values<A extends Attributes> = { readonly [K in keyof A]: Moq.Signals.Getter<ReturnType<A[K]>> };

function path(fallback: string): Parser<Moq.Path.Valid>;
function path(): Parser<Moq.Path.Valid | undefined>;
function path(fallback?: string): Parser<Moq.Path.Valid | undefined> {
	const initial = fallback === undefined ? undefined : Moq.Path.from(fallback);
	return (value) => (value === null ? initial : Moq.Path.from(value));
}

/** Parsers for demo attributes. Removal restores the default and clears any refusal. */
export const Attr = {
	path,
	flag: (): Parser<boolean> => (value) => value !== null,
	string:
		(validate?: (value: string) => void): Parser<string | undefined> =>
		(value) => {
			if (value === null) return undefined;
			validate?.(value);
			return value;
		},
};

/** Where a player renders, and over what. */
export interface Stage {
	/** The shadow root, holding only the element's stylesheet. Emptied after the player stops. */
	root: ShadowRoot;
	/** Read and subscribe over this connection. The host controls its lifetime and settings. */
	connection: BorrowedConnection;
	/** Whether to fill a small stage instead of laying out a page section. */
	compact: boolean;
}

/** What a demo supplies to become an embed. */
export interface EmbedProps<A extends Attributes = Attributes> {
	/** The demo's name, for its play button. */
	name: string;
	/** Demo styles, applied after the shared frame and theme. */
	css: string;
	/** Demo attributes, in addition to EMBED_ATTRIBUTES. */
	attributes?: A;
	/** Full unless compact, always compact, or compact unless full. */
	layout?: "full-default" | "compact-only" | "compact-default";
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
 *   - `full` - opt into a full page on a compact-default element
 *   - `paused` - stay idle, showing a play button that removes the attribute
 */
export abstract class EmbedElement<A extends Attributes = Attributes> extends HTMLElement {
	readonly #props: EmbedProps<A>;
	readonly #css: string;
	readonly #values: Record<string, Moq.Signals.Signal<unknown>>;
	#reflecting?: string;
	readonly #enabled = new Enabled();
	readonly #own: Moq.Connection;
	#lent?: Moq.Connection;

	#attached = false;
	#updating = false;
	#dirty = false;
	#compact = false;
	#paused = false;
	// The attributes holding an invalid value, which idle the element until each is fixed.
	readonly #refused = new Set<string>();

	#onScreen = false;
	#unobserve?: () => void;
	#playing?: { connection: Moq.Connection; compact: boolean; stop: () => void };

	constructor(props: EmbedProps<A>) {
		super();
		const observed = (this.constructor as { observedAttributes?: readonly string[] }).observedAttributes;
		const attributes = Object.entries(props.attributes ?? {});
		for (const name of [...EMBED_ATTRIBUTES, ...attributes.map(([name]) => name)]) {
			if (!observed?.includes(name)) throw new Error(`Missing "${name}" in observedAttributes`);
		}
		const shadowed = findShadowedTokens(props.css);
		if (shadowed.length) throw new Error(`Demo CSS shadows host theme tokens: ${shadowed.join(", ")}`);
		this.#css = `${frame}\n${props.css}`;
		this.#compact = props.layout === "compact-only" || props.layout === "compact-default";
		this.#values = Object.fromEntries(attributes.map(([name, parse]) => [name, new Moq.Signals.Signal(parse(null))]));
		this.#props = props;
		this.#own = props.connect(this.#enabled);
		cleanup.register(this, this.#own);
	}

	/** Called by the browser when the element joins a document. */
	connectedCallback(): void {
		if (this.#props.layout === "compact-default" && this.hasAttribute("full")) this.#compact = false;
		// A custom element cannot add attributes in its constructor.
		this.#reflect("compact", this.#compact ? "" : null);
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
		if (name === this.#reflecting) return;
		if (name === "url") {
			this.url = newValue ?? undefined;
		} else if (name === "compact") {
			// The parser can supply both attributes before either callback. In that
			// case full wins. An earlier imperative full write already set compact false.
			if (newValue !== null && this.#props.layout === "compact-default" && this.hasAttribute("full")) {
				if (this.#compact || !this.hasAttribute("compact")) return;
			}
			this.compact = newValue !== null;
		} else if (name === "full") {
			if (this.#props.layout === "compact-default") this.compact = newValue === null;
		} else if (name === "paused") {
			this.#paused = newValue !== null;
			this.#update();
		} else {
			this.#write(name, newValue);
		}
	}

	/** Parsed, per-element signals for the player and property getters. */
	protected get values(): Values<A> {
		return this.#values as Values<A>;
	}

	/** Validate in the setter itself. Browsers report callback exceptions without rethrowing to setAttribute. */
	protected setValue<K extends keyof A & string>(
		name: K,
		value: ReturnType<A[K]> extends boolean ? boolean : string | undefined,
	): void;
	protected setValue(name: string, value: string | boolean | undefined): void {
		const raw = typeof value === "boolean" ? (value ? "" : null) : (value ?? null);
		this.#write(name, raw, true);
	}

	#write(name: string, raw: string | null, reflect = false): void {
		this.#validate(name, () => {
			const parse = this.#props.attributes?.[name];
			if (!parse) throw new Error(`Undeclared embed attribute "${name}"`);
			this.#values[name].set(parse(raw));
			if (reflect) this.#reflect(name, raw);
		});
	}

	#reflect(name: string, value: string | null): void {
		if (this.getAttribute(name) === value) return;
		this.#reflecting = name;
		try {
			if (value === null) this.removeAttribute(name);
			else this.setAttribute(name, value);
		} finally {
			this.#reflecting = undefined;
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
		this.#validate("url", () => this.#own.url.set(value === undefined ? undefined : new URL(value)));
	}

	/** Whether the element fills a small stage, mirrored by the `compact` attribute. */
	get compact(): boolean {
		return this.#compact;
	}

	set compact(value: boolean) {
		this.#compact = this.#props.layout === "compact-only" || value;
		this.#reflect("compact", this.#compact ? "" : null);
		if (this.#props.layout === "compact-default") this.#reflect("full", this.#compact ? null : "");
		this.#update();
	}

	/** Whether the element stays idle, mirrored by the `paused` attribute. */
	get paused(): boolean {
		return this.#paused;
	}

	set paused(value: boolean) {
		this.toggleAttribute("paused", value);
	}

	#validate(name: string, apply: () => void): void {
		let valid = false;
		try {
			apply();
			valid = true;
		} finally {
			if (valid) this.#refused.delete(name);
			else this.#refused.add(name);
			this.#update();
		}
	}

	#update(): void {
		// A player's start or stop can synchronously change its host. Finish that
		// transition first, then reconcile against the latest attributes.
		if (this.#updating) {
			this.#dirty = true;
			return;
		}
		this.#updating = true;
		let failure: { error: unknown } | undefined;
		try {
			do {
				this.#dirty = false;
				this.#observe();
				const play = this.#attached && !this.#paused && this.#refused.size === 0 && (!this.#compact || this.#onScreen);
				const playing = this.#playing;
				if (!playing) {
					this.#render(play);
				} else if (!play || playing.connection !== this.connection || playing.compact !== this.#compact) {
					this.#playing = undefined;
					// End publications before disabling the connection. Reconcile the
					// latest state (including the pause button) before reporting errors.
					try {
						playing.stop();
					} catch (error) {
						failure = { error };
					} finally {
						this.#enabled.run(false);
						this.shadowRoot?.replaceChildren();
					}
					this.#dirty = true;
				}
			} while (this.#dirty);
		} finally {
			this.#updating = false;
		}
		if (failure) throw failure.error;
	}

	#render(play: boolean): void {
		if (!this.#attached) {
			this.shadowRoot?.replaceChildren();
			return;
		}

		const root = this.shadowRoot ?? this.attachShadow({ mode: "open" });
		if (!root.firstChild) {
			const style = document.createElement("style");
			style.textContent = this.#css;
			root.append(style);
		}
		// Keep the same focused play button across visibility and property updates.
		const button = root.querySelector(".embed__play");
		if (this.#paused) {
			if (!button) root.append(this.#button());
			return;
		}
		button?.remove();
		if (!play) return;

		const { connection, compact } = this;
		this.#enabled.run(!this.#lent);
		try {
			const stop = this.#props.play({ root, connection: borrow(connection), compact });
			this.#playing = { connection, compact, stop };
		} catch (error) {
			this.#enabled.run(false);
			root.replaceChildren();
			throw error;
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
			// An entry queued before disconnect can arrive after a later mount.
			if (this.#unobserve !== unobserve) return;
			const onScreen = intersecting && !document.hidden;
			if (onScreen === this.#onScreen) return;
			this.#onScreen = onScreen;
			this.#update();
		};
		const observer = new IntersectionObserver((entries) => {
			intersecting = entries[entries.length - 1].isIntersecting;
			changed();
		});
		const unobserve = () => {
			observer.disconnect();
			document.removeEventListener("visibilitychange", changed);
		};
		this.#unobserve = unobserve;
		observer.observe(this);
		document.addEventListener("visibilitychange", changed);
	}
}
