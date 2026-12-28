import * as Moq from "@moq/net";
import { EMBED_ATTRIBUTES, EmbedElement } from "@moq-demos/ui/embed";
import { DEFAULT_BROADCAST } from "./embed.ts";
import css from "./style.css?inline";
import { mount } from "./view.ts";

/** A live point cloud. Set broadcast to override the default pointcloud/warehouse path. */
export default class MoqPointCloud extends EmbedElement {
	static observedAttributes = [...EMBED_ATTRIBUTES, "broadcast"];
	#broadcast = new Moq.Signals.Signal(Moq.Path.from(DEFAULT_BROADCAST));

	constructor() {
		super({
			name: "MoQ Point Cloud",
			css,
			connect: (enabled) => new Moq.Connection({ enabled }),
			play: (stage) => mount(stage, this.#broadcast),
		});
	}

	get broadcast() {
		return this.#broadcast.peek();
	}

	set broadcast(value: string) {
		this.setAttribute("broadcast", value);
	}

	override attributeChangedCallback(name: string, previous: string | null, value: string | null) {
		let valid = false;
		try {
			if (name === "broadcast") this.#broadcast.set(Moq.Path.from(value ?? DEFAULT_BROADCAST));
			else super.attributeChangedCallback(name, previous, value);
			valid = true;
		} finally {
			if (name === "broadcast" || name === "url") this.refuse(name, !valid);
		}
	}
}

customElements.define("moq-pointcloud", MoqPointCloud);

declare global {
	interface HTMLElementTagNameMap {
		"moq-pointcloud": MoqPointCloud;
	}
}
