import { Duration, type Instant, now, wall } from "@moq/clock";
import type { BorrowedConnection } from "@moq/demo-ui/embed";
import * as Json from "@moq/json";
import * as Moq from "@moq/net";
import * as Watch from "@moq/watch";
import { FleetControl } from "./controls.ts";
import { decodeOverlay, MAX_OVERLAY, type Overlay } from "./overlay.ts";
import { decodeScan, MAX_SCAN, type Scan } from "./scan.ts";
import { type FleetStatus, FleetStatusSchema, hasLidar } from "./schemas.ts";

// Mirror the worker's single-component route check. Names are independent of kind.
function segment(name: string) {
	if (name === "." || name === ".." || name.includes("/") || name.length > 255) return false;
	try {
		return Moq.Path.parts(Moq.Path.from(name)).length === 1;
	} catch {
		return false;
	}
}

type RosterShape = { id: string; cameras: string[]; sensors?: string[] }[];

function matchesRoster(agents: FleetStatus["agents"], shape: RosterShape): boolean {
	if (agents.length !== shape.length) return false;
	for (let i = 0; i < agents.length; i++) {
		const agent = agents[i];
		const prev = shape[i];
		if (agent.id !== prev.id || agent.cameras.length !== prev.cameras.length) return false;
		for (let j = 0; j < agent.cameras.length; j++) {
			if (agent.cameras[j].id !== prev.cameras[j]) return false;
		}
		if (agent.sensors === undefined) {
			if (prev.sensors !== undefined) return false;
		} else {
			if (prev.sensors === undefined || agent.sensors.length !== prev.sensors.length) return false;
			for (let j = 0; j < agent.sensors.length; j++) {
				if (agent.sensors[j].id !== prev.sensors[j]) return false;
			}
		}
	}
	return true;
}

function createViewerStatus() {
	let validated: RosterShape | undefined;
	return FleetStatusSchema.refine(({ agents }) => {
		for (let i = 0; i < agents.length; i++) {
			const { lease } = agents[i];
			if ((lease.mode === "piloted") !== (lease.driver_id !== null)) return false;
		}
		if (validated && matchesRoster(agents, validated)) return true;
		const seenAgents = new Set<string>();
		for (let i = 0; i < agents.length; i++) {
			const { id, cameras, sensors } = agents[i];
			if (seenAgents.has(id) || !segment(id)) return false;
			seenAgents.add(id);
			if (sensors) {
				const seenTracks = new Set<string>();
				for (let j = 0; j < cameras.length; j++) {
					const cid = cameras[j].id;
					if (!segment(cid) || seenTracks.has(cid)) return false;
					seenTracks.add(cid);
				}
				for (let j = 0; j < sensors.length; j++) {
					const sid = sensors[j].id;
					if (!segment(sid) || seenTracks.has(sid)) return false;
					seenTracks.add(sid);
				}
			} else {
				for (let j = 0; j < cameras.length; j++) {
					if (!segment(cameras[j].id)) return false;
				}
			}
		}
		validated = agents.map(({ id, cameras, sensors }) => ({
			id,
			cameras: cameras.map((c) => c.id),
			sensors: sensors?.map((s) => s.id),
		}));
		return true;
	});
}

export const DEFAULT_STATUS = Moq.Path.from("fleet/status");
export const DEFAULT_VIEWER_PREFIX = Moq.Path.from("viewer/fleet");

