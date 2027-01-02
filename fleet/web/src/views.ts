import { Duration } from "@moq/clock";
import { create } from "@moq/demo-ui/dom";
import type { BorrowedConnection } from "@moq/demo-ui/embed";
import { connectedGamepads, pollGamepads } from "@moq/demo-ui/gamepad";
import { NetworkStatsHud } from "@moq/demo-ui/stats";
import * as Moq from "@moq/net";
import { drivingKeys } from "./controls.ts";
import type { FleetController } from "./fleet.ts";
import { Hints } from "./hints.ts";
import { icon } from "./icons.ts";
import { layers } from "./layers.ts";
import { displayedLease, measurement, pilotTag, update, video } from "./presence.ts";
import { type AgentKind, type FleetAgent, leaseState } from "./schemas.ts";
import { type TouchControl, TouchControls } from "./touch.ts";

const millis = (value: number | undefined) => (value === undefined ? "—" : `${value.toFixed(0)} ms`);

const labels = { car: "Delivery truck", robot: "Warehouse AMR", drone: "Quadcopter" };

export class PovView {
	readonly element: HTMLElement;
	constructor(
		effect: Moq.Signals.Effect,
		controller: FleetController,
		connection: BorrowedConnection,
		toggle: HTMLButtonElement,
		compact: boolean,
	) {
		this.element = create("section", { className: "fleet-pov" });
		const canvas = create("canvas", {
			width: 1280,
			height: 720,
			tabIndex: 0,
			attributes: { "aria-label": "Fleet camera" },
		});
		const hudOpen = new Moq.Signals.Signal(false);
		const track = layers(effect, controller, canvas, compact, hudOpen);
		this.element.append(track.stage);
		controller.setCanvas(canvas);
		const id = create("bdi");
		const identity = create("strong", { className: "identity" });
		const label = create("span", { className: "vehicle" });
		const statusPill = create("span", { className: "status" });
		const warning = create("span", { className: "warning" });
		const header = create("div", { className: "identity-line" }, identity, label, statusPill, warning);
		const quality = create("span", { className: "rendition" });
		const speed = create("span", { className: "speed" });
		const altitudeText = document.createTextNode("");
		const altitude = create("span", { className: "altitude" }, icon("altitude"));
		altitude.append(altitudeText);
		const latencyChip = create("span", { className: "latency" });
		const telemetry = create(
			"div",
			{ className: "telemetry" },
			speed,
			altitude,
			create("span", {}, icon("signal"), quality),
			latencyChip,
		);
		const hud = create("div", { className: "fleet-hud" }, header, telemetry);
		const jump = create("button", { type: "button", className: "jump" });
		const tag = create("strong");
		const banner = create("div", { className: "spectating" }, icon("pilot"), tag, jump);
		const hints = new Hints();
		const freeAgent = () => {
			const agents = controller.status.peek()?.agents ?? [];
			const current = agents.find((agent) => agent.id === controller.displayed.peek());
			return agents.find(
				(agent) =>
					agent.kind === current?.kind &&
					agent.id !== current.id &&
					leaseState(agent) === "autonomous" &&
					video(agent) !== "unavailable",
			);
		};
		jump.onclick = () => {
			const free = freeAgent();
			if (!free) return;
			controller.setFocused(free.id);
			controller.focusCanvas();
		};
		/** An agent in LiDAR mode or without cameras is visible only through its own live scan, even while another is previewed. */
		const unseen = (agent: FleetAgent, lidarSelected?: string, ready?: string) =>
			lidarSelected === agent.id || !agent.cameras.length ? ready !== agent.id : video(agent) === "unavailable";
		/** Nobody drives blind, or over another pilot, whatever they hold. */
		const canDrive = (inner?: Moq.Signals.Effect) => {
			const read = <T>(signal: Moq.Signals.Getter<T>) => (inner ? inner.get(signal) : signal.peek());
			const status = read(controller.status);
			const control = read(controller.control);
			const focused = read(controller.focused);
			const agent = status && !status.parked ? status.agents.find((item) => item.id === focused) : undefined;
			return Boolean(
				control && !control.isSpectator() && agent && !unseen(agent, read(controller.selectedLidar), read(track.ready)),
			);
		};
		const controls = create("div", { className: "fleet-actions" });
		const touchHost = create("div", { className: "fleet-touch", attributes: { "aria-label": "Touch controls" } });

		for (const [label, action] of [
			["Respawn", () => controller.respawn()],
			["Release", () => controller.release()],
		] as const) {
			const button = create(
				"button",
				{ type: "button", title: label, attributes: { "aria-label": label } },
				icon(label),
				create("span", { className: "action-name" }, label),
			);
			const act = () => {
				touch.clear();
				action();
			};
			// A finger beside one already holding a pad gets no click, so handle touch taps on pointerup.
			let pressed: number | undefined;
			let tapped = false;
			effect.event(button, "pointerdown", (event) => {
				tapped = false;
				pressed = event.pointerType === "touch" && !button.disabled ? event.pointerId : undefined;
			});
			effect.event(button, "pointercancel", (event) => {
				if (event.pointerId === pressed) pressed = undefined;
			});
			effect.event(button, "pointerup", (event) => {
				if (event.pointerId !== pressed) return;
				pressed = undefined;
				if (button.disabled) return;
				const { left, right, top, bottom } = button.getBoundingClientRect();
				if (event.clientX < left || event.clientX > right || event.clientY < top || event.clientY > bottom) return;
				tapped = true;
				act();
			});
			effect.event(button, "click", (event) => {
				// The click that follows a tap, which Safari does not mark as touch. Keys click with no detail.
				const repeat = tapped && event.detail > 0;
				tapped = false;
				if (!repeat) act();
			});
			effect.run((inner) => {
				const control = inner.get(controller.control);
				button.disabled = !control || inner.get(control.viewer) === undefined;
			});
			controls.append(button);
		}
		// Match echoes as status arrives. Sampling the echo on the next HUD tick would inflate RTT.
		let controlMs: number | undefined;
		const latency = new Moq.Signals.Signal(millis(undefined));
		effect.run((inner) => {
			if (!inner.get(controller.visible) || inner.get(controller.lidar)) {
				latency.set(millis(undefined));
				return;
			}
			const age = () => latency.set(millis(controller.videoLatency()));
			age();
			if (inner.get(controller.displayed) !== undefined) inner.interval(age, Duration.secs(1));
		});
		const network = new NetworkStatsHud(effect, {
			connection: () => connection,
			media: () => {
				const capacity = controller.status.peek()?.capacity;
				const player = controller.player;
				const lidar = controller.lidar.peek();
				return {
					controlMs,
					video: lidar ? undefined : player.video.out.stats.peek(),
					delay: lidar ? undefined : player.sync.out.delay.peek(),
					extra: {
						"Yard capacity": capacity?.degraded ? "Limited" : undefined,
						// A narrow compact stage has no room for the HUD's own rendition.
						Rendition: compact
							? lidar
								? "LiDAR"
								: (player.video.source.out.track.peek() ?? controller.rendition.peek()).toUpperCase()
							: undefined,
						LiDAR: lidar ? track.bitrate("lidar") : undefined,
						"LiDAR overlay": controller.projection.peek() ? track.bitrate("projection") : undefined,
						"Path/Radar": controller.radar.peek() ? track.bitrate("overlay") : undefined,
						"HD encoders": capacity && `${capacity.hd_active} / ${capacity.hd_max ?? "∞"}`,
						"SD encoders": capacity && `${capacity.sd_active} / ${capacity.sd_max ?? "∞"}`,
					},
				};
			},
		});
		effect.run((inner) => hudOpen.set(inner.get(network.open)));
		const switcher = create("div", {
			className: "fleet-switcher",
			attributes: { role: "group", "aria-label": "Switch agent" },
		});
		for (const [name, title, direction] of [
			["previous", "Previous agent", -1],
			["next", "Next agent", 1],
		] as const) {
			const button = create(
				"button",
				{ type: "button", title, attributes: { "aria-label": `${name} agent` } },
				icon(name),
			);
			button.onclick = () => {
				controller.quickSwitch(direction);
				controller.focusCanvas();
			};
			switcher.append(button);
		}
		this.element.append(
			hud,
			create("div", { className: "fleet-tools" }, controls, track.controls, switcher, toggle, network.element),
			touchHost,
			create("div", { className: "guidance" }, banner, hints.element),
		);
		const touchButton = (label: string, value: TouchControl, group: string) => {
			const button = create("button", {
				type: "button",
				textContent: label,
				attributes: { "aria-label": label, "aria-pressed": "false" },
			});
			button.dataset.touch = value;
			button.dataset.touchGroup = group;
			return button;
		};
		const left = create("div", { className: "fleet-touch-pad fleet-touch-pad--left" });
		const right = create("div", { className: "fleet-touch-pad fleet-touch-pad--right" });
		left.append(
			touchButton("Left", "left", "steer"),
			touchButton("Right", "right", "steer"),
			touchButton("Forward", "forward", "steer"),
			touchButton("Reverse", "reverse", "steer"),
		);
		right.append(
			touchButton("Forward", "forward", "pedal"),
			touchButton("Reverse", "reverse", "pedal"),
			touchButton("Brake", "brake", "pedal"),
			touchButton("Up", "up", "altitude"),
			touchButton("Down", "down", "altitude"),
			touchButton("Yaw left", "yaw-left", "yaw"),
			touchButton("Yaw right", "yaw-right", "yaw"),
		);
		touchHost.append(left, right);
		let touchControl = controller.control.peek();
		const touch = new TouchControls({
			container: touchHost,
			canDrive,
			onChange: (held) => controller.control.peek()?.setTouch(held),
		});
		effect.cleanup(() => touch.dispose());
		effect.event(toggle, "click", () => touch.clear());
		let lastViewer: string | undefined;
		effect.run((inner) => {
			const focused = inner.get(controller.focused);
			const control = inner.get(controller.control);
			const viewer = control && inner.get(control.viewer);
			if (viewer === undefined && lastViewer !== undefined) touch.clear();
			lastViewer = viewer;
			const agent = inner.get(controller.status)?.agents.find((item) => item.id === focused);
			if (touchHost.dataset.kind !== (agent?.kind ?? "none")) touchHost.dataset.kind = agent?.kind ?? "none";
			const unavailable = !agent || unseen(agent, inner.get(controller.selectedLidar), inner.get(track.ready));
			touchHost.hidden = unavailable || control?.isSpectator() === true;
			if (control !== touchControl || control?.isSpectator() || unavailable) {
				touch.clear();
				control?.clear();
				touchControl = control;
			}
		});
		let kind: AgentKind | undefined;
		effect.run((inner) => {
			const status = inner.get(controller.status);
			const displayed = inner.get(controller.displayed);
			const agent = status?.agents.find((item) => item.id === displayed);
			const control = inner.get(controller.control);
			const viewer = control && inner.get(control.viewer);
			controlMs =
				agent?.lease.driver_id === viewer && agent?.lease.cmd_seq != null && agent.lease.cmd_sent_ms != null
					? control?.rtt(agent.lease.cmd_seq, agent.lease.cmd_sent_ms)
					: undefined;
			const lidar = inner.get(controller.lidar);
			const lidarSelected = inner.get(controller.selectedLidar);
			const ready = inner.get(track.ready);
			const camera = lidar ? "lidar" : agent && video(agent);
			const rendition = inner.get(controller.player.video.source.out.track) ?? inner.get(controller.rendition);
			const state = agent && displayedLease(inner, controller, agent);
			const watching = state === "spectator";
			const focusedId = inner.get(controller.focused);
			const focused = focusedId === displayed;
			const focusedAgent = status?.agents.find((item) => item.id === focusedId);
			if (kind !== agent?.kind) {
				kind = agent?.kind;
				identity.replaceChildren(...(kind ? [icon(kind), id] : []));
				if (kind) update(jump, `Jump to free ${kind}`);
			}
			update(id, agent?.id ?? "");
			update(label, kind ? labels[kind] : "");
			update(
				statusPill,
				!agent || status?.parked
					? inner.get(controller.message)
					: watching
						? "Spectating"
						: state === "piloted"
							? "Controlling"
							: viewer
								? "Claiming…"
								: focused
									? lidar && ready !== agent.id
										? "Waiting for LiDAR"
										: camera === "unavailable"
											? "Waiting for video"
											: "Ready to drive"
									: "Select camera",
			);
			if (header.dataset.state !== state) header.dataset.state = state ?? "";
			update(warning, camera === "unavailable" ? "No video" : camera === "sd_fallback" ? "SD fallback" : "");
			if (banner.hidden === watching) banner.hidden = !watching;
			if (watching) {
				update(tag, `Spectating live driver · ${pilotTag(agent?.lease.driver_id ?? "")}`);
				jump.disabled = !freeAgent();
			}
			const displayedUnseen =
				!agent || unseen(agent, lidarSelected, ready) || (lidar === agent.id && ready !== agent.id);
			const showHints =
				!watching &&
				!status?.parked &&
				!displayedUnseen &&
				(!focusedAgent || (!!control && !control.isSpectator() && !unseen(focusedAgent, lidarSelected, ready)));
			hints.update(showHints ? kind : undefined, control && inner.get(control.held));
			telemetry.hidden = !agent;
			latencyChip.hidden = !!lidar;
			update(quality, lidar ? "LiDAR" : rendition === "hd" ? "HD" : "SD");
			update(speed, agent ? measurement(agent.pose.speed, "m/s") : "");
			altitude.hidden = kind !== "drone";
			if (kind === "drone" && agent) {
				const value = measurement(agent.pose.y, "m");
				if (altitudeText.data !== value) altitudeText.data = value;
			}
			update(latencyChip, `video latency ${inner.get(latency)}`);
		});
		effect.event(canvas, "click", () => {
			// Nothing is displayed while the fleet is away. Keep the selection for when it returns.
			const displayed = controller.displayed.peek();
			if (displayed !== undefined) controller.setFocused(displayed);
			canvas.focus();
		});
		effect.event(canvas, "keydown", (event) => {
			// Leave the browser its shortcuts. macOS sends no keyup while Cmd is down, so let go of everything.
			if (event.metaKey) controller.control.peek()?.clear();
			if (event.ctrlKey || event.metaKey || event.altKey) return;
			const control = controller.control.peek();
			// Without video a driving key does nothing, yet must not scroll the page either.
			const blind = control && !control.isSpectator() && !canDrive();
			if (blind ? drivingKeys.has(event.code) : control?.setKey(event.code, true)) event.preventDefault();
		});
		effect.event(canvas, "keyup", (event) => {
			controller.control.peek()?.setKey(event.code, false);
		});
		effect.event(canvas, "blur", () => controller.control.peek()?.clear());
		effect.event(window, "gamepaddisconnected", () => {
			controller.control.peek()?.pruneGamepads(connectedGamepads());
		});
		// Collapse drivability into a boolean signal so 30 Hz status snapshots do not tear down polling.
		const drivable = new Moq.Signals.Signal(false);
		effect.run((inner) => drivable.set(canDrive(inner)));
		effect.run((inner) => {
			if (!inner.get(drivable)) return;
			const control = inner.get(controller.control);
			if (!control) return;
			pollGamepads(inner, {
				within: canvas,
				onPoll: (pads) => control.setGamepads(pads, canDrive()),
				onStop: () => control.setGamepads(connectedGamepads(), false),
			});
		});
	}
}
