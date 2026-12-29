/** A second viewer for smoke.ts and latency.ts, reporting what the relay carries. */
import * as Moq from "@moq/net";
import { FleetController, type FleetStatus } from "../src/embed.ts";

export class Monitor {
	readonly controller: FleetController;
	/** Every snapshot since the last call to `clear`. */
	seen: FleetStatus[] = [];
	/** Each picture drawn: its broadcast timestamp in microseconds, and Date.now() when drawn. */
	readonly paints: [number, number][] = [];
	readonly #connection: Moq.Connection;
	readonly #effects = new Moq.Signals.Effect();

	constructor(url: string) {
		this.#connection = new Moq.Connection({ url: new URL(url), enabled: true });
		this.controller = new FleetController({ connection: this.#connection });
		this.#effects.run((effect) => {
			const status = effect.get(this.controller.status);
			if (status) this.seen.push(status);
		});
		this.#effects.run((effect) => {
			const timestamp = effect.get(this.controller.player.renderer.out.timestamp);
			if (timestamp) this.paints.push([timestamp.asMicros(), performance.timeOrigin + performance.now()]);
		});
	}

	/** Draw `agent`'s HD camera on a canvas in the page. */
	watch(agent: string): void {
		const canvas = document.createElement("canvas");
		document.body.replaceChildren(canvas);
		this.controller.setCanvas(canvas);
		this.controller.setFocused(agent);
	}

	close(): void {
		this.#effects.close();
		this.controller.close();
		this.#connection.close();
	}
}

declare global {
	interface Window {
		monitor: Monitor;
	}
}