export interface FleetControllerProps {
	connection: BorrowedConnection;
	status?: Moq.Path.Valid | Moq.Signals.Getter<Moq.Path.Valid>;
	viewerPrefix?: Moq.Path.Valid | Moq.Signals.Getter<Moq.Path.Valid>;
	canvas?: HTMLCanvasElement;
}
export class FleetController {
	readonly status = new Moq.Signals.Signal<FleetStatus | undefined>(undefined);
	readonly focused = new Moq.Signals.Signal<string | undefined>(undefined);
	readonly hovered = new Moq.Signals.Signal<string | undefined>(undefined);
	/** The agent on the stage: hovered unless piloting, else focused, else the first. */
	readonly displayed = new Moq.Signals.Signal<string | undefined>(undefined);
	readonly lidar = new Moq.Signals.Signal<string | undefined>(undefined);
	readonly projection = new Moq.Signals.Signal<string | undefined>(undefined);
	readonly radar = new Moq.Signals.Signal<string | undefined>(undefined);
	readonly overlay = new Moq.Signals.Signal<Overlay | undefined>(undefined);
	readonly scan = new Moq.Signals.Signal<Scan | undefined>(undefined);
	readonly visible = new Moq.Signals.Signal(true);
	#bytes = { lidar: 0, overlay: 0 };
	get lidarBytes() {
		return this.#bytes.lidar;
	}
	get overlayBytes() {
		return this.#bytes.overlay;
	}
	#projected?: string;
	#radar?: string;
	readonly #selected = new Moq.Signals.Signal<string | undefined>(undefined);
	/** Agent whose primary view is explicitly set to LiDAR, even while another vehicle is hovered. */
	readonly selectedLidar: Moq.Signals.Getter<string | undefined> = this.#selected;
	#staleVideo?: { arrival: unknown; painted?: Duration };
	readonly rendition = new Moq.Signals.Signal<"sd" | "hd">("sd");
	readonly message = new Moq.Signals.Signal("Connecting…");
	readonly player: Watch.Player;
	readonly control: Moq.Signals.Signal<FleetControl | undefined>;
	readonly #effects = new Moq.Signals.Effect();
	readonly #connection: BorrowedConnection;
	readonly #statusPath: Moq.Signals.Getter<Moq.Path.Valid>;
	readonly #viewerPrefix: Moq.Signals.Getter<Moq.Path.Valid>;
	readonly #videoPath = new Moq.Signals.Signal<Moq.Path.Valid>(Moq.Path.from("fleet/none/front.hang"));
	readonly #enabled = new Moq.Signals.Signal(false);
	readonly #fallback = new Moq.Signals.Signal(false);
	readonly #target = new Moq.Signals.Derived([this.rendition], (rendition) => ({ name: rendition }));
	readonly #canvas = new Moq.Signals.Signal<HTMLCanvasElement | undefined>(undefined);
	#controlAgent?: string;
	#controlKind?: string;

