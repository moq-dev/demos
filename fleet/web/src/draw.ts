import { create } from "@moq/demo-ui/dom";
import type { Effect } from "@moq/signals";
import type { FleetController } from "./fleet.ts";
import type { Overlay } from "./overlay.ts";
import { MAX_POINTS, nearest, projectReturns, returns, type Scan } from "./scan.ts";

const colors = ["#69bcff99", "#28f5ff", "#ffcc42"];
const BUCKET_STRIDE = MAX_POINTS * 2;
const bucketCoords = new Float32Array(colors.length * BUCKET_STRIDE);
const bucketLengths = new Int32Array(colors.length);

function flushBuckets(ctx: CanvasRenderingContext2D, size: number) {
	for (let surface = 0; surface < colors.length; surface++) {
		const length = bucketLengths[surface];
		if (!length) continue;
		ctx.fillStyle = colors[surface];
		ctx.beginPath();
		const base = surface * BUCKET_STRIDE;
		for (let i = 0; i < length; i += 2) {
			ctx.rect(bucketCoords[base + i], bucketCoords[base + i + 1], size, size);
		}
		ctx.fill();
	}
}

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

export function drawYardScan(ctx: CanvasRenderingContext2D, scan: Scan) {
	bucketLengths.fill(0);
	returns(scan, (x, _, z, surface) => {
		const length = bucketLengths[surface];
		if (length >= BUCKET_STRIDE) return;
		const offset = surface * BUCKET_STRIDE + length;
		bucketCoords[offset] = x - 0.15;
		bucketCoords[offset + 1] = z - 0.15;
		bucketLengths[surface] = length + 2;
	});
	flushBuckets(ctx, 0.3);
}

export function drawYardOverlay(ctx: CanvasRenderingContext2D, frame: Overlay) {
	const [x, , z] = frame.origin;
	if (!frame.path.length) return;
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

export function drawYard(ctx: CanvasRenderingContext2D, scan?: Scan, frame?: Overlay) {
	if (scan) drawYardScan(ctx, scan);
	if (frame) drawYardOverlay(ctx, frame);
}

export function drawProjection(ctx: CanvasRenderingContext2D, scan: Scan, width: number, height: number) {
	ctx.clearRect(0, 0, width, height);
	bucketLengths.fill(0);
	projectReturns(scan, width, height, (left, top, surface) => {
		const length = bucketLengths[surface];
		if (length >= BUCKET_STRIDE) return;
		const offset = surface * BUCKET_STRIDE + length;
		bucketCoords[offset] = left - 2;
		bucketCoords[offset + 1] = top - 2;
		bucketLengths[surface] = length + 2;
	});
	flushBuckets(ctx, 4);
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
		let lastScan: Scan | undefined;
		let drawn: Scan | undefined;
		const clear = () => {
			points.hidden = true;
			lastScan = undefined;
			drawn = undefined;
			scans.length = 0;
		};
		session.cleanup(clear);
		session.run((frame) => {
			const scan = frame.get(controller.scan);
			const painted = frame.get(controller.player.renderer.out.timestamp)?.asMicros();
			if (!scan) return clear();
			if (scan !== lastScan) {
				lastScan = scan;
				scans.push(scan);
				if (scans.length > 5) scans.shift();
			}
			// A scan can arrive on either side of its RGB frame.
			const matched = nearest(scans, painted);
			if (matched === drawn) return;
			drawn = matched;
			points.hidden = !matched;
			if (!matched) return;
			drawProjection(ctx, matched, points.width, points.height);
		});
	});
	effect.run((e) => {
		const frame = e.get(controller.overlay);
		radar.hidden = !frame;
		if (frame) drawRadar(radar, frame, false);
	});
	return [points, radar];
}
