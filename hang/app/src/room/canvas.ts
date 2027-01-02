import * as Clock from "@moq/clock";
import { Effect, type Getter, Signal } from "@moq/signals";
import Settings from "../settings";
import { type Bounds, Vector } from "./geometry";
import { BackgroundRenderer } from "./gl/background";
import { Camera } from "./gl/camera";
import { GLContext } from "./gl/context";

/** The installed clock's time in the timebase requestAnimationFrame passes, so fades start in step with frames. */
export function timestamp(): DOMHighResTimeStamp {
	return Clock.now().since(Clock.Instant.ZERO).asMillis();
}

/** How long a tile or its video takes to fade in or out, in milliseconds. */
export const FADE = 300;

/** The opacity at `now` of something fading in while `active`, or out otherwise, since `since`. */
export function fade(active: boolean, since: DOMHighResTimeStamp, now: DOMHighResTimeStamp): number {
	const progress = Math.min(1, Math.max(0, (now - since) / FADE));
	return active ? progress : 1 - progress;
}

/** The room's canvas, which draws the background and every tile with WebGL2. */
export class Canvas {
	#canvas: HTMLCanvasElement;

	/** Whether this canvas can render with WebGL2. */
	readonly supported: boolean;

	/** The live WebGL2 context, unset while the browser has it lost or when unsupported. */
	readonly context = new Signal<GLContext | undefined>(undefined);

	#outage = new Signal<"lost" | "failed" | undefined>(undefined);

	/** Why nothing draws: the browser has the context `lost` and may restore it, or `failed` to. */
	readonly outage: Getter<"lost" | "failed" | undefined> = this.#outage;

	/** Report a renderer that could not rebuild after a context restore, keeping Reload available. */
	reportFailure(error: unknown): void {
		console.error("Failed to initialize the WebGL2 renderer", error);
		this.#outage.set("failed");
		this.context.set(undefined);
	}

	/**
	 * Draws over the background on demand; returns whether another animation frame is needed immediately.
	 * While unset, the background is drawn once instead of animated.
	 */
	readonly scene = new Signal<((now: DOMHighResTimeStamp) => boolean | undefined) | undefined>(undefined);

	readonly camera = new Camera();

	visible: Signal<boolean>;
	viewport: Signal<Vector>;
	/** The canvas's cached bounding rectangle in viewport coordinates, updated on resize and scroll. */
	readonly rect: Signal<DOMRect>;

	// Draws one frame now, while there is a context.
	#draw?: (now: DOMHighResTimeStamp) => void;
	// Schedules the next animation frame when dirty, while visible with a live scene.
	#schedule?: () => void;
	#dirty = false;

	#signals = new Effect();

	/** Request a redraw on the next animation frame when visible. */
	invalidate() {
		this.#dirty = true;
		this.#schedule?.();
	}

	get element() {
		return this.#canvas;
	}

	constructor(element: HTMLCanvasElement) {
		this.#canvas = element;

		this.visible = new Signal(false);
		this.viewport = new Signal(Vector.create(0, 0));
		this.rect = new Signal(this.#canvas.getBoundingClientRect());

		const refreshRect = () => this.#refreshRect();
		this.#signals.event(window, "scroll", refreshRect, { passive: true });
		this.#signals.event(window, "resize", refreshRect, { passive: true });

		const context = GLContext.create(this.#canvas, this.viewport);
		this.supported = context !== undefined;
		if (!context) return;
		this.context.set(context);

		// Every GPU object dies with a lost context, so drop it and build everything again once restored.
		this.#signals.event(this.#canvas, "webglcontextlost", (event) => {
			// Without this the browser never restores the context.
			event.preventDefault();
			this.context.set(undefined);
			this.#outage.set("lost");
		});
		this.#signals.event(this.#canvas, "webglcontextrestored", () => {
			const restored = GLContext.create(this.#canvas, this.viewport);
			this.context.set(restored);
			if (!restored) {
				console.error("WebGL2 context restored without a context");
				this.#outage.set("failed");
			}
		});

