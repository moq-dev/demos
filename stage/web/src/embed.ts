import type { BorrowedConnection } from "@moq/demo-ui/embed";
import * as Json from "@moq/json";
import * as Moq from "@moq/net";
import { AssetLoader, cacheKey } from "./assets.ts";
import { CameraController } from "./camera.ts";
import { StageRenderer } from "./renderer.ts";
import { Teleop } from "./teleop.ts";
import { nowMs } from "./time.ts";
import { openFeed, VideoTextures } from "./video.ts";
import { decodeState, decodeStateHeader, type Manifest, manifestSchema, type Status, statusSchema } from "./wire.ts";

export { AssetLoader, sha256, validateAsset } from "./assets.ts";
export { CameraController, compose, slerp } from "./camera.ts";
export { StageRenderer } from "./renderer.ts";
export { type Phase, type Robot, Teleop } from "./teleop.ts";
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

/** Stage owns its subscriptions and GPU resources. The host owns its connection. */
export class Stage {
	readonly broadcast: Moq.Signals.Signal<Moq.Path.Valid>;
	readonly stats = { stateBytes: 0, stateKbps: 0, mediaKbps: 0, assetBytes: 0 };
	/** Robot selection and its lease. Commands nothing until claimed. */
	readonly teleop: Teleop;
	readonly #effects = new Moq.Signals.Effect();
	#camera?: CameraController;
	#renderer?: StageRenderer;
	#status?: Status;
	#message = "Connecting…";
	#assetWarning = "";
	#since = nowMs();
	#lastBytes = 0;
	#videos?: VideoTextures;
	#lastMediaBytes = 0;

