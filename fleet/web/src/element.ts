/** `<moq-fleet>` embeddable fleet monitor and teleoperation stage. */

import { Attr, EMBED_ATTRIBUTES, EmbedElement } from "@moq/demo-ui/embed";
import * as Moq from "@moq/net";
import { FleetController } from "./fleet.ts";
import { MapView } from "./roster.ts";
import css from "./style.css?inline";
import { PovView } from "./views.ts";

const attributes = { status: Attr.path("fleet/status"), "viewer-prefix": Attr.path("viewer/fleet") };
export default class MoqFleet extends EmbedElement<typeof attributes> {
	static observedAttributes = [...EMBED_ATTRIBUTES, ...Object.keys(attributes)];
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
				const map = new MapView(effect, controller, compact);
				const pov = new PovView(effect, controller, connection, map.toggle, compact);
				board.append(pov.element, map.element);
				if (!compact) board.append(map.roster);
				effect.cleanup(() => {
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
