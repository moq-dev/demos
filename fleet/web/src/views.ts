import * as Moq from "@moq/net";
import { create } from "@moq-demos/ui/dom";
import type { FleetController } from "./fleet.ts";
import { leaseState } from "./schemas.ts";
export class MapView {
	readonly element: HTMLElement;
	readonly #cards = new Map<string, HTMLButtonElement>();
	constructor(controller: FleetController, onSelect: (id: string) => void) {
		this.element = create("section", {
			className: "fleet-map",
			role: "list",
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
					card = create("button", {
						className: "agent",
						type: "button",
						attributes: { "aria-label": `${agent.kind} ${agent.id}` },
					});
					card.addEventListener("click", () => onSelect(agent.id));
					card.addEventListener("mouseenter", () => controller.setHovered(agent.id));
					card.addEventListener("mouseleave", () => controller.setHovered(undefined));
					this.#cards.set(agent.id, card);
					this.element.append(card);
				}
				const state = leaseState(agent, controller.control.peek()?.viewer.peek());
				card.className = `agent agent--${agent.kind} agent--${state}`;
				card.textContent = `${agent.kind} ${agent.id}`;
				card.append(create("small", { textContent: `${state} · ${agent.pose.speed.toFixed(1)} m/s` }));
			}
			for (const [id, card] of this.#cards)
				if (!live.has(id)) {
					card.remove();
					this.#cards.delete(id);
				}
		});
		(this.element as HTMLElement & { dispose?: () => void }).dispose = () => effect.close();
	}
}
export class PovView {
	readonly element: HTMLElement;
	constructor(controller: FleetController) {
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
		for (const [label, action] of [
			["E-Stop", () => controller.estop(true)],
			["Resume", () => controller.estop(false)],
			["Respawn", () => controller.respawn()],
			["Release", () => controller.release()],
		] as const) {
			const button = create("button", { type: "button", textContent: label });
			button.onclick = action;
			controls.append(button);
		}
		this.element.append(hud, controls);
		const effect = new Moq.Signals.Effect();
		effect.run((inner) => {
			const status = inner.get(controller.status);
			const agent = status?.agents.find((item) => item.id === controller.focused.peek());
			const viewer = controller.control.peek()?.viewer.peek();
			const rtt =
				agent !== undefined && agent.lease.driver_id === viewer && agent.lease.cmd_sent_ms != null
					? `${(controller.control.peek()?.rtt(agent.lease.cmd_seq ?? 0, agent.lease.cmd_sent_ms) ?? 0).toFixed(0)} ms`
					: "—";
			const capacity = status?.capacity.degraded ? " · encoder capacity degraded" : "";
			const camera = agent?.cameras[0];
			const cameraNotice =
				camera?.video_state === "unavailable"
					? " · camera unavailable"
					: camera?.video_state === "sd_fallback"
						? " · SD fallback"
						: "";
			const spectator = agent && leaseState(agent, viewer) === "spectator" ? " · spectator" : "";
			hud.textContent = `${inner.get(controller.message)} · ${inner.get(controller.rendition).toUpperCase()} · control RTT ${rtt}${capacity}${cameraNotice}${spectator}`;
		});
		effect.event(canvas, "click", () => {
			if (!controller.focused.peek())
				controller.setFocused(controller.hovered.peek() ?? controller.status.peek()?.agents[0]?.id);
			canvas.focus();
		});
		effect.event(canvas, "keydown", (event) => {
			if (controller.control.peek()?.setKey(event.code, true)) event.preventDefault();
		});
		effect.event(canvas, "keyup", (event) => {
			controller.control.peek()?.setKey(event.code, false);
		});
		effect.event(canvas, "blur", () => controller.control.peek()?.clear());
		const poll = window.setInterval(() => {
			if ((canvas.getRootNode() as ShadowRoot).activeElement === canvas) {
				const pad = navigator.getGamepads?.()[0];
				if (pad) controller.control.peek()?.setGamepad(pad);
			}
		}, 250);
		effect.cleanup(() => window.clearInterval(poll));
		(this.element as HTMLElement & { dispose?: () => void }).dispose = () => effect.close();
	}
}
export class CompactSwitcher {
	readonly element: HTMLElement;
	constructor(controller: FleetController) {
		this.element = create("nav", { className: "fleet-switcher", attributes: { "aria-label": "Switch agent" } });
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
