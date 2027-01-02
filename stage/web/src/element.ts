import { Attr, EMBED_ATTRIBUTES, EmbedElement } from "@moq/demo-ui/embed";
import * as Moq from "@moq/net";
import type { Stage } from "./embed.ts";
import css from "./style.css?inline";
import { mount, type StageSelection } from "./view.ts";

const attributes = { broadcast: Attr.path("stage/bay") };

/** `<moq-stage>` renders a Stage v1 broadcast and remains idle under the shared embed rules. */
export default class MoqStage extends EmbedElement<typeof attributes> {
	static observedAttributes = [...EMBED_ATTRIBUTES, ...Object.keys(attributes)];

	#stage?: Stage;
	#selection?: StageSelection;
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
				const view = mount(embed, this.values.broadcast, this.#selection);
				this.#stage = view.stage;
				return () => {
					this.#stage = undefined;
					this.#selection = view.close();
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
