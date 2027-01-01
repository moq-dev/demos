import { create } from "@moq/demo-ui/dom";
import type { Effect } from "@moq/signals";
import type { FleetController } from "./fleet.ts";
import type { Overlay } from "./overlay.ts";
import { nearest, projector, returns, type Scan } from "./scan.ts";

const colors = ["#69bcff99", "#28f5ff", "#ffcc42"];

export function drawRadar(canvas: HTMLCanvasElement, frame: Overlay, map: boolean) {
	const ctx = canvas.getContext("2d");
	if (!ctx) return;
	const yaw = map ? frame.yaw : 0;
	ctx.clearRect(0, 0, 192, 192);
	if (!map) {
		ctx.beginPath();
		ctx.arc(96, 96, 92, 0, 2 * Math.PI);
		ctx.fillStyle = "#071521cc";
		ctx.fill();
		ctx.fillStyle = "#fff";
		ctx.textAlign = "center";
		ctx.font = "bold 26px sans-serif";
		ctx.fillText("▲", 96, 84);
		ctx.fillText(frame.state, 96, 122);
	}
	const step = Math.PI / 6;
	ctx.lineWidth = map ? 20 : 12;
	for (const [i, distance] of frame.proximity.entries()) {
		const mid = i * step - Math.PI / 2 - yaw;
		ctx.beginPath();
		ctx.arc(96, 96, 80, mid - step * 0.43, mid + step * 0.43);
		ctx.strokeStyle = distance < 3 ? "#ff514d" : distance < 6 ? "#ffb531" : "#70e8ea88";
		ctx.stroke();
	}
}

export function drawYard(ctx: CanvasRenderingContext2D, scan?: Scan, frame?: Overlay) {
	if (scan) {
		returns(scan, (x, _, z, surface) => {
			ctx.fillStyle = colors[surface];
			ctx.fillRect(x - 0.15, z - 0.15, 0.3, 0.3);
		});
	}
	if (!frame) return;
	const [x, , z] = frame.origin;
	if (frame.path.length) {
		ctx.beginPath();
		ctx.moveTo(x, z);
		for (const [i, [a, , b]] of frame.path.entries()) {
			const next = frame.path[i + 1];
			if (next) ctx.quadraticCurveTo(a, b, (a + next[0]) / 2, (b + next[2]) / 2);
			else ctx.lineTo(a, b);
		}
		ctx.lineWidth = 1.2;
		ctx.strokeStyle = "#061828";
		ctx.stroke();
		ctx.lineWidth = 0.65;
		ctx.strokeStyle = frame.state === "yielding" ? "#ffb531" : "#51ffbf";
		ctx.stroke();
	}
}

export function ring(className: string) {
	return create("canvas", { width: 192, height: 192, className, attributes: { "aria-hidden": "true" } });
}

export function overlays(effect: Effect, controller: FleetController) {
	const points = create("canvas", {
		width: 1280,
		height: 720,
		hidden: true,
		className: "projection",
		attributes: { "aria-hidden": "true" },
	});
	const radar = ring("radar");
	effect.run((session) => {
		if (!session.get(controller.projection) || !session.get(controller.visible)) return;
		const ctx = points.getContext("2d");
		if (!ctx) return;
		const scans: Scan[] = [];
		let drawn: Scan | undefined;
		const clear = () => {
			points.hidden = true;
			drawn = undefined;
			scans.length = 0;
		};
		session.cleanup(clear);
		session.run((frame) => {
			const scan = frame.get(controller.scan);
			if (!scan) return clear();
			scans.push(scan);
			if (scans.length > 5) scans.shift();
			// A scan can arrive on either side of its RGB frame.
			frame.run((rgb) => {
				const scan = nearest(scans, rgb.get(controller.player.renderer.out.timestamp)?.asMicros(), drawn);
				if (scan === drawn) return;
				drawn = scan;
				points.hidden = !scan;
				if (!scan) return;
				const project = projector(scan, points.width, points.height);
				ctx.clearRect(0, 0, points.width, points.height);
				returns(scan, (x, y, z, surface) => {
					const pixel = project(x, y, z);
					if (!pixel) return;
					ctx.fillStyle = colors[surface];
					ctx.fillRect(pixel.left - 2, pixel.top - 2, 4, 4);
				});
			});
		});
	});
	effect.run((e) => {
		const frame = e.get(controller.overlay);
		radar.hidden = !frame;
		if (frame) drawRadar(radar, frame, false);
	});
	return [points, radar];
}
