/** `<moq-fleet>` embeddable fleet monitor and teleoperation stage. */

import { Attr, EMBED_ATTRIBUTES, EmbedElement } from "@moq/demo-ui/embed";
import * as Moq from "@moq/net";
import { FleetController } from "./fleet.ts";
import css from "./style.css?inline";
import { CompactSwitcher, MapView, PovView } from "./views.ts";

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
			play: ({ root, connection }) => {
				const board = document.createElement("div");
				board.className = "board";
				root.append(board);
				const controller = new FleetController({
					connection,
					status: this.values.status,
					viewerPrefix: this.values["viewer-prefix"],
				});
				const pov = new PovView(controller, connection);
				board.append(pov.element);
				const map = new MapView(controller, (id) => {
					controller.setFocused(id);
					controller.focusCanvas();
				});
				board.prepend(map.element);
				const switcher = new CompactSwitcher(controller);
				board.append(switcher.element);
				const notice = document.createElement("p");
				notice.className = "notice";
				root.append(notice);
				const effect = new Moq.Signals.Effect();
				effect.run((inner) => {
					notice.textContent = inner.get(controller.message);
				});
				effect.cleanup(() => {
					(map.element as HTMLElement & { dispose?: () => void }).dispose?.();
					(pov.element as HTMLElement & { dispose?: () => void }).dispose?.();
					controller.close();
					board.remove();
					notice.remove();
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
