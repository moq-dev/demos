import * as Moq from "@moq/net";
import { create } from "@moq-demos/ui/dom";
import type { FleetController } from "./fleet.ts";
import { type FleetAgent, leaseState } from "./schemas.ts";

export class MapView {
	readonly element: HTMLElement;
	constructor(controller: FleetController, onSelect: (id: string) => void) {
		this.element = create("section", { className: "fleet-map", role: "list", "aria-label": "Fleet agents" } as never);
		const effect = new Moq.Signals.Effect();
		effect.run((inner) => {
			const status = inner.get(controller.status);
			this.element.replaceChildren(...(status?.agents ?? []).map((agent) => this.card(agent, controller, onSelect)));
		});
		(this.element as HTMLElement & { dispose?: () => void }).dispose = () => effect.close();
	}
	private card(agent: FleetAgent, controller: FleetController, onSelect: (id: string) => void): HTMLElement {
		const state = leaseState(agent, controller.control.peek()?.viewer.peek());
		const button = create("button", {
			className: `agent agent--${agent.kind} agent--${state}`,
			type: "button",
			textContent: `${agent.kind} ${agent.id}`,
		} as never);
		button.addEventListener("click", () => onSelect(agent.id));
		button.addEventListener("mouseenter", () => controller.setHovered(agent.id));
		button.addEventListener("mouseleave", () => controller.setHovered(undefined));
		const meta = create("small", { textContent: `${state} · ${agent.pose.speed.toFixed(1)} m/s` } as never);
		button.append(meta);
		return button;
	}
}
export class PovView {
	readonly element: HTMLElement;
	constructor(controller: FleetController) {
		this.element = create("section", { className: "fleet-pov" } as never);
		const canvas = create("canvas", { width: 1280, height: 720, tabIndex: 0, "aria-label": "Fleet camera" } as never);
		this.element.append(canvas);
		controller.setCanvas(canvas);
		const hud = create("output", { className: "fleet-hud" } as never);
		this.element.append(hud);
		const effect = new Moq.Signals.Effect();
		effect.run((inner) => {
			const status = inner.get(controller.status);
			const agent = status?.agents.find((item) => item.id === controller.focused.peek());
			const rtt =
				agent?.lease.cmd_sent_ms == null ? "—" : `${Math.max(0, Date.now() - agent.lease.cmd_sent_ms).toFixed(0)} ms`;
			hud.textContent = `${controller.message.peek()} · ${controller.rendition.peek().toUpperCase()} · control RTT ${rtt}`;
		});
		effect.event(canvas, "keydown", (event) => {
			if (controller.control.peek()?.setKey(event.code, true)) event.preventDefault();
		});
		effect.event(canvas, "keyup", (event) => {
			controller.control.peek()?.setKey(event.code, false);
		});
		effect.event(canvas, "blur", () => {
			for (const key of ["KeyW", "KeyA", "KeyS", "KeyD", "ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight", "Space"])
				controller.control.peek()?.setKey(key, false);
		});
		(this.element as HTMLElement & { dispose?: () => void }).dispose = () => effect.close();
	}
}
export class CompactSwitcher {
	readonly element: HTMLElement;
	constructor(controller: FleetController) {
		this.element = create("nav", { className: "fleet-switcher", "aria-label": "Switch agent" } as never);
		const previous = create("button", { type: "button", textContent: "‹" } as never);
		const next = create("button", { type: "button", textContent: "›" } as never);
		previous.onclick = () => controller.quickSwitch(-1);
		next.onclick = () => controller.quickSwitch();
		this.element.append(previous, next);
	}
}
