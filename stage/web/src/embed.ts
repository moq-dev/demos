import * as Json from "@moq/json";
import * as Moq from "@moq/net";
import type { BorrowedConnection } from "@moq-demos/ui/embed";
import { AssetLoader, cacheKey } from "./assets.ts";
import { CameraController } from "./camera.ts";
import { StageRenderer } from "./renderer.ts";
import { Teleop } from "./teleop.ts";
import { nowMs } from "./time.ts";
import { openFeed, VideoTextures } from "./video.ts";
import { decodeState, type Manifest, manifestSchema, type Status, statusSchema } from "./wire.ts";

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
				let currentGroup: bigint | undefined;
				const videos =
					options.canvas && new VideoTextures((entry) => openFeed(connection.origin, entry), options.canvas);
				this.#videos = videos;
				const assetCache = new Map<string, Uint8Array>();
				const initial = Promise.withResolvers<void>();
				let manifestChanged = Promise.withResolvers<void>();
				let manifestEnded = false;
				session.cleanup(() => {
					manifestEnded = true;
					initial.resolve();
					manifestChanged.resolve();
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
							if (session.abort.aborted) return;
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
							this.#renderer?.close(false);
							const camera = new CameraController(manifest);
							if (previous) camera.adoptInteraction(previous);
							this.#camera = camera;
							this.teleop.scene(camera);
							currentGroup = undefined;
							const wanted = new Set<string>();
							for (const asset of Object.values(manifest.assets)) {
								for (const ref of Object.values(asset.lods)) if (ref) wanted.add(cacheKey(asset.kind, ref));
							}
							for (const key of assetCache.keys()) if (!wanted.has(key)) assetCache.delete(key);
							manifestChanged.resolve();
							manifestChanged = Promise.withResolvers<void>();
							initial.resolve();
							this.#message = "Waiting for keyframe…";
							this.#assetWarning = "";
							const renderer = options.canvas ? new StageRenderer(camera, options.canvas) : undefined;
							if (renderer) renderer.videos = videos;
							this.#renderer = renderer;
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
							this.#message = "Invalid or unavailable manifest";
							state.close();
						}
					} finally {
						manifestEnded = true;
						manifestChanged.resolve();
						manifests.close();
						initial.resolve();
					}
				});
				session.spawn(async () => {
					await initial.promise;
					if (session.abort.aborted) return;
					let buffered: { revision: number; group: bigint; payloads: Uint8Array[] } | undefined;
					let nextGroup = state.nextGroup();
					const applyBuffered = () => {
						const pending = buffered;
						const camera = this.#camera;
						if (!pending || camera?.manifest.revision !== pending.revision) return false;
						try {
							for (const [frameIndex, payload] of pending.payloads.entries()) {
								const decoded = decodeState(payload, camera.manifest);
								if (decoded.keyframe !== (frameIndex === 0) || !camera.apply(decoded))
									throw new Error("Missing matching keyframe");
							}
							currentGroup = pending.group;
							this.#message = "";
						} catch {
							camera.invalidateGroup();
							currentGroup = undefined;
							this.#message = "Waiting for keyframe…";
						} finally {
							buffered = undefined;
						}
						return true;
					};
					try {
						for (;;) {
							if (buffered) {
								const camera = this.#camera;
								if (camera?.manifest.revision === buffered.revision) applyBuffered();
								else if (manifestEnded || (camera && camera.manifest.revision > buffered.revision))
									buffered = undefined;
							}
							if (session.abort.aborted) return;
							const result = manifestEnded
								? { kind: "group" as const, group: await nextGroup }
								: await Promise.race([
										nextGroup.then((group) => ({ kind: "group" as const, group })),
										manifestChanged.promise.then(() => ({ kind: "manifest" as const })),
									]);
							if (result.kind === "manifest") continue;
							nextGroup = state.nextGroup();
							const group = result.group;
							if (!group) break;
							let index = 0;
							let pendingForGroup: { revision: number; group: bigint; payloads: Uint8Array[] } | undefined;
							let pendingFrame = group.readFrame();
							try {
								for (;;) {
									const result = manifestEnded
										? { kind: "frame" as const, frame: await pendingFrame }
										: await Promise.race([
												pendingFrame.then((frame) => ({ kind: "frame" as const, frame })),
												manifestChanged.promise.then(() => ({ kind: "manifest" as const })),
											]);
									if (result.kind === "manifest") {
										if (pendingForGroup) {
											const camera = this.#camera;
											if (camera?.manifest.revision === pendingForGroup.revision) {
												buffered = pendingForGroup;
												applyBuffered();
												pendingForGroup = undefined;
											} else if (camera && camera.manifest.revision > pendingForGroup.revision) {
												pendingForGroup = undefined;
											}
										}
										continue;
									}
									const frame = result.frame;
									if (session.abort.aborted) return;
									if (!frame) break;
									pendingFrame = group.readFrame();
									this.stats.stateBytes += frame.payload.byteLength;
									this.sample();
									if (pendingForGroup) {
										pendingForGroup.payloads.push(frame.payload);
										index++;
										continue;
									}
									const camera = this.#camera;
									let header: ReturnType<typeof decodeState> | undefined;
									try {
										header = decodeState(frame.payload);
									} catch {
										this.#camera?.invalidateGroup();
										currentGroup = undefined;
										this.#message = "Waiting for keyframe…";
										index++;
										continue;
									}
									if (camera && header.manifestRevision < camera.manifest.revision) {
										index++;
										continue;
									}
									if (
										index === 0 &&
										header.keyframe &&
										(!camera || header.manifestRevision !== camera.manifest.revision)
									) {
										if (!camera || header.manifestRevision > camera.manifest.revision) {
											camera?.invalidateGroup();
											currentGroup = undefined;
											this.#message = "Waiting for keyframe…";
											pendingForGroup = {
												revision: header.manifestRevision,
												group: group.start,
												payloads: [frame.payload],
											};
											index++;
											continue;
										}
									}
									if (camera && (index === 0 || currentGroup === group.start)) {
										try {
											const decoded = decodeState(frame.payload, camera.manifest);
											if (decoded.keyframe !== (index === 0) || !camera.apply(decoded))
												throw new Error("Missing matching keyframe");
											currentGroup = group.start;
											this.#message = "";
										} catch {
											camera.invalidateGroup();
											currentGroup = undefined;
											this.#message = "Waiting for keyframe…";
										}
									}
									index++;
								}
							} catch {
								this.#camera?.invalidateGroup();
								currentGroup = undefined;
								this.#message = "Waiting for keyframe…";
							} finally {
								group.close();
							}
							if (pendingForGroup && (!buffered || pendingForGroup.revision >= buffered.revision))
								buffered = pendingForGroup;
						}
					} catch (error) {
						if (!session.abort.aborted) console.warn("Stage state unavailable", error);
					} finally {
						if (!session.abort.aborted) {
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
