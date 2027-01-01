import type { Effect } from "@moq/signals";

/** Options for {@link graph}. */
export interface GraphOptions {
	/** Stroke/fill color for the line (any CSS color). */
	color?: string;
	/** Formats the latest value for the readout in the corner. */
	format?: (v: number) => string;
}

/** A sparkline created by {@link graph}. */
export interface Graph {
	/** The root element to mount. */
	el: HTMLElement;
	/** Append a sample. Pass undefined to record a gap, which breaks the line. */
	push(value: number | undefined): void;
}

// Samples of history retained; older ones scroll off the left.
const CAPACITY = 120;

/**
 * A rolling time-series sparkline. Samples scroll right-to-left and the area
 * under the line is filled with a fading gradient. Redraws are event-driven:
 * each `push` and any canvas resize triggers a repaint (no animation loop).
 */
export function graph(parent: Effect, title: string, opts?: GraphOptions): Graph {
	const color = opts?.color ?? "#4ade80";
	const el = document.createElement("div");
	el.className = "graph";

	const header = document.createElement("div");
	header.className = "graph-header";
	const label = document.createElement("span");
	label.className = "graph-label";
	label.textContent = title;
	const value = document.createElement("span");
	value.className = "graph-value";
	value.style.color = color;
	header.append(label, value);

	const canvas = document.createElement("canvas");
	canvas.className = "graph-canvas";
	canvas.style.color = color;

	el.append(header, canvas);

	const samples: (number | undefined)[] = [];
	// Smoothed autoscale ceiling so the baseline doesn't jump every frame.
	let scale = 1;

	const draw = () => {
		const ctx = canvas.getContext("2d");
		if (ctx) {
			const dpr = window.devicePixelRatio || 1;
			const rect = canvas.getBoundingClientRect();
			const w = rect.width;
			const h = rect.height;
			const cw = Math.round(w * dpr);
			const ch = Math.round(h * dpr);
			if (canvas.width !== cw || canvas.height !== ch) {
				canvas.width = cw;
				canvas.height = ch;
			}

			ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
			ctx.clearRect(0, 0, w, h);

			if (w > 0 && h > 0) {
				// Target the rolling peak with headroom.
				const peak = Math.max(0, ...samples.filter((v) => v !== undefined));
				const target = Math.max(1, peak * 1.2);
				// Ease toward the target to avoid jitter.
				scale += (target - scale) * 0.1;

				const pad = 1;
				const usable = h - pad * 2;
				const x = (i: number) => (i / (CAPACITY - 1)) * w;
				const y = (v: number) => pad + usable - (Math.min(v, scale) / scale) * usable;

				// Offset so the newest sample sits at the right edge.
				const offset = CAPACITY - samples.length;

				// Runs of consecutive readings. A missing one ends the run.
				const runs: [number, number][][] = [];
				samples.forEach((v, i) => {
					if (v === undefined) return;
					const point: [number, number] = [x(offset + i), y(v)];
					if (i > 0 && samples[i - 1] !== undefined) runs.at(-1)?.push(point);
					else runs.push([point]);
				});

				if (runs.length) {
					// Let CSS resolve inherited theme aliases and fallbacks after mount,
					// including a host theme change between samples.
					const resolved = getComputedStyle(canvas).color;
					ctx.strokeStyle = resolved;
					ctx.lineWidth = 1.5;
					ctx.lineJoin = "round";
					const grad = ctx.createLinearGradient(0, 0, 0, h);
					grad.addColorStop(0, `rgb(from ${resolved} r g b / 0.33)`);
					grad.addColorStop(1, `rgb(from ${resolved} r g b / 0)`);
					ctx.fillStyle = grad;

					for (const run of runs) {
						const [[left, top]] = run;
						const [right] = run[run.length - 1];
						const line = () => {
							ctx.beginPath();
							// A lone reading has no neighbor to join, so give it a pixel of its own.
							ctx.moveTo(run.length > 1 ? left : left - 1, top);
							for (const point of run.length > 1 ? run.slice(1) : run) ctx.lineTo(...point);
						};
						line();
						ctx.lineTo(right, h);
						ctx.lineTo(left, h);
						ctx.closePath();
						ctx.fill();
						line();
						ctx.stroke();
					}
				}
			}
		}
	};

	// Redraw when a new sample lands (the data rate is the frame rate for a
	// sparkline) and when the canvas is resized. No idle animation loop.
	const push = (v: number | undefined) => {
		const known = v !== undefined && Number.isFinite(v) ? v : undefined;
		samples.push(known === undefined ? undefined : Math.max(0, known));
		while (samples.length > CAPACITY) samples.shift();
		value.textContent = known === undefined ? "-" : (opts?.format?.(known) ?? known.toFixed(0));
		draw();
	};

	if (typeof ResizeObserver !== "undefined") {
		const observer = new ResizeObserver(() => draw());
		observer.observe(canvas);
		parent.cleanup(() => observer.disconnect());
	}

	return { el, push };
}
