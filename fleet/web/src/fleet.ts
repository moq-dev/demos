import * as Json from "@moq/json";
import * as Moq from "@moq/net";
import * as Watch from "@moq/watch";
import type { BorrowedConnection } from "@moq-demos/ui/embed";
import { FleetControl } from "./controls.ts";
import { type FleetAgent, type FleetStatus, FleetStatusSchema } from "./schemas.ts";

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
	readonly rendition = new Moq.Signals.Signal<"sd" | "hd">("sd");
	readonly message = new Moq.Signals.Signal("Connecting…");
	readonly player: Watch.Player;
	readonly control: Moq.Signals.Signal<FleetControl | undefined>;
	readonly #effects = new Moq.Signals.Effect();
	readonly #connection: BorrowedConnection;
	readonly #statusPath: Moq.Signals.Getter<Moq.Path.Valid>;
	readonly #viewerPrefix: Moq.Signals.Getter<Moq.Path.Valid>;
	readonly #videoPath = new Moq.Signals.Signal<Moq.Path.Valid>(Moq.Path.from("fleet/none/front.hang"));
	readonly #enabled = new Moq.Signals.Signal(true);
	readonly #target = new Moq.Signals.Derived([this.rendition], (rendition) => ({ name: rendition }));
	readonly #canvas = new Moq.Signals.Signal<HTMLCanvasElement | undefined>(undefined);
	#activeAgent?: FleetAgent;
	#controlAgent?: string;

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
		this.#effects.run((effect) => this.#runVideo(effect));
		this.#effects.run((effect) => this.#runControl(effect));
	}
	setCanvas(canvas: HTMLCanvasElement | undefined): void {
		this.#canvas.set(canvas);
	}
	focusCanvas(): void {
		this.#canvas.peek()?.focus();
	}
	setFocused(id: string | undefined): void {
		this.focused.set(id);
		this.#activeAgent = this.status.peek()?.agents.find((agent) => agent.id === id);
		this.#setVideo(this.#activeAgent, "hd");
	}
	setHovered(id: string | undefined): void {
		this.hovered.set(id);
		if (!this.focused.peek()) {
			this.#activeAgent = this.status.peek()?.agents.find((agent) => agent.id === id);
			this.#setVideo(this.#activeAgent, "sd");
		}
	}
	quickSwitch(direction = 1): void {
		const agents = this.status.peek()?.agents ?? [];
		if (!agents.length) return;
		const current = agents.findIndex((agent) => agent.id === this.focused.peek());
		const index = Math.max(current, 0);
		this.setFocused(agents[(index + direction + agents.length) % agents.length]?.id);
	}
	estop(active: boolean): void {
		this.control.peek()?.estop(active);
	}
	respawn(): void {
		this.control.peek()?.respawn();
	}
	release(): void {
		this.control.peek()?.release();
	}
	close(): void {
		this.#effects.close();
		this.control.peek()?.close();
	}
	#setVideo(agent: FleetAgent | undefined, rendition: "sd" | "hd"): void {
		const camera = agent?.cameras[0];
		if (!agent || !camera) {
			this.#enabled.set(false);
			return;
		}
		this.rendition.set(rendition);
		this.#videoPath.set(Moq.Path.from("fleet", agent.id, `${camera.id}.hang`));
		this.#enabled.set(camera.video_state !== "unavailable");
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
			const snapshots = new Json.Snapshot.Consumer({ track: active.track("status"), schema: FleetStatusSchema });
			session.cleanup(() => snapshots.close());
			session.spawn(async () => {
				try {
					for (;;) {
						const next = await snapshots.next();
						if (!next) break;
						this.status.set(next.value);
						this.control
							.peek()
							?.setSpectator(
								next.value.agents.find((a) => a.id === this.focused.peek())?.lease.driver_id !== undefined &&
									next.value.agents.find((a) => a.id === this.focused.peek())?.lease.driver_id !==
										this.control.peek()?.viewer.peek(),
							);
						this.message.set(next.value.parked ? "Fleet paused" : `${next.value.agents.length} agents online`);
						const target =
							next.value.agents.find((a) => a.id === this.focused.peek()) ??
							next.value.agents.find((a) => a.id === this.hovered.peek()) ??
							next.value.agents[0];
						if (target) this.#setVideo(target, this.focused.peek() ? "hd" : "sd");
					}
				} catch {
					if (!session.abort.aborted) this.message.set("Invalid fleet status");
				}
			});
		});
	}
	#runVideo(effect: Moq.Signals.Effect): void {
		effect.get(this.rendition);
		effect.get(this.#videoPath);
		effect.get(this.#enabled);
	}
	#runControl(effect: Moq.Signals.Effect): void {
		const status = effect.get(this.status);
		const focused = effect.get(this.focused);
		const agent = status?.agents.find((candidate) => candidate.id === focused);
		if (!agent) {
			effect.get(this.control)?.close();
			this.#controlAgent = undefined;
			this.control.set(undefined);
			return;
		}
		const current = effect.get(this.control);
		if (current && this.#controlAgent === agent.id) return;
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
		this.control.set(control);
	}
}
