import { Duration, now } from "@moq/clock";
import { create } from "@moq/demo-ui/dom";
import { type Effect, Signal } from "@moq/signals";
import type { FleetController } from "./fleet.ts";
import { Cloud, ramps } from "./lidar.ts";
import { hasLidar } from "./schemas.ts";

export function layers(effect: Effect, controller: FleetController, input: HTMLCanvasElement, compact: boolean) {
	const ready = new Signal<string | undefined>(undefined);
	const available = new Signal(false);
	const visibility = () => controller.visible.set(!document.hidden);
	effect.event(document, "visibilitychange", visibility);
	visibility();
	const canvas = create("canvas", { width: 1280, height: 720, hidden: true, className: "cloud" });
	// Restoration must be allowed even while RGB is selected or the tab is hidden.
	effect.event(canvas, "webglcontextlost", (event) => event.preventDefault());
	const message = create("span", { className: "cloud-message" });
	const stage = create("div", { className: "fleet-stage" }, input, canvas, message);
	const toggle = create("button", {
		type: "button",
		textContent: "Layers",
		className: "layers-toggle",
		attributes: { "aria-expanded": "false" },
	});
	const panel = create("div", { className: "layers-panel" });
	const controls = create("div", { className: "fleet-layers", hidden: true }, toggle, panel);
	function open(value: boolean) {
		toggle.setAttribute("aria-expanded", String(value));
	}
	toggle.onclick = () => open(toggle.getAttribute("aria-expanded") !== "true");
	effect.event(document, "pointerdown", (e) => {
		if (!e.composedPath().includes(controls)) open(false);
	});
	effect.event(controls, "keydown", (e) => {
		if (e.key === "Escape") {
			open(false);
			toggle.focus();
		}
	});
	function chip(layer: "rgb" | "lidar", name: string) {
		const rate = create("small", { textContent: "0 kbps" });
		const button = create(
			"button",
			{ type: "button", dataset: { layer }, attributes: { "aria-label": name } },
			name,
			rate,
		);
		button.onclick = () => {
			controller.setLayer(layer);
			open(false);
			controller.focusCanvas();
		};
		panel.append(button);
		return { button, rate };
	}
	const rgb = chip("rgb", "RGB");
	const lidar = chip("lidar", "LiDAR");
	const mode = create("button", { type: "button", title: "Change LiDAR color", textContent: ramps[0] });
	const reset = create("button", { type: "button", title: "Reset orbit and zoom", textContent: "Chase" });
	panel.append(mode, reset);
	effect.run((e) => {
		const id = e.get(controller.displayed);
		const agent = e.get(controller.status)?.agents.find((a) => a.id === id);
		controls.hidden = !hasLidar(agent);
		available.set(!controls.hidden);
		rgb.button.hidden = !agent?.cameras.length;
	});
	effect.run((e) => {
		const id = e.get(controller.lidar);
		canvas.hidden = mode.hidden = reset.hidden = !id;
		input.setAttribute("aria-label", id ? "Fleet LiDAR · drag to orbit, scroll to zoom" : "Fleet camera");
		rgb.button.setAttribute("aria-pressed", String(!id));
		lidar.button.setAttribute("aria-pressed", String(!!id));
		message.textContent = "";
		if (!id || !e.get(controller.visible)) return;
		let rendered = false;
		let fresh = false;
		const refresh = () => ready.set(rendered && fresh ? id : undefined);
		const cloud = new Cloud(e, canvas, input, compact, (text) => {
			message.textContent = text;
			rendered = !text;
			refresh();
		});
		let index = 0;
		mode.textContent = ramps[index];
		mode.onclick = () => {
			index = (index + 1) % ramps.length;
			mode.textContent = ramps[index];
			cloud.shade(index);
		};
		reset.onclick = () => cloud.reset();
		e.cleanup(() => {
			ready.set(undefined);
			mode.onclick = reset.onclick = null;
		});
		e.run((frame) => {
			const scan = frame.get(controller.scan);
			if (scan) cloud.push(scan);
			fresh = !!scan?.count;
			refresh();
			if (fresh)
				frame.timer(() => {
					fresh = false;
					refresh();
				}, Duration.secs(1));
		});
	});
	effect.run((e) => {
		if (!e.get(available) || !e.get(controller.displayed) || !e.get(controller.visible)) return;
		open(false);
		const active = e.get(controller.lidar);
		rgb.rate.textContent = lidar.rate.textContent = "0 kbps";
		const rate = active ? lidar.rate : rgb.rate;
		const bytes = () => (active ? controller.lidarBytes : (controller.player.video.out.stats.peek()?.bytes ?? 0));
		let before = bytes();
		let at = now();
		e.interval(() => {
			const current = bytes();
			const end = now();
			const ms = end.since(at).asMillis();
			const kbps = ms > 0 ? Math.round((Math.max(0, current - before) * 8) / ms) : 0;
			rate.textContent = `${kbps} kbps`;
			before = current;
			at = end;
		}, Duration.millis(1000));
	});
	return { stage, controls, ready, bitrate: () => lidar.rate.textContent ?? undefined };
}
