import { Duration } from "@moq/clock";
import * as Moq from "@moq/net";
import { create } from "@moq-demos/ui/dom";
import type { FleetController } from "./fleet.ts";
import { leaseState } from "./schemas.ts";

const POLL = Duration.millis(250);
const millis = (value: number | undefined) => (value === undefined ? "—" : `${value.toFixed(0)} ms`);

export class MapView {
	readonly element: HTMLElement;
	readonly #cards = new Map<string, { button: HTMLButtonElement; state: HTMLElement }>();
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
				const state = leaseState(agent, controller.control.peek()?.viewer.peek());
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
		const latency = new Moq.Signals.Signal(millis(undefined));
		effect.interval(() => latency.set(millis(controller.videoLatency())), POLL);
		effect.run((inner) => {
			const status = inner.get(controller.status);
			const displayed = inner.get(controller.displayed);
			const agent = status?.agents.find((item) => item.id === displayed);
			const viewer = controller.control.peek()?.viewer.peek();
			const rtt =
				agent?.lease.driver_id === viewer && agent?.lease.cmd_seq != null && agent.lease.cmd_sent_ms != null
					? controller.control.peek()?.rtt(agent.lease.cmd_seq, agent.lease.cmd_sent_ms)
					: undefined;
			const capacity = status?.capacity.degraded ? " · encoder capacity degraded" : "";
			const camera = agent?.cameras[0];
			const cameraNotice =
				camera?.video_state === "unavailable"
					? " · camera unavailable"
					: camera?.video_state === "sd_fallback"
						? " · SD fallback"
						: "";
			const spectator = agent && leaseState(agent, viewer) === "spectator" ? " · spectator" : "";
			hud.textContent = `${inner.get(controller.message)} · ${inner.get(controller.rendition).toUpperCase()} · video latency ${inner.get(latency)} · control RTT ${millis(rtt)}${capacity}${cameraNotice}${spectator}`;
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
		effect.interval(() => {
			if ((canvas.getRootNode() as ShadowRoot).activeElement !== canvas) return;
			controller.control.peek()?.setGamepad(navigator.getGamepads?.()[0] ?? undefined);
		}, POLL);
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
