// This file is checked and bundled outside the workspace, without vite/client or Node globals.

import BoyElement from "@moq/demo-boy/element";
import * as Boy from "@moq/demo-boy/embed";
import FleetElement from "@moq/demo-fleet/element";
import * as Fleet from "@moq/demo-fleet/embed";
import StageElement from "@moq/demo-stage/element";
import * as Stage from "@moq/demo-stage/embed";
import * as UI from "@moq/demo-ui";
import * as Control from "@moq/demo-ui/control";
import * as DOM from "@moq/demo-ui/dom";
import { EmbedElement } from "@moq/demo-ui/embed";
import * as Gamepad from "@moq/demo-ui/gamepad";
import * as Stats from "@moq/demo-ui/stats";
import * as Cat from "@moq/demo-voice/cat";
import VoiceElement from "@moq/demo-voice/element";
import * as Session from "@moq/demo-voice/embed";
import * as Lib from "@moq/demo-voice/lib";
import * as Moq from "@moq/net";

export const api = { Boy, Fleet, Stage, UI, Stats, Control, DOM, Gamepad, Cat, Session, Lib };

export function exercise() {
	const url = "https://relay.example.org/demo";
	const connection = new Moq.Connection({ url: new URL(url), enabled: false });
	const close = connection.close.bind(connection);
	const forbidden = () => {
		throw new Error("An element mutated the host's connection");
	};
	connection.close = connection.url.set = connection.enabled.set = forbidden;
	try {
		for (const Element of [BoyElement, FleetElement, StageElement, VoiceElement]) {
			const el = new Element();
			const own = el.connection;
			if (!(el instanceof EmbedElement && own instanceof Moq.Connection)) throw new Error("Duplicate UI or net module");
			el.connection = connection;
			if (own.closed.peek() !== null) throw new Error("Failed to close replaced own connection");
			el.compact = false;
			document.body.append(el);
			if (el.connection !== connection || own.enabled.peek()) throw new Error("Failed to borrow");
			const css = el.shadowRoot?.querySelector("style")?.textContent;
			if (!css?.includes("--_bg:") || css.includes("@import")) throw new Error("Unresolved stage CSS");
			el.remove();
			el.connection = undefined;
			const released = el.connection;
			if (released === connection || !(released instanceof Moq.Connection)) throw new Error("Failed to release");
			released.close();
		}
	} finally {
		close();
	}
}
