import * as Json from "@moq/json";
import * as Moq from "@moq/net";
import type { BorrowedConnection } from "@moq-demos/ui/embed";
import { Camera } from "./camera.ts";
import { Tiles } from "./tiles.ts";
import { manifestSchema } from "./wire.ts";

export { Renderer, SHADING } from "./renderer.ts";
export type { DrawTile, Stats } from "./tiles.ts";
export type { Frame, Lod, Manifest, Tile } from "./wire.ts";
export { Camera };

export const DEFAULT_BROADCAST = "pointcloud/warehouse";

/** Headless viewer. The caller owns the connection and drives update() at display cadence. */
export class PointCloud {
	readonly broadcast: Moq.Signals.Signal<Moq.Path.Valid>;
	#effects = new Moq.Signals.Effect();
	#scene?: { camera: Camera; tiles: Tiles };
	#message = "Connecting…";
	#last?: number;

	constructor(connection: BorrowedConnection, broadcast = DEFAULT_BROADCAST) {
		this.broadcast = new Moq.Signals.Signal(Moq.Path.from(broadcast));
		// A publisher restart replaces every subscription, but the same world keeps its pose.
		let camera: Camera | undefined;
		let path: Moq.Path.Valid | undefined;
		this.#effects.run((effect) => {
			const origin = effect.get(connection.origin);
			const status = effect.get(connection.status);
			this.#message = status === "connecting" ? "Connecting…" : "Relay offline";
			if (!origin || status !== "connected") return;
			const name = effect.get(this.broadcast);
			const following = origin.follow(name);
			effect.cleanup(() => following.close());
			effect.run((session) => {
				const active = session.get(following.active);
				this.#message = "Producer offline";
				if (!active) return;
				this.#message = "Reading manifest…";
				const snapshots = new Json.Snapshot.Consumer({ track: active.track("manifest"), schema: manifestSchema });
				session.cleanup(() => {
					snapshots.close();
					this.#scene?.tiles.close();
					this.#scene = undefined;
				});
				session.spawn(async () => {
					try {
						// The manifest is immutable for the lifetime of this publisher.
						const snapshot = await snapshots.latest();
						if (session.abort.aborted) return;
						if (!snapshot) {
							this.#message = "Manifest unavailable";
							return;
						}
						if (path !== name || !camera?.covers(snapshot.value.bounds)) {
							path = name;
							camera = new Camera(snapshot.value.bounds);
						}
						this.#scene = { camera, tiles: new Tiles(active, snapshot.value) };
					} catch {
						if (!session.abort.aborted) this.#message = "Invalid manifest";
					} finally {
						snapshots.close();
					}
				});
			});
		});
	}

	get scene() {
		return this.#scene;
	}

	/** Empty once a live frame is available. */
	get message() {
		if (!this.#scene) return this.#message;
		const { active } = this.#scene.tiles;
		for (const pull of active.values()) if (pull.frame) return "";
		return active.size ? "Waiting for live points…" : "Scene out of view";
	}

	/** Advance the camera and reconcile subscriptions at a monotonic time in milliseconds. */
	update(aspect: number, now: number) {
		const seconds = Math.min(0.1, (now - (this.#last ?? now)) / 1000);
		this.#last = now;
		if (!this.#scene) return;
		const { camera, tiles } = this.#scene;
		camera.update(aspect, seconds);
		tiles.update(camera, now);
	}

	close() {
		this.#effects.close();
	}
}
