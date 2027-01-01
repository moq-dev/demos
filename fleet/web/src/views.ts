import { create } from "@moq/demo-ui/dom";
import type { BorrowedConnection } from "@moq/demo-ui/embed";
import { NetworkStatsHud } from "@moq/demo-ui/stats";
import * as Moq from "@moq/net";
import type { FleetController } from "./fleet.ts";
import { type FleetAgent, leaseState } from "./schemas.ts";
import { type TouchControl, TouchControls } from "./touch.ts";

function gamepads(): readonly (Gamepad | null)[] {
	try {
		return navigator.getGamepads?.() ?? [];
	} catch {
		// An iframe without the gamepad permission throws.
		return [];
	}
}

const millis = (value: number | undefined) => (value === undefined ? "—" : `${value.toFixed(0)} ms`);

/** A delayed echo of a local release belongs only to the focused agent. */
function displayedLease(effect: Moq.Signals.Effect, controller: FleetController, agent: FleetAgent) {
	const publisher = agent.id === effect.get(controller.focused) ? effect.get(controller.control)?.publisher : undefined;
	const state = leaseState(agent, publisher && effect.get(publisher.viewer));
	if (state === "spectator" && publisher && !publisher.isSpectator(agent.lease.driver_id ?? undefined))
		return "autonomous";
	return state;
}

