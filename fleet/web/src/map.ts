import { type Instant, now } from "@moq/clock";
import { create } from "@moq/demo-ui/dom";
import { type Effect, Signal } from "@moq/signals";
import { drawYard } from "./draw.ts";
import type { FleetController } from "./fleet.ts";
import { svg } from "./icons.ts";
import type { FleetAgent } from "./schemas.ts";
import bounds from "./yard_aerial.json";
import yard from "./yard_layout.json";

const { minX, maxX, minZ, maxZ } = yard.bounds;
const width = maxX - minX;
const height = maxZ - minZ;
type Point = { x: number; z: number; yaw: number };

/** Godot +Z points down the map, positive yaw turns left. Units are metres throughout. */
export function project({ x, z, yaw }: Point) {
	return {
		left: (100 * (Math.max(minX, Math.min(maxX, x)) - minX)) / width,
		top: (100 * (Math.max(minZ, Math.min(maxZ, z)) - minZ)) / height,
		angle: -Math.atan2(Math.sin(yaw), Math.cos(yaw)),
	};
}

type Position = ReturnType<typeof project>;
export function interpolate(a: Position, b: Position, t: number): Position {
	const turn = b.angle - a.angle;
	return {
		left: a.left + (b.left - a.left) * t,
		top: a.top + (b.top - a.top) * t,
		angle: a.angle + Math.atan2(Math.sin(turn), Math.cos(turn)) * t,
	};
}

export function decodeBase64(data: string): Uint8Array<ArrayBuffer> {
	const binary = atob(data);
	const bytes = new Uint8Array(binary.length);
	for (let i = 0; i < binary.length; i++) bytes[i] = binary.charCodeAt(i);
	return bytes;
}

// Decode the bundled bytes directly. An <image> URL would need the host to allow
// data: or blob: in img-src. Keep the complete vector yard until decoding succeeds.
async function underlay(drawing: SVGSVGElement) {
	const aerial = new URL("./yard_aerial.webp?inline", import.meta.url);
	if (aerial.protocol !== "data:") return;
	const encoded = aerial.pathname.split(",")[1];
	if (!encoded) return;
	const bytes = decodeBase64(encoded);
	const bitmap = await createImageBitmap(new Blob([bytes], { type: "image/webp" }));
	try {
		if (!drawing.isConnected) return;
		// Keep the canvas outside SVG. WebKit can lose the viewBox transform
		// for a translucent canvas in a foreignObject.
		const canvas = create("canvas", {
			className: "aerial",
			width: bitmap.width,
			height: bitmap.height,
			attributes: { "aria-hidden": "true" },
			style: {
				left: `${(100 * (bounds.minX - minX)) / width}%`,
				top: `${(100 * (bounds.minZ - minZ)) / height}%`,
				width: `${(100 * (bounds.maxX - bounds.minX)) / width}%`,
				height: `${(100 * (bounds.maxZ - bounds.minZ)) / height}%`,
			},
		});
		const context = canvas.getContext("2d");
		if (!context) return;
		context.drawImage(bitmap, 0, 0);
		drawing.before(canvas);
	} finally {
		bitmap.close();
	}
}

function backdrop() {
	const drawing = svg("svg", { viewBox: `${minX} ${minZ} ${width} ${height}`, "aria-hidden": "true" });
	const block = (kind: string, [w, , h]: number[], [x, , z]: number[]) =>
		drawing.append(svg("rect", { class: kind, x: x - w / 2, y: z - h / 2, width: w, height: h }));
	block("apron", yard.apron.size, yard.apron.center);
	for (const box of yard.boxes) for (const center of box.centers) block(box.kind, box.size, center);
	for (const row of yard.posts)
		for (const x of row.xs) drawing.append(svg("circle", { class: row.kind, cx: x, cy: row.z, r: row.radius + 0.16 }));
	for (const [
		name,
		{
			rect: [x, z, right, bottom],
			radius,
		},
	] of Object.entries(yard.lanes)) {
		if (!Object.entries(yard.agents).some(([id, agent]) => agent.lane === name && !id.startsWith("drone"))) continue;
		const lane = { x, y: z, width: right - x, height: bottom - z, rx: radius, fill: "none" };
		const road = name === "outer" || name === "inner";
		drawing.append(svg("rect", { ...lane, class: road ? "road" : "aisle" }), svg("rect", { ...lane, class: "paint" }));
	}
	const scale = svg("g", { transform: `translate(${minX + 2} ${minZ + 3})` });
	const distance = svg("text", { x: 11, y: 0.8, "font-size": 2.5, fill: "currentColor" });
	distance.textContent = "10 m";
	scale.append(
		svg("path", { d: "M0 -1V0H10V-1", fill: "none", stroke: "currentColor", "stroke-width": 0.45 }),
		distance,
	);
	drawing.append(scale);
	return drawing;
}

