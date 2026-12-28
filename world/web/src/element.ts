/**
 * The `<moq-world>` custom element: plays an interactive world model from a relay and steers it.
 *
 * Side-effectful: importing this registers the element.
 *
 * @module
 */

import * as Moq from "@moq/net";
import { EMBED_ATTRIBUTES, EmbedElement } from "@moq-demos/ui/embed";
import css from "./style.css?inline";
import { mount } from "./view.ts";
import { World } from "./world.ts";

/** The attributes the element observes. */
const OBSERVED = [...EMBED_ATTRIBUTES, "broadcast", "viewer-prefix", "single-viewer"] as const;

const DEFAULT_BROADCAST = Moq.Path.from("world.hang");
const DEFAULT_VIEWER_PREFIX = Moq.Path.from("viewer/world");

/**
 * `<moq-world>` web component: renders the world and its latency in a Shadow DOM.
 *
 * Attributes, beside `url`, `compact`, and `paused` of {@link EmbedElement}:
 *   - `broadcast` - Path of the world's broadcast (default: "world.hang")
 *   - `viewer-prefix` - Path prefix for viewer broadcasts (default: "viewer/world")
 *   - `single-viewer` - Nobody else steers this world, so without a `frame-timing` track the latency
 *     may come from the sequence drawn into the picture. Off by default.
 *
 * While a viewer gives input, it publishes a control broadcast at `{viewer-prefix}/{id}`.
 */
export default class MoqWorld extends EmbedElement {
	/** The attributes the browser reports changes to. */
	static observedAttributes: typeof OBSERVED = OBSERVED;

	readonly #broadcast = new Moq.Signals.Signal<Moq.Path.Valid>(DEFAULT_BROADCAST);
	readonly #viewerPrefix = new Moq.Signals.Signal<Moq.Path.Valid>(DEFAULT_VIEWER_PREFIX);
	readonly #singleViewer = new Moq.Signals.Signal(false);

	constructor() {
		super({
			name: "MoQ World",
			css,
			connect: (enabled) => new Moq.Connection({ enabled }),
			play: ({ root, connection }) =>
				mount(root, connection, (canvas) => {
					return new World({
						connection,
						broadcast: this.#broadcast,
						viewerPrefix: this.#viewerPrefix,
						singleViewer: this.#singleViewer,
						canvas,
					});
				}),
		});
	}

	/** Called by the browser when an observed attribute changes. */
	override attributeChangedCallback(name: string, oldValue: string | null, newValue: string | null) {
		super.attributeChangedCallback(name, oldValue, newValue);
		if (name === "single-viewer") {
			this.#singleViewer.set(newValue !== null);
		} else if (name === "broadcast" || name === "viewer-prefix") {
			const [path, fallback] =
				name === "broadcast" ? [this.#broadcast, DEFAULT_BROADCAST] : [this.#viewerPrefix, DEFAULT_VIEWER_PREFIX];
			let valid = false;
			try {
				path.set(newValue === null ? fallback : Moq.Path.from(newValue));
				valid = true;
			} finally {
				this.refuse(name, !valid);
			}
		}
	}
}

customElements.define("moq-world", MoqWorld);

declare global {
	interface HTMLElementTagNameMap {
		"moq-world": MoqWorld;
	}
}
