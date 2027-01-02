import { create } from "@moq/demo-ui/dom";
import { type Effect, Signal } from "@moq/signals";
import { drawRadar, ring } from "./draw.ts";
import type { FleetController } from "./fleet.ts";
import { icon } from "./icons.ts";
import { Yard } from "./map.ts";
import { displayedLease, measurement, pilotLabel, update, video } from "./presence.ts";
import type { AgentKind } from "./schemas.ts";

export class MapView {
	readonly element = create("section", { className: "fleet-map", attributes: { "aria-label": "Fleet agents" } });
	readonly roster = create("section", { className: "roster", attributes: { "aria-label": "Agent roster" } });
	readonly toggle = create(
		"button",
		{ type: "button", className: "map-toggle", title: "Open yard map", attributes: { "aria-label": "Open yard map" } },
		icon("map"),
	);

	constructor(effect: Effect, controller: FleetController, compact: boolean) {
		const yard = new Yard(effect, controller);
		const count = create("strong", { className: "count" });
		const notice = create("span", { className: "notice" });
		const close = create(
			"button",
			{ type: "button", className: "map-close", attributes: { "aria-label": "Close yard map" } },
			icon("close"),
		);
		const summary = create("div", { className: "summary" }, icon("pilot"), count, notice, close);
		this.element.append(summary, yard.element);
		this.element.hidden = compact;
		const show = (open: boolean) => {
			this.element.hidden = !open;
			const pov = this.element.parentElement?.querySelector<HTMLElement>(".fleet-pov");
			if (pov) pov.inert = open;
			if (!open) controller.setHovered(undefined);
			this.toggle.setAttribute("aria-expanded", String(open));
			if (open) close.focus();
			else controller.focusCanvas();
		};
		this.toggle.onclick = () => show(true);
		close.onclick = () => show(false);
		this.element.onkeydown = (event) => {
			if (compact && event.key === "Escape") show(false);
		};

		const filter = new Signal<AgentKind | undefined>(undefined);
		const tabs = create("div", { className: "filters" });
		for (const [kind, label] of [
			[undefined, "All"],
			["car", "Cars"],
			["robot", "Robots"],
			["drone", "Drones"],
		] as const) {
			const tab = create("button", { type: "button" }, label);
			tab.onclick = () => filter.set(kind);
			effect.run((inner) => tab.setAttribute("aria-pressed", String(inner.get(filter) === kind)));
			tabs.append(tab);
		}
		const list = create("div", { className: "agent-list" });
		this.roster.append(tabs, list);

		const entry = (id: string, kind: AgentKind) => {
			const pill = create("small", { className: "pill" });
			const metric = create("span", { className: "metric" });
			const camera = create("span", { className: "availability" });
			const button = create(
				"button",
				{ type: "button", dataset: { agent: id } },
				icon(kind, kind),
				create("bdi", {}, id),
				pill,
				metric,
				camera,
			);
			const badge = create("span", { className: "badge" });
			const marker = create("button", { type: "button", dataset: { marker: id, kind } }, icon(kind), badge);
			const item = { button, pill, metric, camera, marker, badge, kind, title: "" };
			for (const target of [button, marker]) {
				target.onclick = () => {
					controller.setFocused(id);
					if (compact) show(false);
					else controller.focusCanvas();
				};
				target.onpointerenter = (event) => {
					if (event.pointerType === "mouse") target.title = item.title;
				};
				// The compact map covers the camera. Keep its tooltip without opening a hidden stream.
				if (compact) continue;
				// Scrolling the focused canvas into view or moving a marker can fire
				// pointerenter under a stationary cursor. Only mouse movement starts a preview.
				target.onpointermove = (event) => {
					if (event.pointerType === "mouse" && controller.hovered.peek() !== id) controller.setHovered(id);
				};
				target.onpointerleave = (event) => {
					if (event.pointerType === "mouse" && controller.hovered.peek() === id) controller.setHovered(undefined);
				};
			}
			list.append(button);
			yard.element.append(marker);
			return item;
		};
		const entries = new Map<string, ReturnType<typeof entry>>();
		// On small touch maps use the closest centre within a 44 px target, even
		// when another marker at a different altitude is painted on top.
		// Track touch on pointerdown/touchstart because Safari/WebKit fires click as a plain MouseEvent without pointerType.
		let touched = false;
		effect.event(
			yard.element,
			"pointerdown",
			(event) => {
				touched = event.pointerType === "touch";
			},
			{ capture: true },
		);
		effect.event(
			yard.element,
			"touchstart",
			() => {
				touched = true;
			},
			{ capture: true, passive: true },
		);
		for (const type of ["pointercancel", "touchcancel"] as const) {
			effect.event(
				yard.element,
				type,
				() => {
					touched = false;
				},
				{ capture: true },
			);
		}
		effect.event(
			yard.element,
			"click",
			(event) => {
				const touch = touched || ("pointerType" in event && event.pointerType === "touch");
				touched = false;
				if (!touch || event.detail === 0) return;
				let nearest: HTMLButtonElement | undefined;
				let radius = 22;
				for (const { marker } of entries.values()) {
					const rect = marker.getBoundingClientRect();
					if (!rect.width && !rect.height) continue;
					const distance = Math.hypot(
						event.clientX - rect.left - rect.width / 2,
						event.clientY - rect.top - rect.height / 2,
					);
					if (distance < radius) {
						nearest = marker;
						radius = distance;
					}
				}
				if (nearest) {
					event.stopPropagation();
					nearest.click();
				}
			},
			{ capture: true },
		);
		effect.run((inner) => {
			const agents = inner.get(controller.status)?.agents ?? [];
			const live = new Set<string>();
			const selected = inner.get(filter);
			let pilots = 0;
			// Bound DOM work for custom fleets without restricting the headless controller.
			for (const [index, agent] of agents.entries()) {
				const state = displayedLease(inner, controller, agent);
				if (state !== "autonomous") pilots++;
				if (index >= 64) continue;
				const { id, kind, pose } = agent;
				live.add(id);
				// Retain buttons across snapshots, including between pointerdown and click.
				let item = entries.get(id);
				if (item && item.kind !== kind) {
					item.button.remove();
					yard.remove(item.marker);
					item = undefined;
				}
				if (!item) {
					item = entry(id, kind);
					entries.set(id, item);
				}
				const { button, marker, pill, badge, metric, camera } = item;
				const label = pilotLabel[state];
				const speed = measurement(pose.speed, "m/s");
				const altitude = measurement(pose.y, "m");
				const available = video(agent);
				const cue =
					available === "lidar"
						? "LiDAR"
						: available === "unavailable"
							? "No video"
							: available === "sd_fallback"
								? "SD fallback"
								: "";
				item.title = [`${id} · ${kind}`, speed, kind === "drone" && altitude, label, cue].filter(Boolean).join(" · ");
				const active = inner.get(controller.displayed) === id;
				const hidden = selected !== undefined && selected !== kind;
				if (button.hidden !== hidden) button.hidden = hidden;
				if (!button.classList.contains(`agent--${state}`)) {
					button.className = `agent agent--${kind} agent--${state}`;
					marker.classList.remove("agent--piloted", "agent--autonomous", "agent--spectator");
					marker.classList.add("marker", `agent--${kind}`, `agent--${state}`);
				}
				if (button.getAttribute("aria-pressed") !== String(active)) {
					button.setAttribute("aria-pressed", String(active));
					marker.setAttribute("aria-pressed", String(active));
				}
				const name = [id, kind, label, cue].filter(Boolean).join(" · ");
				if (marker.getAttribute("aria-label") !== name) marker.setAttribute("aria-label", name);
				update(pill, label);
				update(metric, kind === "drone" ? `↑ ${altitude}` : speed);
				update(camera, cue);

				marker.classList.toggle("no-video", available === "unavailable");
				update(badge, state === "autonomous" ? "" : label);
				yard.move(marker, pose);
			}
			for (const [id, item] of entries)
				if (!live.has(id)) {
					item.button.remove();
					yard.remove(item.marker);
					entries.delete(id);
				}
			update(count, `${pilots} live pilot${pilots === 1 ? "" : "s"}`);
			update(notice, inner.get(controller.message));
		});
		// The ring follows the marker into the yard's margin, even at a wall.
		const proximity = ring("proximity");
		effect.run((inner) => {
			const frame = inner.get(controller.overlay);
			const marker = frame && entries.get(frame.agent)?.marker;
			if (!frame || !marker) return proximity.remove();
			if (proximity.parentElement !== marker) marker.append(proximity);
			drawRadar(proximity, frame, true);
		});
	}
}
