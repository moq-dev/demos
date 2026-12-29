/**
 * The `<moq-world>` custom element: plays an interactive world model from a relay and steers it.
 *
 * Side-effectful: importing this registers the element.
 *
 * @module
 */

import * as Moq from "@moq/net";
import { Attr, EMBED_ATTRIBUTES, EmbedElement } from "@moq-demos/ui/embed";
import css from "./style.css?inline";
import { mount } from "./view.ts";
import { World } from "./world.ts";

const attributes = {
	broadcast: Attr.path("world.hang"),
	"viewer-prefix": Attr.path("viewer/world"),
	"single-viewer": Attr.flag(),
};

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
export default class MoqWorld extends EmbedElement<typeof attributes> {
	/** The attributes the browser reports changes to. */
	static observedAttributes = [...EMBED_ATTRIBUTES, ...Object.keys(attributes)];

	constructor() {
		super({
			name: "MoQ World",
			css,
			attributes,
			connect: (enabled) => new Moq.Connection({ enabled }),
			play: ({ root, connection }) =>
				mount(root, connection, (canvas) => {
					return new World({
						connection,
						broadcast: this.values.broadcast,
						viewerPrefix: this.values["viewer-prefix"],
						singleViewer: this.values["single-viewer"],
						canvas,
					});
				}),
		});
	}

	get broadcast() {
		return this.values.broadcast.peek();
	}

	set broadcast(value: string | undefined) {
		this.setValue("broadcast", value);
	}

	get viewerPrefix() {
		return this.values["viewer-prefix"].peek();
	}

	set viewerPrefix(value: string | undefined) {
		this.setValue("viewer-prefix", value);
	}

	get singleViewer() {
		return this.values["single-viewer"].peek();
	}

	set singleViewer(value: boolean) {
		this.setValue("single-viewer", value);
	}
}

customElements.define("moq-world", MoqWorld);

declare global {
	interface HTMLElementTagNameMap {
		"moq-world": MoqWorld;
	}
}
