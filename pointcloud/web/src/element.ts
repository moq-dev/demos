import * as Moq from "@moq/net";
import { Attr, EMBED_ATTRIBUTES, EmbedElement } from "@moq-demos/ui/embed";
import { DEFAULT_BROADCAST } from "./embed.ts";
import css from "./style.css?inline";
import { mount } from "./view.ts";

const attributes = { broadcast: Attr.path(DEFAULT_BROADCAST) };

/** A live point cloud. Set broadcast to override the default pointcloud/warehouse path. */
export default class MoqPointCloud extends EmbedElement<typeof attributes> {
	static observedAttributes = [...EMBED_ATTRIBUTES, ...Object.keys(attributes)];

	constructor() {
		super({
			name: "MoQ Point Cloud",
			css,
			attributes,
			connect: (enabled) => new Moq.Connection({ enabled }),
			play: (stage) => mount(stage, this.values.broadcast),
		});
	}

	get broadcast() {
		return this.values.broadcast.peek();
	}

	set broadcast(value: string | undefined) {
		this.setValue("broadcast", value);
	}
}

customElements.define("moq-pointcloud", MoqPointCloud);

declare global {
	interface HTMLElementTagNameMap {
		"moq-pointcloud": MoqPointCloud;
	}
}
