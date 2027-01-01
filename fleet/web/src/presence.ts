import type { Effect } from "@moq/signals";
import type { FleetController } from "./fleet.ts";
import { type FleetAgent, hasLidar, leaseState } from "./schemas.ts";

export const pilotLabel = { autonomous: "Auto", piloted: "You", spectator: "Live pilot" };

/** A bounded, anonymous display tag. Never use it for lease decisions. */
export function pilotTag(driver: string) {
	let hash = 2166136261;
	for (let i = 0; i < Math.min(driver.length, 128); i++) hash = Math.imul(hash ^ driver.charCodeAt(i), 16777619);
	return `Pilot #${(hash & 65535).toString(16).padStart(4, "0")}`;
}

/** A delayed echo of a local release belongs only to the focused agent. */
export function displayedLease(effect: Effect, controller: FleetController, agent: FleetAgent) {
	const publisher = agent.id === effect.get(controller.focused) ? effect.get(controller.control)?.publisher : undefined;
	const state = leaseState(agent, publisher && effect.get(publisher.viewer));
	if (state === "spectator" && publisher && !publisher.isSpectator(agent.lease.driver_id ?? undefined))
		return "autonomous";
	return state;
}

export function video(agent: FleetAgent) {
	return agent.cameras.length ? agent.cameras[0].video_state : hasLidar(agent) ? "lidar" : "unavailable";
}
export function measurement(value: number, unit: string) {
	return `${Math.abs(value) < 1000 ? value.toFixed(1) : "—"} ${unit}`;
}
export function update(element: HTMLElement, value: string) {
	if (element.textContent !== value) element.textContent = value;
}