	constructor(connection: BorrowedConnection, options: StageOptions = {}) {
		this.broadcast = new Moq.Signals.Signal(Moq.Path.from(options.broadcast ?? DEFAULT_BROADCAST));
		this.teleop = new Teleop({ origin: connection.origin, broadcast: this.broadcast });
		this.#effects.run((effect) => {
			const origin = effect.get(connection.origin);
			const status = effect.get(connection.status);
			this.#message = status === "connecting" ? "Connecting…" : "Relay offline";
			if (!origin || status !== "connected") return;
			const following = origin.follow(effect.get(this.broadcast));
			effect.cleanup(() => following.close());
			effect.run((session) => {
				const active = session.get(following.active);
				this.#message = "Producer offline";
				if (!active) return;
				this.#message = "Waiting for manifest…";
				const manifests = new Json.Snapshot.Consumer({
					track: active.track("manifest"),
					schema: manifestSchema,
					priority: 3,
				});
				const statuses = new Json.Snapshot.Consumer({
					track: active.track("status"),
					schema: statusSchema,
					priority: 2,
				});
				const state = active
					.track("state")
					.subscribe({
						ranges: [
							{ start: { live: { min: Moq.Clock.Duration.ZERO, max: Moq.Clock.Duration.secs(1) } }, priority: 3 },
						],
					})
					.ordered();
				let loader: AssetLoader | undefined;
				// Only the current group may wait for its manifest. Both readers run their
				// transitions synchronously, so neither can miss the other's revision change.
				let pending: { revision: number; payloads: Uint8Array[]; bytes: number } | undefined;
				let reading: Moq.Group.Consumer | undefined;
				const invalidate = () => {
					pending = undefined;
					this.#camera?.invalidateGroup();
					this.#message = "Waiting for keyframe…";
				};
				const apply = (camera: CameraController, payload: Uint8Array, first: boolean) => {
					const frame = decodeState(payload, camera.manifest);
					if (frame.keyframe !== first || !camera.apply(frame)) throw new Error("Missing matching keyframe");
					this.#message = "";
				};
				const install = (camera: CameraController) => {
					this.#camera = camera;
					this.teleop.scene(camera);
					this.#message = "Waiting for keyframe…";
					if (!pending || pending.revision > camera.manifest.revision) return;
					const group = pending;
					pending = undefined;
					if (group.revision !== camera.manifest.revision) return;
					try {
						for (const [i, payload] of group.payloads.entries()) apply(camera, payload, i === 0);
					} catch {
						invalidate();
					}
				};
				const videos =
					options.canvas && new VideoTextures((entry) => openFeed(connection.origin, entry), options.canvas);
				this.#videos = videos;
				const assetCache = new Map<string, Uint8Array>();
				const initial = Promise.withResolvers<void>();
				let manifestFailed = false;
				let manifestEnded = false;
				session.cleanup(() => {
					manifestEnded = true;
					initial.resolve();
					pending = undefined;
					reading?.close();
					state.close();
					statuses.close();
					manifests.close();
					loader?.close();
					assetCache.clear();
					this.#renderer?.close(false);
					this.#renderer = undefined;
					videos?.close();
					this.#videos = undefined;
					this.#camera = undefined;
					this.teleop.scene(undefined);
					this.#assetWarning = "";
					this.#status = undefined;
					this.stats.stateBytes =
						this.stats.stateKbps =
						this.stats.mediaKbps =
						this.stats.assetBytes =
						this.#lastBytes =
						this.#lastMediaBytes =
							0;
					this.#since = nowMs();
				});
				session.spawn(async () => {
					try {
						for await (const snapshot of statuses) {
							if (session.abort.aborted || manifestFailed) return;
							this.#status = snapshot.value;
							this.teleop.status(snapshot.value);
						}
					} catch {
						if (!session.abort.aborted) {
							this.#status = undefined;
							this.teleop.status(undefined);
						}
					} finally {
						statuses.close();
					}
				});
				session.spawn(async () => {
					let manifestRevision = 0;
					try {
						for await (const { value: manifest } of manifests) {
							if (session.abort.aborted) return;
							if (manifest.revision <= manifestRevision) continue;
							manifestRevision = manifest.revision;
							const previous = this.#camera;
							loader?.close();
							const camera = new CameraController(manifest);
							if (previous) camera.adoptInteraction(previous);
							install(camera);
							const wanted = new Set<string>();
							for (const asset of Object.values(manifest.assets)) {
								for (const ref of Object.values(asset.lods)) if (ref) wanted.add(cacheKey(asset.kind, ref));
							}
							for (const key of assetCache.keys()) if (!wanted.has(key)) assetCache.delete(key);
							initial.resolve();
							this.#assetWarning = "";
							if (this.#renderer) this.#renderer.setScene(camera);
							else if (options.canvas) {
								this.#renderer = new StageRenderer(camera, options.canvas);
								this.#renderer.videos = videos;
							}
							const renderer = this.#renderer;
							const assets = new AssetLoader(
								active,
								manifest,
								(n) => {
									this.stats.assetBytes += n;
								},
								assetCache,
							);
							loader = assets;
							session.spawn(() =>
								assets.stream(
									async (id, loaded) => {
										await renderer?.setAsset(id, loaded);
									},
									(id, error) => {
										console.warn("Stage asset unavailable", id, error);
										this.#assetWarning =
											manifest.assets[id].kind === "spz"
												? "Splats unavailable · mesh view"
												: "Some geometry unavailable";
									},
								),
							);
						}
					} catch (error) {
						if (!session.abort.aborted) {
							console.warn("Stage manifest unavailable", error);
							manifestFailed = true;
							this.#message = "Invalid or unavailable manifest";
							this.#camera?.invalidateGroup();
							this.#status = undefined;
							this.teleop.status(undefined);
							statuses.close();
							reading?.close();
							state.close();
							loader?.close();
							videos?.close();
							this.#renderer?.close(false);
							this.#renderer = undefined;
						}
					} finally {
						manifestEnded = true;
						pending = undefined;
						manifests.close();
						initial.resolve();
					}
				});
				session.spawn(async () => {
					await initial.promise;
					if (session.abort.aborted) return;
					try {
						while (!session.abort.aborted && !manifestFailed) {
							const group = await state.nextGroup();
							if (!group) break;
							reading = group;
							let first = true;
							try {
								for (;;) {
									if (session.abort.aborted || manifestFailed) return;
									const frame = await group.readFrame();
									if (session.abort.aborted || manifestFailed) return;
									if (!frame) break;
									const { payload } = frame;
									this.stats.stateBytes += payload.byteLength;
									this.sample();
									const camera = this.#camera;
									if (!camera) break;
									if (first) {
										pending = undefined;
										const header = decodeStateHeader(payload);
										if (header.manifestRevision < camera.manifest.revision) break;
										if (!header.keyframe) throw new Error("Missing keyframe");
										if (header.manifestRevision > camera.manifest.revision) {
											invalidate();
											if (manifestEnded) break;
											pending = { revision: header.manifestRevision, payloads: [], bytes: 0 };
										}
									}
									if (pending) {
										// Allow a second at 120 Hz or 30 full 4096-entity poses.
										pending.bytes += payload.byteLength;
										if (pending.payloads.length >= 120 || pending.bytes > 4 * 1024 * 1024) {
											invalidate();
											break;
										}
										// A subarray could otherwise pin a much larger transport buffer.
										pending.payloads.push(new Uint8Array(payload));
									} else if (first || camera.ready) apply(camera, payload, first);
									else break;
									first = false;
								}
							} catch {
								if (!session.abort.aborted && !manifestFailed) invalidate();
							} finally {
								group.close();
								reading = undefined;
							}
						}
					} catch (error) {
						if (!session.abort.aborted) console.warn("Stage state unavailable", error);
					} finally {
						pending = undefined;
						if (!session.abort.aborted && !manifestFailed) {
							this.#camera?.invalidateGroup();
							if (this.#camera) this.#message = "State offline";
						}
						state.close();
					}
				});
			});
		});
	}
	get manifest(): Manifest | undefined {
		return this.#camera?.manifest;
	}
	get camera() {
		return this.#camera;
	}
	get renderer() {
		return this.#renderer;
	}
	get status() {
		return this.#status;
	}
	get ready() {
		return !!this.#camera?.ready;
	}
	get message() {
		return this.#renderer?.warning || this.#message || this.#assetWarning || this.#videos?.warning || "";
	}
	sample(now = nowMs()) {
		const elapsed = now - this.#since;
		if (elapsed >= 1000) {
			this.stats.stateKbps = (8 * (this.stats.stateBytes - this.#lastBytes)) / elapsed;
			this.#lastBytes = this.stats.stateBytes;
			const mediaBytes = this.#videos?.bytes ?? 0;
			this.stats.mediaKbps = (8 * (mediaBytes - this.#lastMediaBytes)) / elapsed;
			this.#lastMediaBytes = mediaBytes;
			this.#since = now;
		}
		return this.stats;
	}
	close() {
		this.teleop.close();
		this.#renderer?.close();
		this.#effects.close();
	}
}
export default Stage;
