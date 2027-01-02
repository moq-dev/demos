/** `<moq-fleet>` embeddable fleet monitor and teleoperation stage. */

import { Attr, EMBED_ATTRIBUTES, EmbedElement } from "@moq/demo-ui/embed";
import * as Moq from "@moq/net";
import { FleetController } from "./fleet.ts";
import { MapView } from "./roster.ts";
import css from "./style.css?inline";
import { PovView } from "./views.ts";

interface FleetSelection {
	focused?: string;
	target?: string;
	layer: "rgb" | "lidar" | "projection";
	radar: boolean;
}

const attributes = { status: Attr.path("fleet/status"), "viewer-prefix": Attr.path("viewer/fleet") };
export default class MoqFleet extends EmbedElement<typeof attributes> {
	static observedAttributes = [...EMBED_ATTRIBUTES, ...Object.keys(attributes)];
	#selection?: FleetSelection;

	constructor() {
		super({
			name: "MoQ Fleet",
			css,
			attributes,
			layout: "full-default",
			connect: (enabled) => new Moq.Connection({ enabled }),
			play: ({ root, connection, compact }) => {
				const board = document.createElement("div");
				board.className = "board";
				root.append(board);
				const controller = new FleetController({
					connection,
					status: this.values.status,
					viewerPrefix: this.values["viewer-prefix"],
				});
				const effect = new Moq.Signals.Effect();
				const saved = this.#selection;
				let restored = !saved;
				if (saved) {
					if (saved.focused !== undefined) {
						controller.setFocused(saved.focused);
						if (saved.layer !== "rgb") controller.setLayer(saved.layer);
						if (saved.radar) controller.setRadar(true);
						restored = true;
					} else if (saved.layer !== "rgb" || saved.radar) {
						effect.run((inner) => {
							if (restored) return;
							const displayed = inner.get(controller.displayed);
							if (!displayed) return;
							restored = true;
							if (saved.target !== undefined && displayed !== saved.target) return;
							if (saved.layer !== "rgb") controller.setLayer(saved.layer);
							if (saved.radar) controller.setRadar(true);
						});
					} else {
						restored = true;
					}
				}
				const map = new MapView(effect, controller, compact);
				const pov = new PovView(effect, controller, connection, map.toggle, compact);
				board.append(pov.element, map.element);
				if (!compact) board.append(map.roster);
				effect.cleanup(() => {
					if (restored && controller.status.peek()) {
						// Clear any transient hover preview so cleanup captures the focused agent's own layers.
						if (controller.hovered.peek() !== undefined) controller.setHovered(undefined);
						const focused = controller.focused.peek();
						const target = controller.displayed.peek();
						const layer = controller.lidar.peek() ? "lidar" : controller.projection.peek() ? "projection" : "rgb";
						const radar = controller.radar.peek() !== undefined;
						this.#selection =
							focused !== undefined || layer !== "rgb" || radar ? { focused, target, layer, radar } : undefined;
					}
					controller.close();
					board.remove();
				});
				return () => effect.close();
			},
		});
	}
	get status() {
		return this.values.status.peek();
	}
	set status(value: string | undefined) {
		this.setValue("status", value);
	}
	get viewerPrefix() {
		return this.values["viewer-prefix"].peek();
	}
	set viewerPrefix(value: string | undefined) {
		this.setValue("viewer-prefix", value);
	}
}
customElements.define("moq-fleet", MoqFleet);
declare global {
	interface HTMLElementTagNameMap {
		"moq-fleet": MoqFleet;
	}
}
