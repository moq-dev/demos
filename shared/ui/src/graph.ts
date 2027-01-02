import type { Effect } from "@moq/signals";

/** Options for {@link graph}. */
export interface GraphOptions {
	/** Stroke/fill color for the line (any CSS color). */
	color?: string;
	/** Formats the latest value for the readout in the corner. */
	format?: (v: number) => string;
	/**
	 * Returns the resolved color, so that graphs sharing one need not each read the computed style.
	 *
	 * @internal
	 */
	resolveColor?: () => string;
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

// Plain CSS color literals never change with inherited host theme tokens.
const STATIC_COLOR =
	/^(?:#(?:[0-9a-f]{3}|[0-9a-f]{4}|[0-9a-f]{6}|[0-9a-f]{8})|(?:rgba?|hsla?|oklch|oklab|lab|lch)\([^)]*\))$/i;

/** Fallback alpha fade when the browser lacks CSS Color 5 relative color syntax (`rgb(from ...)`). */
function fallbackFade(resolved: string, alpha: number): string {
	const trimmed = resolved.trim();
	const hex = /^#([0-9a-f]{3}|[0-9a-f]{4}|[0-9a-f]{6}|[0-9a-f]{8})$/i.exec(trimmed);
	if (hex) {
		const raw = hex[1];
		const [r, g, b] =
			raw.length <= 4
				? [
						Number.parseInt(raw[0] + raw[0], 16),
						Number.parseInt(raw[1] + raw[1], 16),
						Number.parseInt(raw[2] + raw[2], 16),
					]
				: [
						Number.parseInt(raw.slice(0, 2), 16),
						Number.parseInt(raw.slice(2, 4), 16),
						Number.parseInt(raw.slice(4, 6), 16),
					];
		return `rgba(${r}, ${g}, ${b}, ${alpha})`;
	}
	const rgb = /^rgba?\(\s*([\d.]+)\s*[,\s]\s*([\d.]+)\s*[,\s]\s*([\d.]+)/i.exec(trimmed);
	if (rgb) return `rgba(${rgb[1]}, ${rgb[2]}, ${rgb[3]}, ${alpha})`;
	return "rgba(0, 0, 0, 0)";
}

function buildGradient(ctx: CanvasRenderingContext2D, resolved: string, h: number): CanvasGradient {
	const grad = ctx.createLinearGradient(0, 0, 0, h);
	try {
		grad.addColorStop(0, `rgb(from ${resolved} r g b / 0.33)`);
		grad.addColorStop(1, `rgb(from ${resolved} r g b / 0)`);
		return grad;
	} catch {
		const fallback = ctx.createLinearGradient(0, 0, 0, h);
		fallback.addColorStop(0, fallbackFade(resolved, 0.33));
		fallback.addColorStop(1, fallbackFade(resolved, 0));
		return fallback;
	}
}

/**
 * A rolling time-series sparkline. Samples scroll right-to-left and the area
 * under the line is filled with a fading gradient. Redraws are event-driven:
 * each `push` and any canvas resize triggers a repaint (no animation loop).
 */
export function graph(parent: Effect, title: string, opts?: GraphOptions): Graph {
	const color = opts?.color ?? "#4ade80";
	const dynamicColor = /\bvar\(/i.test(color) || !STATIC_COLOR.test(color.trim());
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

	// Fixed ring buffer; NaN represents a gap (undefined sample).
	const ring = new Float64Array(CAPACITY);
	ring.fill(Number.NaN);
	let head = 0;
	let count = 0;
	// Smoothed autoscale ceiling so the baseline doesn't jump every frame.
	let scale = 1;
	let lastText = "";
	let width = 0;
	let height = 0;
	let observed = false;
	let ctx: CanvasRenderingContext2D | null = null;
	let grad: CanvasGradient | undefined;
	let gradColor = "";
	let gradHeight = -1;

	const draw = () => {
		ctx ??= canvas.getContext("2d");
		if (!ctx) return;

		const dpr = window.devicePixelRatio || 1;
		let w = width;
		let h = height;
		if (!observed) {
			const rect = canvas.getBoundingClientRect();
			w = rect.width;
			h = rect.height;
			width = w;
			height = h;
		}
		const cw = Math.round(w * dpr);
		const ch = Math.round(h * dpr);
		if (canvas.width !== cw || canvas.height !== ch) {
			canvas.width = cw;
			canvas.height = ch;
		}

		ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
		ctx.clearRect(0, 0, w, h);

		if (w <= 0 || h <= 0) return;

		// Single pass over the ring to find peak and whether any sample is present.
		const start = count === CAPACITY ? head : 0;
		let peak = 0;
		let hasData = false;
		for (let i = 0; i < count; i++) {
			const v = ring[(start + i) % CAPACITY];
			if (Number.isFinite(v)) {
				hasData = true;
				if (v > peak) peak = v;
			}
		}

		// Target the rolling peak with headroom, eased to avoid jitter.
		const target = Math.max(1, peak * 1.2);
		scale += (target - scale) * 0.1;

		if (!hasData) return;

		const pad = 1;
		const usable = h - pad * 2;
		const invSpan = w / (CAPACITY - 1);
		const invScale = usable / scale;
		// Offset so the newest sample sits at the right edge.
		const offset = CAPACITY - count;

		// Let CSS resolve inherited theme aliases and fallbacks after mount,
		// including a host theme change between samples.
		const resolved = opts?.resolveColor?.() || (dynamicColor ? getComputedStyle(canvas).color : color);
		if (!grad || resolved !== gradColor || h !== gradHeight) {
			grad = buildGradient(ctx, resolved, h);
			gradColor = resolved;
			gradHeight = h;
		}
		ctx.strokeStyle = resolved;
		ctx.lineWidth = 1.5;
		ctx.lineJoin = "round";
		ctx.fillStyle = grad;

		let i = 0;
		while (i < count) {
			if (!Number.isFinite(ring[(start + i) % CAPACITY])) {
				i++;
				continue;
			}
			const runStart = i;
			while (i < count && Number.isFinite(ring[(start + i) % CAPACITY])) i++;
			const runEnd = i - 1;

			const left = (offset + runStart) * invSpan;
			const right = (offset + runEnd) * invSpan;
			const firstVal = ring[(start + runStart) % CAPACITY];
			const top = pad + usable - Math.min(firstVal, scale) * invScale;
			const lone = runStart === runEnd;
			const startX = lone ? left - 1 : left;

			// Fill polygon under the run; a lone reading forms a 1px rectangle down to h.
			ctx.beginPath();
			ctx.moveTo(startX, top);
			if (lone) {
				ctx.lineTo(left, top);
			} else {
				for (let k = runStart + 1; k <= runEnd; k++) {
					const v = ring[(start + k) % CAPACITY];
					ctx.lineTo((offset + k) * invSpan, pad + usable - Math.min(v, scale) * invScale);
				}
			}
			ctx.lineTo(right, h);
			ctx.lineTo(startX, h);
			ctx.closePath();
			ctx.fill();

			// Stroke the top edge of the run.
			ctx.beginPath();
			ctx.moveTo(startX, top);
			if (lone) {
				ctx.lineTo(left, top);
			} else {
				for (let k = runStart + 1; k <= runEnd; k++) {
					const v = ring[(start + k) % CAPACITY];
					ctx.lineTo((offset + k) * invSpan, pad + usable - Math.min(v, scale) * invScale);
				}
			}
			ctx.stroke();
		}
	};

	// Redraw when a new sample lands (the data rate is the frame rate for a
	// sparkline) and when the canvas is resized. No idle animation loop.
	const push = (v: number | undefined) => {
		const known = v !== undefined && Number.isFinite(v) ? Math.max(0, v) : undefined;
		ring[head] = known === undefined ? Number.NaN : known;
		head = (head + 1) % CAPACITY;
		if (count < CAPACITY) count++;
		const text = known === undefined ? "-" : (opts?.format?.(known) ?? known.toFixed(0));
		if (text !== lastText) {
			lastText = text;
			value.textContent = text;
		}
		draw();
	};

	if (typeof ResizeObserver !== "undefined") {
		const observer = new ResizeObserver((entries) => {
			const entry = entries[entries.length - 1];
			if (!entry) return;
			const nextW = entry.contentBoxSize?.[0]?.inlineSize ?? entry.contentRect.width;
			const nextH = entry.contentBoxSize?.[0]?.blockSize ?? entry.contentRect.height;
			const changed = !observed || nextW !== width || nextH !== height;
			observed = true;
			width = nextW;
			height = nextH;
			if (changed) draw();
		});
		observer.observe(canvas);
		parent.cleanup(() => observer.disconnect());
	}

	return { el, push };
}
