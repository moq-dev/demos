import * as Json from "@moq/json";
import * as Moq from "@moq/net";
import type { BorrowedConnection } from "@moq-demos/ui/embed";
import { AssetLoader } from "./assets.ts";
import { CameraController } from "./camera.ts";
import { StageRenderer } from "./renderer.ts";
import { decodeState, type Manifest, manifestSchema, type Status, statusSchema } from "./wire.ts";

export { AssetLoader, sha256, validateAsset } from "./assets.ts";
export { CameraController, compose, StageCamera, slerp } from "./camera.ts";
export { StageRenderer } from "./renderer.ts";
export type {
	AssetRef,
	Box,
	Camera,
	Control,
	Entity,
	Manifest,
	StateCamera,
	StateEntity,
	StateFrame,
	Status,
	Transform,
} from "./wire.ts";
export { controlSchema, decodeState, encodeState, manifestSchema, statusSchema } from "./wire.ts";

export const DEFAULT_BROADCAST = "stage/bay";

export interface StageOptions {
	broadcast?: string | Moq.Path.Valid;
	canvas?: HTMLCanvasElement;
}

/** Headless Stage viewer. It owns subscriptions and leaves the supplied connection untouched. */
export class Stage {
	readonly broadcast: Moq.Signals.Signal<Moq.Path.Valid>;
	readonly camera?: CameraController;
	readonly renderer?: StageRenderer;
	readonly stats = { stateBytes: 0, stateKbps: 0, assetBytes: 0, assetMegabytes: 0, equivalentVideoKbps: 0 };
	#effects = new Moq.Signals.Effect();
	#manifest?: Manifest;
	#status?: Status;
	#message = "Connecting…";
	#lastBytesAt = performance.now();
	#lastBytes = 0;
	#closed = false;

	constructor(connection: BorrowedConnection, options: StageOptions | string = {}) {
		const config = typeof options === "string" ? { broadcast: options } : options;
		this.broadcast = new Moq.Signals.Signal(Moq.Path.from(config.broadcast ?? DEFAULT_BROADCAST));
		if (config.canvas) {
			// The renderer is created after the manifest, since camera policy and lights belong to it.
			void this.#open(connection, config.canvas);
		} else {
			void this.#open(connection);
		}
	}

	get manifest(): Manifest | undefined {
		return this.#manifest;
	}
	get status(): Status | undefined {
		return this.#status;
	}
	get message(): string {
		return this.#message;
	}
	get ready(): boolean {
		return !!this.#manifest && !!this.camera?.ready;
	}

	async #open(connection: BorrowedConnection, canvas?: HTMLCanvasElement): Promise<void> {
		this.#effects.run((effect) => {
			const origin = effect.get(connection.origin);
			const connectionStatus = effect.get(connection.status);
			this.#message = connectionStatus === "connecting" ? "Connecting…" : "Relay offline";
			if (!origin || connectionStatus !== "connected") return;
			const name = effect.get(this.broadcast);
			const following = origin.follow(name);
			effect.cleanup(() => following.close());
			effect.run((session) => {
				const active = session.get(following.active);
				this.#message = "Producer offline";
				if (!active) return;
				const snapshots = new Json.Snapshot.Consumer({
					track: active.track("manifest"),
					schema: manifestSchema,
					priority: 10,
				});
				const statuses = new Json.Snapshot.Consumer({
					track: active.track("status"),
					schema: statusSchema,
					priority: 1,
				});
				const state = active.track("state").subscribe({
					ranges: [{ start: { live: { min: Moq.Clock.Duration.ZERO, max: Moq.Clock.Duration.secs(1) } }, priority: 5 }],
				});
				const clean = () => {
					snapshots.close();
					statuses.close();
					state.close();
				};
				session.cleanup(clean);
				session.spawn(async () => {
					try {
						const snapshot = await snapshots.latest();
						if (!snapshot || session.abort.aborted) {
							this.#message = "Manifest unavailable";
							return;
						}
						this.#manifest = snapshot.value;
						const controller = new CameraController(snapshot.value);
						(this as { camera?: CameraController }).camera = controller;
						const renderer = canvas ? new StageRenderer(snapshot.value, { canvas }) : undefined;
						(this as { renderer?: StageRenderer }).renderer = renderer;
						const assets = new AssetLoader(active, snapshot.value);
						for (const entity of snapshot.value.entities)
							if (entity.proxyBox && renderer) renderer.setProxy(entity.id, entity.proxyBox);
						// Coarse subscriptions are intentionally started first. Fine loads are best effort and
						// never remove a visible coarse asset when a slow link cannot finish.
						for (const id of Object.keys(snapshot.value.assets)) {
							void assets
								.load(id, "coarse")
								.then((loaded) => {
									this.stats.assetBytes += loaded.bytes.byteLength;
									this.stats.assetMegabytes = this.stats.assetBytes / 1e6;
									if (renderer) void renderer.setAsset(id, loaded, snapshot.value.assets[id].kind);
								})
								.catch(() => undefined);
						}
						this.#message = "Waiting for state…";
						await this.#readState(state, controller, renderer, session.abort);
					} catch (error) {
						if (!session.abort.aborted) this.#message = error instanceof Error ? error.message : "Invalid Stage";
					}
				});
				session.spawn(async () => {
					try {
						for (;;) {
							const snapshot = await statuses.next();
							if (!snapshot || session.abort.aborted) break;
							this.#status = snapshot.value;
							this.stats.equivalentVideoKbps = snapshot.value.equivalentVideoKbps;
						}
					} catch {
						if (!session.abort.aborted) this.#status = undefined;
					}
				});
			});
		});
	}

	async #readState(
		track: Moq.Track.Subscriber,
		controller: CameraController,
		renderer: StageRenderer | undefined,
		signal: AbortSignal,
	): Promise<void> {
		for (;;) {
			const group = await track.recvGroup();
			if (!group || signal.aborted) return;
			try {
				const frame = await group.readFrame();
				if (!frame) continue;
				const decoded = decodeState(frame.payload);
				this.stats.stateBytes += frame.payload.byteLength;
				const now = performance.now();
				if (now - this.#lastBytesAt >= 1000) {
					this.stats.stateKbps = ((this.stats.stateBytes - this.#lastBytes) * 8) / (now - this.#lastBytesAt);
					this.#lastBytesAt = now;
					this.#lastBytes = this.stats.stateBytes;
				}
				if (controller.apply(decoded, now)) {
					this.#message = "";
					renderer?.applyState(decoded, now);
				}
			} catch {
				// Malformed frames invalidate the current group. The next keyframe restores it.
				controller.invalidateGroup();
			} finally {
				group.close();
			}
		}
	}

	close(): void {
		if (this.#closed) return;
		this.#closed = true;
		this.#effects.close();
		this.renderer?.close();
	}
}

export default Stage;