	constructor(props: FleetControllerProps) {
		this.#connection = props.connection;
		this.#statusPath =
			props.status && typeof props.status !== "string"
				? props.status
				: new Moq.Signals.Signal(props.status ?? DEFAULT_STATUS);
		this.#viewerPrefix =
			props.viewerPrefix && typeof props.viewerPrefix !== "string"
				? props.viewerPrefix
				: new Moq.Signals.Signal(props.viewerPrefix ?? DEFAULT_VIEWER_PREFIX);
		this.#canvas.set(props.canvas);
		this.control = new Moq.Signals.Signal<FleetControl | undefined>(undefined);
		this.player = new Watch.Player({
			origin: props.connection.origin,
			name: this.#videoPath,
			enabled: this.#enabled,
			delay: "instant",
			video: { target: this.#target, canvas: this.#canvas, visible: "always", backend: "2d" },
			audio: { muted: true },
		});
		this.#effects.cleanup(() => this.player.close());
		this.#effects.cleanup(() => this.control.peek()?.close());
		this.#effects.run((effect) => this.#runStatus(effect));
		// Keep HD demand on this exact broadcast while the player decodes SD.
		// Without it the worker would immediately report success and stop retrying HD.
		this.#effects.run((effect) => {
			if (!effect.get(this.#fallback)) return;
			const active = effect.get(this.player.broadcast.out.active);
			if (!active) return;
			const hd = active.track("hd").subscribe();
			effect.cleanup(() => hd.close());
		});
		this.#effects.run((effect) => this.#runControl(effect));
		this.#effects.run((effect) => this.#sensor(effect, "lidar", effect.get(this.lidar) ?? effect.get(this.projection)));
		this.#effects.run((effect) => this.#sensor(effect, "overlay", effect.get(this.radar)));
		const expire = <T>(signal: Moq.Signals.Signal<T | undefined>, ttl: Duration) => {
			let deadline: Instant | undefined;
			let armed = false;
			const check = () => {
				armed = false;
				if (signal.peek() === undefined || !deadline) return;
				const remaining = deadline.since(now());
				if (remaining.isZero()) {
					deadline = undefined;
					signal.set(undefined);
					return;
				}
				armed = true;
				this.#effects.timer(check, remaining);
			};
			this.#effects.cleanup(
				signal.subscribe((value) => {
					if (value === undefined) {
						deadline = undefined;
						return;
					}
					deadline = now().saturatingAdd(ttl);
					if (!armed) {
						armed = true;
						this.#effects.timer(check, ttl);
					}
				}),
			);
		};
		expire(this.scan, Duration.secs(1));
		expire(this.overlay, Duration.millis(300));
	}
	setCanvas(canvas: HTMLCanvasElement | undefined): void {
		this.#canvas.set(canvas);
	}
	focusCanvas(): void {
		this.#canvas.peek()?.focus();
	}
	setLayer(layer: "rgb" | "lidar" | "projection"): void {
		const id = this.displayed.peek() ?? this.focused.peek();
		this.#selected.set(layer === "lidar" ? id : undefined);
		this.#projected = layer === "projection" ? id : undefined;
		this.#display();
	}
	setRadar(enabled: boolean): void {
		this.#radar = enabled ? (this.displayed.peek() ?? this.focused.peek()) : undefined;
		this.#display();
	}
	setFocused(id: string | undefined): void {
		if (id !== this.focused.peek()) {
			if (id !== this.#selected.peek()) this.#selected.set(undefined);
			if (id !== this.#projected) this.#projected = undefined;
			if (id !== this.#radar) this.#radar = undefined;
		}
		this.focused.set(id);
		this.hovered.set(undefined);
		this.#display();
	}
	setHovered(id: string | undefined): void {
		this.hovered.set(id);
		this.#display();
	}
	quickSwitch(direction = 1): void {
		const agents = this.status.peek()?.agents ?? [];
		if (!agents.length) return;
		const current = agents.findIndex((agent) => agent.id === this.focused.peek());
		const index = Math.max(current, 0);
		this.setFocused(agents[(index + direction + agents.length) % agents.length]?.id);
	}
	respawn(): void {
		this.control.peek()?.respawn();
	}
	release(): void {
		this.control.peek()?.release();
	}
	/** How far the picture on screen trails the newest received video, in milliseconds. */
	videoLatency(): number | undefined {
		if (!this.#enabled.peek()) return undefined;
		const arrival = this.player.video.out.stats.peek()?.arrival;
		const painted = this.player.renderer.out.timestamp.peek();
		if (!arrival || painted === undefined) return undefined;
		if (this.#staleVideo) {
			if (
				arrival === this.#staleVideo.arrival ||
				(this.#staleVideo.painted !== undefined && painted.asMicros() === this.#staleVideo.painted.asMicros())
			)
				return undefined;
			this.#staleVideo = undefined;
		}
		return Math.max(0, arrival.timestamp.asMillis() - painted.asMillis() + wall().since(arrival.wall).asMillis());
	}
	close(): void {
		this.#effects.close();
	}
	/** Show the hovered agent, else the focused one, else the first. Nothing takes the picture from a pilot. */
	#display(): void {
		const agents = this.status.peek()?.agents ?? [];
		const focused = agents.find((agent) => agent.id === this.focused.peek());
		const piloting = focused && this.control.peek()?.viewer.peek() !== undefined;
		const hovered = piloting ? undefined : agents.find((agent) => agent.id === this.hovered.peek());
		const agent = hovered ?? focused ?? agents[0];
		this.displayed.set(agent?.id);
		const camera = agent?.cameras.at(0);
		const lidar = hasLidar(agent) && (!camera || this.#selected.peek() === agent?.id);
		this.lidar.set(lidar ? agent?.id : undefined);
		this.projection.set(
			!lidar && camera && camera.video_state !== "unavailable" && hasLidar(agent) && agent.id === this.#projected
				? agent.id
				: undefined,
		);
		this.radar.set(agent?.sensors?.some((s) => s.id === "overlay") && agent.id === this.#radar ? agent.id : undefined);
		const fallback = !lidar && agent === focused && camera?.video_state === "sd_fallback";
		this.#fallback.set(fallback);
		if (lidar || !camera) {
			this.#enabled.set(false);
			return;
		}
		this.rendition.set(agent === focused && !fallback ? "hd" : "sd");
		this.#videoPath.set(Moq.Path.from("fleet", agent.id, `${camera.id}.hang`));
		if (!this.#enabled.peek()) {
			const arrival = this.player.video.out.stats.peek()?.arrival;
			const painted = this.player.renderer.out.timestamp.peek();
			this.#staleVideo = arrival || painted !== undefined ? { arrival, painted } : undefined;
		}
		// Even an unavailable camera needs demand to renew or reopen its stream.
		this.#enabled.set(true);
	}
	/** Let the focused agent's lease decide whether this viewer drives or watches. */
	#updateLease(): void {
		const control = this.control.peek();
		const agent = this.status.peek()?.agents.find((agent) => agent.id === this.#controlAgent);
		if (!control || !agent) return;
		control.setSpectator(control.publisher.status(agent.lease.driver_id ?? undefined) === "spectator");
	}
	#runStatus(effect: Moq.Signals.Effect): void {
		const origin = effect.get(this.#connection.origin);
		const status = effect.get(this.#connection.status);
		this.message.set(status === "connected" ? "Waiting for fleet…" : "Connecting…");
		if (!origin || status !== "connected") return;
		const following = origin.follow(effect.get(this.#statusPath));
		effect.cleanup(() => following.close());
		effect.run((session) => {
			const active = session.get(following.active);
			if (!active) {
				this.message.set("Fleet offline");
				return;
			}
			const snapshots = new Json.Snapshot.Consumer({ track: active.track("status"), schema: createViewerStatus() });
			session.cleanup(() => {
				snapshots.close();
				this.status.set(undefined);
				this.hovered.set(undefined);
				this.#display();
			});
			session.spawn(async () => {
				try {
					for (;;) {
						const next = await snapshots.next();
						if (!next || session.abort.aborted) break;
						this.status.set(next.value);
						this.#updateLease();
						this.message.set(next.value.parked ? "Fleet paused" : `${next.value.agents.length} agents online`);
						this.#display();
					}
				} catch {
					if (!session.abort.aborted) {
						this.status.set(undefined);
						this.hovered.set(undefined);
						this.#display();
						this.message.set("Invalid fleet status");
					}
				}
			});
		});
	}
	#sensor(effect: Moq.Signals.Effect, name: "lidar" | "overlay", id: string | undefined): void {
		const origin = effect.get(this.#connection.origin);
		if (!origin || !id || !effect.get(this.visible)) return;
		const following = origin.follow(Moq.Path.from("fleet", id, "sensors"));
		effect.cleanup(() => following.close());
		effect.run((session) => {
			const active = session.get(following.active);
			if (!active) return;
			const sub = active.track(name).subscribe();
			const limit = name === "lidar" ? MAX_SCAN : MAX_OVERLAY;
			let newest = -1n;
			let group: Moq.Group.Consumer | undefined;
			session.cleanup(() => {
				group?.close();
				sub.close();
				if (name === "lidar") this.scan.set(undefined);
				else this.overlay.set(undefined);
				this.#bytes[name] = 0;
			});
			session.spawn(async () => {
				while (!session.abort.aborted) {
					group = await sub.recvGroup().catch(() => undefined);
					if (!group) break;
					try {
						if (group.start <= newest) continue;
						// Pre-inflation capping for `Compression::Deflate` tracks awaits moq-dev/moq#15256.
						const frame = await group.nextFrame();
						if (!frame || frame.size > limit) continue;
						const bytes = await frame.readAll();
						if (session.abort.aborted) break;
						if (name === "lidar") {
							const scan = decodeScan(bytes);
							if (!scan || scan.timestamp !== group.start) continue;
							this.scan.set(scan);
						} else {
							const overlay = decodeOverlay(bytes, id);
							if (!overlay || BigInt(overlay.timestamp_us) !== group.start) continue;
							this.overlay.set(overlay);
						}
						this.#bytes[name] += frame.size;
						newest = group.start;
					} catch {
						// Live groups can expire while a newer sweep arrives.
					} finally {
						group.close();
					}
				}
			});
		});
	}
	#runControl(effect: Moq.Signals.Effect): void {
		const status = effect.get(this.status);
		const focused = effect.get(this.focused);
		const agent = status?.agents.find((candidate) => candidate.id === focused);
		if (!agent) {
			this.control.peek()?.close();
			this.#controlAgent = undefined;
			this.control.set(undefined);
			return;
		}
		const current = this.control.peek();
		if (current && this.#controlAgent === agent.id && this.#controlKind === agent.kind) return;
		if (current) {
			current.close();
			this.control.set(undefined);
		}
		const origin = effect.get(this.#connection.origin);
		if (!origin) return;
		const control = new FleetControl({
			origin: this.#connection.origin,
			viewerPrefix: new Moq.Signals.Derived([this.#viewerPrefix], (prefix) => Moq.Path.from(prefix, agent.id)),
			kind: new Moq.Signals.Signal(agent.kind),
		});
		this.#controlAgent = agent.id;
		this.#controlKind = agent.kind;
		this.control.set(control);
		this.#updateLease();
	}
}