type Motion = { from: Position; to: Position; start: Instant };
function sample({ from, to, start }: Motion, time: Instant) {
	const fraction = (time.since(start).asMillis() * 30) / 1000;
	return fraction >= 1 ? to : interpolate(from, to, fraction);
}

function place(marker: HTMLElement, position: Position) {
	marker.style.left = `${position.left}%`;
	marker.style.top = `${position.top}%`;
	marker.classList.toggle("upper", position.top > 80);
	marker.classList.toggle("west", position.left < 12);
	marker.classList.toggle("east", position.left > 88);
	marker.style.setProperty("--angle", `${position.angle}rad`);
}

/** One frame callback for the moving markers, parked after the last 30 Hz interval. */
export class Yard {
	readonly element = create("div", { className: "yard", style: { aspectRatio: `${width} / ${height}` } });
	readonly #motions = new Map<HTMLElement, Motion>();
	#frames?: Effect;
	#pending = false;

	constructor(effect: Effect, controller: FleetController) {
		const drawing = backdrop();
		const scale = 12;
		const sweep = create("canvas", {
			className: "sweep",
			width: width * scale,
			height: height * scale,
			hidden: true,
			attributes: { "aria-hidden": "true" },
		});
		this.element.append(drawing, sweep);
		let decodingStarted = false;
		const visible = new Signal(false);
		const observer = new IntersectionObserver((entries) => visible.set(entries[entries.length - 1].isIntersecting));
		observer.observe(this.element);
		effect.cleanup(() => observer.disconnect());
		const hidden = new Signal(document.hidden);
		effect.event(document, "visibilitychange", () => hidden.set(document.hidden));
		effect.run((inner) => {
			if (!inner.get(visible) || inner.get(hidden)) return;
			if (!decodingStarted) {
				decodingStarted = true;
				void underlay(drawing).catch(() => {
					// The vector map also works without WebP or bitmap support.
				});
			}
			inner.run((frame) => {
				const scan = frame.get(controller.scan);
				const overlay = frame.get(controller.overlay);
				sweep.hidden = !scan && !overlay;
				if (sweep.hidden) return;
				const ctx = sweep.getContext("2d");
				if (!ctx) return;
				ctx.setTransform(scale, 0, 0, scale, -minX * scale, -minZ * scale);
				ctx.clearRect(minX, minZ, width, height);
				drawYard(ctx, scan, overlay);
			});
			this.#frames = inner;
			inner.cleanup(() => {
				sweep.hidden = true;
				this.#frames = undefined;
				this.#pending = false;
				for (const [marker, motion] of this.#motions) {
					motion.from = motion.to;
					place(marker, motion.to);
				}
			});
		});
	}

	move(marker: HTMLElement, pose: FleetAgent["pose"]) {
		const to = project(pose);
		const last = this.#motions.get(marker);
		if (last && last.to.left === to.left && last.to.top === to.top && last.to.angle === to.angle) return;
		const start = now();
		const from = last && this.#frames ? sample(last, start) : to;
		this.#motions.set(marker, { from, to, start });
		if (from === to) place(marker, to);
		else this.#schedule();
	}

	remove(marker: HTMLElement) {
		this.#motions.delete(marker);
		marker.remove();
	}

	#schedule() {
		if (this.#pending || !this.#frames) return;
		this.#pending = true;
		this.#frames.animate(() => {
			this.#pending = false;
			const time = now();
			for (const [marker, motion] of this.#motions) {
				if (motion.from === motion.to) continue;
				const position = sample(motion, time);
				place(marker, position);
				if (position === motion.to) motion.from = motion.to;
				else this.#schedule();
			}
		});
	}
}