		let lastDpr: number | undefined;
		let lastSize: { inline: number; block: number } | undefined;
		const applySize = (inline: number, block: number) => {
			// Get device pixel dimensions using the user's configured ratio
			const dpr = Settings.render.scale.peek();

			// Always use contentBoxSize and multiply by our custom ratio
			// to ensure we respect the user's setting
			const width = inline * dpr;
			const height = block * dpr;

			const newWidth = Math.max(1, Math.floor(width));
			const newHeight = Math.max(1, Math.floor(height));

			// A fresh canvas already has a 300x150 backing store but no projection.
			const viewport = Vector.create(newWidth / dpr, newHeight / dpr);
			const current = this.viewport.peek();
			if (
				this.#canvas.width === newWidth &&
				this.#canvas.height === newHeight &&
				lastDpr === dpr &&
				current.x === viewport.x &&
				current.y === viewport.y
			)
				return;
			lastDpr = dpr;
			if (this.#canvas.width !== newWidth) this.#canvas.width = newWidth;
			if (this.#canvas.height !== newHeight) this.#canvas.height = newHeight;

			// Update WebGL viewport
			this.context.peek()?.resize(newWidth, newHeight);

			this.viewport.set(viewport);

			// Update camera projection
			this.camera.updateOrtho(viewport);

			// Resizing clears the canvas, so draw now to avoid a black flicker.
			this.#draw?.(timestamp());
		};

		const resize = (entries: ResizeObserverEntry[]) => {
			// Refresh cached layout rect before any backing-store writes.
			this.#refreshRect();
			for (const entry of entries) {
				lastSize = {
					inline: entry.contentBoxSize[0].inlineSize,
					block: entry.contentBoxSize[0].blockSize,
				};
				applySize(lastSize.inline, lastSize.block);
			}
		};

		const visible = () => {
			this.visible.set(document.visibilityState !== "hidden");
		};

		visible();

		// Set up ResizeObserver for canvas
		// Use content-box so we can apply our custom devicePixelRatio setting
		const resizeObserver = new ResizeObserver(resize);
		resizeObserver.observe(this.#canvas, { box: "content-box" });

		this.#signals.event(document, "visibilitychange", visible);

		// Trigger resize when devicePixelRatio setting changes using the last observed content box.
		this.#signals.watch(Settings.render.scale, () => {
			if (lastSize) applySize(lastSize.inline, lastSize.block);
		});

		this.#signals.cleanup(() => {
			resizeObserver.disconnect();
		});

		this.#signals.run(this.#runRender.bind(this));

		// Free the GPU context now instead of at garbage collection, since browsers cap live contexts.
		this.#signals.cleanup(() => {
			context.gl.getExtension("WEBGL_lose_context")?.loseContext();
		});
	}

	#refreshRect() {
		const next = this.#canvas.getBoundingClientRect();
		const prev = this.rect.peek();
		if (prev.left === next.left && prev.top === next.top && prev.width === next.width && prev.height === next.height) {
			return;
		}
		this.rect.set(next);
	}

	#runRender(effect: Effect) {
		const context = effect.get(this.context);
		if (!context) return;
		effect.cleanup(() => context.close());

		let background: BackgroundRenderer;
		try {
			background = new BackgroundRenderer(context);
		} catch (error) {
			this.reportFailure(error);
			return;
		}
		this.#outage.set(undefined);
		effect.cleanup(() => background.close());

		effect.run((effect) => {
			// Only render the canvas when it's visible.
			if (!effect.get(this.visible)) return;

			const scene = effect.get(this.scene);
			const draw = (now: DOMHighResTimeStamp): boolean => {
				const spatial = Settings.layout.peek() === "spatial";
				context.clear(spatial);
				if (spatial) background.render(now);
				const active = scene?.(now);
				return spatial || active === true;
			};

			// Without a scene, redraw the still background only on resize or layout changes.
			if (!scene) {
				this.#draw = (now) => {
					draw(now);
				};
				effect.cleanup(() => {
					this.#draw = undefined;
				});
				effect.get(Settings.layout);
				draw(timestamp());
				return;
			}

			let frame: number | undefined;
			let drawing = false;
			const schedule = () => {
				if (drawing || frame !== undefined) return;
				frame = requestAnimationFrame(render);
			};
			const step = (now: DOMHighResTimeStamp) => {
				this.#dirty = false;
				drawing = true;
				// In spatial mode, keep the loop alive across a transient draw error instead of parking.
				let active = Settings.layout.peek() === "spatial";
				try {
					active = draw(now);
				} catch (err) {
					console.error("render error", err);
				} finally {
					drawing = false;
				}
				if (active || this.#dirty) {
					schedule();
				} else if (frame !== undefined) {
					cancelAnimationFrame(frame);
					frame = undefined;
				}
			};
			const render = (now: DOMHighResTimeStamp) => {
				frame = undefined;
				step(now);
			};

			this.#draw = step;
			this.#schedule = schedule;
			effect.cleanup(() => {
				this.#draw = undefined;
				this.#schedule = undefined;
				if (frame !== undefined) cancelAnimationFrame(frame);
				frame = undefined;
			});

			// Redraw immediately on enter and whenever the layout switches (e.g., spatial <-> grid/speaker).
			effect.watch(Settings.layout, schedule);
		});
	}

	get fullscreenEnabled() {
		return document.fullscreenEnabled && typeof document.documentElement.requestFullscreen === "function";
	}

	toggleFullscreen() {
		if (!this.fullscreenEnabled) return;
		// Even a supported request can be denied. Only fullscreenchange updates the button.
		const change = document.fullscreenElement
			? document.exitFullscreen()
			: document.documentElement.requestFullscreen();
		change.catch(() => {});
	}

	relative(x: number, y: number): Vector {
		const rect = this.rect.peek();
		const viewport = this.viewport.peek();

		if (!viewport.area() || !rect.width || !rect.height) return new Vector(0, 0);

		// Convert from page coordinates to canvas coordinates
		// Account for both position offset and scaling
		const pageX = x - rect.left;
		const pageY = y - rect.top;

		// Scale from displayed size to internal canvas size
		const canvasX = (pageX / rect.width) * viewport.x;
		const canvasY = (pageY / rect.height) * viewport.y;

		return Vector.create(canvasX, canvasY);
	}

	/** Where `bounds`, in canvas coordinates, sits on the page. */
	page(bounds: Bounds, rect = this.rect.peek()): DOMRect {
		const viewport = this.viewport.peek();
		if (!viewport.area() || !rect.width || !rect.height) return new DOMRect(rect.left, rect.top, 0, 0);
		const scaleX = rect.width / viewport.x;
		const scaleY = rect.height / viewport.y;
		return new DOMRect(
			bounds.position.x * scaleX + rect.left,
			bounds.position.y * scaleY + rect.top,
			bounds.size.x * scaleX,
			bounds.size.y * scaleY,
		);
	}

	close() {
		this.#signals.close();
	}
}
