/**
 * The `<moq-carla>` custom element: discovers simulated vehicles on a relay and
 * lets a viewer watch and steer them.
 *
 * Side-effectful: importing this registers the element.
 *
 * @module
 */

import * as Moq from "@moq/net";
import { EMBED_ATTRIBUTES, EmbedElement } from "@moq-demos/ui/embed";
import { mount, PREVIEW } from "./player.ts";
import css from "./style.css?inline";

/**
 * `<moq-carla>` web component: renders the CARLA player in a Shadow DOM.
 *
 * Its attributes are `url`, `compact`, and `paused` of {@link EmbedElement}.
 */
export default class MoqCarla extends EmbedElement {
	/** The attributes the browser reports changes to. */
	static observedAttributes: typeof EMBED_ATTRIBUTES = EMBED_ATTRIBUTES;

	constructor() {
		super({
			name: "CARLA",
			css,
			connect: (enabled) => new Moq.Connection({ enabled: PREVIEW ? false : enabled }),
			play: ({ root, connection, compact }) => mount(root, connection, compact),
		});
	}
}

customElements.define("moq-carla", MoqCarla);

declare global {
	interface HTMLElementTagNameMap {
		"moq-carla": MoqCarla;
	}
}
