import * as Moq from "@moq/net";
import { Attr, EMBED_ATTRIBUTES, EmbedElement } from "@moq-demos/ui/embed";
import type { Stage } from "./embed.ts";
import css from "./style.css?inline";
import { mount } from "./view.ts";

const attributes = { broadcast: Attr.path("stage/bay") };

/** `<moq-stage>` renders a Stage v1 broadcast and remains idle under the shared embed rules. */
export default class MoqStage extends EmbedElement<typeof attributes> {
	static observedAttributes = [...EMBED_ATTRIBUTES, ...Object.keys(attributes)];

	#stage?: Stage;
	get stage() {
		return this.#stage;
	}
	constructor() {
		super({
			name: "MoQ Stage",
			css,
			attributes,
			layout: "compact-default",
			connect: (enabled) => new Moq.Connection({ enabled }),
			play: (embed) => {
				const view = mount(embed, this.values.broadcast);
				this.#stage = view.stage;
				return () => {
					this.#stage = undefined;
					view.close();
				};
			},
		});
	}

	get broadcast() {
		return this.values.broadcast.peek();
	}
	set broadcast(value: string | undefined) {
		this.setValue("broadcast", value);
	}
}

customElements.define("moq-stage", MoqStage);

declare global {
	interface HTMLElementTagNameMap {
		"moq-stage": MoqStage;
	}
}
