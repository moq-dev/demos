import { create } from "@moq/demo-ui/dom";
import { type Effect, Signal } from "@moq/signals";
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
		const yard = new Yard(effect);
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
				{ type: "button", dataset: { agent: id }, attributes: { "aria-label": `${kind} ${id}` } },
				icon(kind),
				create("strong", {}, id),
				pill,
				metric,
				camera,
			);
			const badge = create("span", { className: "badge" });
			const marker = create("button", { type: "button", dataset: { marker: id, kind } }, icon(kind), badge);
			for (const target of [button, marker]) {
				target.onclick = () => {
					controller.setFocused(id);
					if (compact) show(false);
					else controller.focusCanvas();
				};
				target.onmouseenter = () => controller.setHovered(id);
				target.onmouseleave = () => controller.setHovered(undefined);
			}
			list.append(button);
			yard.element.append(marker);
			return { button, pill, metric, camera, marker, badge };
		};
		const entries = new Map<string, ReturnType<typeof entry>>();
		effect.run((inner) => {
			const agents = inner.get(controller.status)?.agents ?? [];
			const live = new Set<string>();
			const selected = inner.get(filter);
			let pilots = 0;
			for (const agent of agents) {
				const { id, kind, pose } = agent;
				live.add(id);
				// Retain buttons across snapshots, including between pointerdown and click.
				let item = entries.get(id);
				if (!item) {
					item = entry(id, kind);
					entries.set(id, item);
				}
				const { button, marker, pill, badge, metric, camera } = item;
				const state = displayedLease(inner, controller, agent);
				if (state !== "autonomous") pilots++;
				const label = pilotLabel[state];
				const speed = measurement(pose.speed, "m/s");
				const altitude = measurement(pose.y, "m");
				const available = video(agent);
				const cue = available === "unavailable" ? "No video" : available === "sd_fallback" ? "SD fallback" : "";
				const title = [`${id} · ${kind}`, speed, kind === "drone" && altitude, label, cue].filter(Boolean).join(" · ");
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
				if (button.title !== title) {
					button.title = title;
					marker.title = title;
					marker.setAttribute("aria-label", title);
				}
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
	}
}
