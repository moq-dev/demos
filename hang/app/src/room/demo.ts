import * as Clock from "@moq/clock";
import * as Moq from "@moq/net";
import { type Effect, type Getter, Signal } from "@moq/signals";
import type { WatchBroadcast } from "./watch";

/** What the demo's tile is called, as its broadcast names no user. */
export const NAME = "Big Buck Bunny (demo)";

/**
 * The demo's broadcast path, which is also its tile's ID. Every participant's path ends in `/camera` or
 * `/screen`, so no peer's tile can clash with it.
 */
export const PATH = Moq.Path.from("bbb.hang");

// A room lists its peers a moment after connecting, so wait before calling a visitor alone.
const SETTLE = Clock.Duration.millis(500);

/** Dial the public demo relay, which takes no token. */
export function dial(): Moq.Connection {
	// Unshared, so closing this handle ends its session.
	return new Moq.Connection({ url: new URL("https://cdn.kixel.ai/demo"), share: false });
}

/** A public stream someone alone in a room can add as a tile only they see. */
export class Demo {
	/** Whether the visitor asked for the tile. Nothing dials the demo's relay while false. */
	readonly enabled = new Signal(false);
	/** Whether the visitor is alone in a connected room. */
	readonly alone = new Signal(false);
	/** Whether to offer removing the tile because someone joined, until the visitor answers. */
	readonly crowded = new Signal(false);
	/** Why the tile has nothing to play, if so. */
	readonly problem = new Signal<string | undefined>(undefined);

	/** Follow who else is in the room behind `connection` until `effect` closes. */
	constructor(effect: Effect, connection: Pick<Moq.Connection, "status">, peers: Getter<{ readonly size: number }>) {
		const joined = effect.computed((effect) => effect.get(peers).size > 0);

		effect.run((effect) => {
			if (effect.get(connection.status) !== "connected" || effect.get(joined)) return;
			effect.timer(() => this.alone.set(true), SETTLE);
			effect.cleanup(() => this.alone.set(false));
		});

		effect.run((effect) => {
			if (effect.get(this.enabled) && effect.get(joined)) effect.set(this.crowded, true, false);
		});
	}

	/** Report why `source` has nothing to play over its own `connection` until `effect` closes. */
	watch(effect: Effect, connection: Pick<Moq.Connection, "error">, source: Pick<WatchBroadcast, "status">) {
		effect.run((effect) => {
			if (effect.get(connection.error)) effect.set(this.problem, "Couldn't reach the demo stream", undefined);
			else if (effect.get(source.status) === "offline")
				effect.set(this.problem, "The demo stream is offline", undefined);
		});
	}
}