export class MapView {
	readonly element: HTMLElement;
	readonly #cards = new Map<string, { button: HTMLButtonElement; state: HTMLElement }>();
	constructor(controller: FleetController, onSelect: (id: string) => void) {
		this.element = create("section", {
			className: "fleet-map",
			attributes: { "aria-label": "Fleet agents" },
		});
		const effect = new Moq.Signals.Effect();
		effect.run((inner) => {
			const status = inner.get(controller.status);
			const live = new Set<string>();
			for (const agent of status?.agents ?? []) {
				live.add(agent.id);
				let card = this.#cards.get(agent.id);
				if (!card) {
					// Snapshots only update text, since replacing an element mid-click loses the click.
					const label = `${agent.kind} ${agent.id}`;
					const state = create("small");
					const button = create("button", { type: "button", attributes: { "aria-label": label } }, label, state);
					button.addEventListener("click", () => onSelect(agent.id));
					button.addEventListener("mouseenter", () => controller.setHovered(agent.id));
					button.addEventListener("mouseleave", () => controller.setHovered(undefined));
					card = { button, state };
					this.#cards.set(agent.id, card);
					this.element.append(button);
				}
				const state = displayedLease(inner, controller, agent);
				card.button.className = `agent agent--${agent.kind} agent--${state}`;
				card.state.textContent = `${state} · ${agent.pose.speed.toFixed(1)} m/s`;
			}
			for (const [id, card] of this.#cards)
				if (!live.has(id)) {
					card.button.remove();
					this.#cards.delete(id);
				}
		});
		(this.element as HTMLElement & { dispose?: () => void }).dispose = () => effect.close();
	}
}
export class PovView {
	readonly element: HTMLElement;
	constructor(controller: FleetController, connection: BorrowedConnection) {
		this.element = create("section", { className: "fleet-pov" });
		const canvas = create("canvas", {
			width: 1280,
			height: 720,
			tabIndex: 0,
			attributes: { "aria-label": "Fleet camera" },
		});
		this.element.append(canvas);
		controller.setCanvas(canvas);
		const hud = create("output", { className: "fleet-hud" });
		const controls = create("div", { className: "fleet-actions" });
		const touchHost = create("div", { className: "fleet-touch", attributes: { "aria-label": "Touch controls" } });
		const effect = new Moq.Signals.Effect();
		for (const [label, action] of [
			["Respawn", () => controller.respawn()],
			["Release", () => controller.release()],
		] as const) {
			const button = create("button", { type: "button", textContent: label });
			const act = () => {
				touch.clear();
				action();
			};
			// A finger beside one already holding a pad gets no click, so handle touch taps on pointerup.
			effect.event(button, "pointerup", (event) => {
				if (event.pointerType !== "touch" || button.disabled) return;
				const { left, right, top, bottom } = button.getBoundingClientRect();
				if (event.clientX < left || event.clientX > right || event.clientY < top || event.clientY > bottom) return;
				act();
			});
			effect.event(button, "click", (event) => {
				if ((event as PointerEvent).pointerType !== "touch") act();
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
		const network = new NetworkStatsHud(effect, {
			connection: () => connection,
			media: () => {
				const capacity = controller.status.peek()?.capacity;
				const player = controller.player;
				latency.set(millis(controller.videoLatency()));
				return {
					controlMs,
					video: player.video.out.stats.peek(),
					delay: player.sync.out.delay.peek(),
					extra: {
						Rendition: (player.video.source.out.track.peek() ?? controller.rendition.peek()).toUpperCase(),
						"HD encoders": capacity && `${capacity.hd_active} / ${capacity.hd_max ?? "∞"}`,
						"SD encoders": capacity && `${capacity.sd_active} / ${capacity.sd_max ?? "∞"}`,
					},
				};
			},
		});
		this.element.append(hud, create("div", { className: "fleet-tools" }, controls, network.element), touchHost);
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
			canDrive: () => {
				const control = controller.control.peek();
				const agent = controller.status.peek()?.agents.find((item) => item.id === controller.focused.peek());
				return Boolean(control && !control.isSpectator() && agent?.cameras[0]?.video_state !== "unavailable");
			},
			onChange: (held) => controller.control.peek()?.setTouch(held),
		});
		effect.cleanup(() => touch.dispose());
		let lastViewer: string | undefined;
		effect.run((inner) => {
			const focused = inner.get(controller.focused);
			const control = inner.get(controller.control);
			const viewer = control && inner.get(control.viewer);
			if (viewer === undefined && lastViewer !== undefined) touch.clear();
			lastViewer = viewer;
			const agent = inner.get(controller.status)?.agents.find((item) => item.id === focused);
			touchHost.dataset.kind = agent?.kind ?? "none";
			if (control !== touchControl || control?.isSpectator() || agent?.cameras[0]?.video_state === "unavailable") {
				touch.clear();
				touchControl = control;
			}
		});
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
			const camera = agent?.cameras[0]?.video_state;
			const rendition = inner.get(controller.player.video.source.out.track) ?? inner.get(controller.rendition);
			// A compact stage shows only the start, so what stops the pilot comes first.
			hud.textContent = [
				agent && displayedLease(inner, controller, agent) === "spectator" && "spectator",
				camera === "unavailable" && "camera unavailable",
				camera === "sd_fallback" && "SD fallback",
				inner.get(controller.message),
				rendition.toUpperCase(),
				`video latency ${inner.get(latency)}`,

				status?.capacity.degraded && "encoder capacity degraded",
			]
				.filter(Boolean)
				.join(" · ");
			// Keep the numeric control readout where the pill shrinks to an icon.
			hud.append(create("span", { className: "fleet-control-rtt" }, ` · control RTT ${millis(controlMs)}`));
		});
		effect.event(canvas, "click", () => {
			if (!controller.focused.peek()) controller.setFocused(controller.displayed.peek());
			canvas.focus();
		});
		effect.event(canvas, "keydown", (event) => {
			// Leave the browser its shortcuts. macOS sends no keyup while Cmd is down, so let go of everything.
			if (event.metaKey) controller.control.peek()?.clear();
			if (event.ctrlKey || event.metaKey || event.altKey) return;
			if (controller.control.peek()?.setKey(event.code, true)) event.preventDefault();
		});
		effect.event(canvas, "keyup", (event) => {
			controller.control.peek()?.setKey(event.code, false);
		});
		effect.event(canvas, "blur", () => controller.control.peek()?.clear());
		const poll = () => {
			// Another window's game may be using the same pad.
			if (document.hasFocus() && (canvas.getRootNode() as ShadowRoot).activeElement === canvas)
				controller.control.peek()?.setGamepads(gamepads());
			effect.animate(poll);
		};
		effect.animate(poll);
		(this.element as HTMLElement & { dispose?: () => void }).dispose = () => effect.close();
	}
}
export class CompactSwitcher {
	readonly element: HTMLElement;
	constructor(controller: FleetController) {
		this.element = create("div", {
			className: "fleet-switcher",
			attributes: { role: "group", "aria-label": "Switch agent" },
		});
		const previous = create("button", { type: "button", textContent: "‹" });
		const next = create("button", { type: "button", textContent: "›" });
		previous.onclick = () => {
			controller.quickSwitch(-1);
			controller.focusCanvas();
		};
		next.onclick = () => {
			controller.quickSwitch();
			controller.focusCanvas();
		};
		this.element.append(previous, next);
	}
}
