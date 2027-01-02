import * as Clock from "@moq/clock";
import { Effect, Signal } from "@moq/signals";
import Settings from "../settings";
import { ringVisible } from "./audio";
import { Broadcast, type BroadcastSource } from "./broadcast";
import { type Canvas, FADE } from "./canvas";
import { Cursor } from "./cursor";
import { Debug } from "./debug";
import * as Demo from "./demo";
import { Bounds, Vector } from "./geometry";
import * as Gesture from "./gesture";
import { AudioRenderer } from "./gl/audio";
import { BorderRenderer } from "./gl/border";
import { BroadcastRenderer } from "./gl/broadcast";
import type { GLContext } from "./gl/context";
import { grid, type Slot, Speaker, stage } from "./layout";
import type { HangLocalSource } from "./local";
import { LIVE_EXPIRY, type Point, type Position } from "./metadata";
import { translation } from "./peers";
import * as Physics from "./physics";

// Audio analyser polling cadence when decoupled from the WebGL render loop, matching Audio's 60 Hz smoothing.
const AUDIO_INTERVAL = Clock.Duration.millis(1000 / 60);

// The tiles laid out in the room: their order, physics, and drag and touch input.
export class Space {
	// All of the broadcasts stored in z-index order.
	ordered = new Signal<Broadcast[]>([]);

	// A lookup of broadcasts by path.
	lookup = new Map<string, Broadcast>();

	// Incremented only when tiles join or leave, decoupling layout and room scale from z-order changes.
	#membership = new Signal(0);

	// The broadcasts that have been closed and are fading away.
	#rip: Broadcast[] = [];

	canvas: Canvas;

	/** Canvas space between the room header and controls, once measured. */
	readonly area = new Signal<Bounds | undefined>(undefined);
	#speaker = new Signal<Broadcast | undefined>(undefined);
	#activity = new Speaker<Broadcast>();

	#hovering: Broadcast | undefined = undefined;
	#stack = new Gesture.Stack();
	#gesture: Gesture.Gesture<Broadcast>;
	readonly #canDrag: boolean;
	// Where the mouse is over the canvas, in room coordinates, streamed to peers each frame.
	#pointer?: Point;

	#scale = new Signal<number>(1.0);

	// WebGL renderers for the live context.
	#renderers?: Renderers;

	#stepper = new Physics.Stepper();
	#inFrame = false;
	#flushScheduled = false;
	// True while the decoupled audio timer is driving tile.audio.tick() and Speaker.update().
	#audioPolling = false;

	#signals = new Effect();

	constructor(canvas: Canvas, options?: { canDrag?: boolean }) {
		this.canvas = canvas;
		this.#canDrag = options?.canDrag ?? true;
		this.#gesture = new Gesture.Gesture({
			ordered: this.ordered,
			joined: this.lookup,
			viewport: canvas.viewport,
			stack: this.#stack,
			canDrag: this.#canDrag,
		});

		this.#signals.run(this.#runRenderers.bind(this));
		this.#signals.run(this.#runAudio.bind(this));

		this.#signals.run(this.#arrange.bind(this));
		this.#signals.event(canvas.element, "mousemove", this.#onMouseMove.bind(this));
		this.#signals.event(canvas.element, "mouseleave", this.#onMouseLeave.bind(this));
		this.#signals.run((effect) => {
			if (effect.get(Settings.layout) !== "spatial") {
				this.#pointer = undefined;
				this.#release(this.#gesture.touchCancel());
				document.body.style.cursor = "default";
				this.#stream();
				// Spatial departures must not linger on top of a rearranged grid.
				for (const tile of this.#rip) tile.close();
				this.#rip = [];
				this.#rest();
				return;
			}
			this.#spatialInput(effect);
		});

		this.#signals.run(this.#runScale.bind(this));

		// Re-place all tile overlays in one batched pass whenever canvas geometry or usable area changes.
		this.#signals.run((effect) => {
			effect.get(this.canvas.viewport);
			effect.get(this.canvas.rect);
			effect.get(this.area);
			for (const tile of this.lookup.values()) tile.markOverlaysDirty();
			for (const tile of this.#rip) tile.markOverlaysDirty();
			this.#flushOverlays();
		});

		// No local tile in an empty watch room. Rest the canvas until the first participant or demo.
		this.#signals.cleanup(() => this.canvas.scene.set(undefined));

		// End any drag that a hidden or lost canvas can no longer draw.
		this.#signals.run((effect) => {
			if (effect.get(this.canvas.visible) && effect.get(this.canvas.context)) return;
			this.#pointer = undefined;
			this.#release(this.#gesture.touchCancel());
			this.#stream();
		});
	}

	/** Keep the layout and overlays in canvas coordinates even when only the render scale changes. */
	measure(stage: HTMLElement, toolbar: HTMLElement) {
		const update = () => {
			const rect = stage.getBoundingClientRect();
			const top = this.canvas.relative(rect.left, rect.top);
			const bottom = this.canvas.relative(rect.right, toolbar.getBoundingClientRect().top);
			// Even when the header consumes the stage, overlays still need the toolbar edge.
			top.y = Math.min(top.y, bottom.y);
			const size = bottom.sub(top);
			const next = size.x > 0 ? new Bounds(top, size) : undefined;
			const prev = this.area.peek();
			if (prev === next || (prev && next && sameBounds(prev, next))) return;
			this.area.set(next);
		};
		const observer = new ResizeObserver(update);
		observer.observe(stage);
		observer.observe(toolbar);
		const stopViewport = this.canvas.viewport.watch(update);
		const stopRect = this.canvas.rect.watch(update);
		return () => {
			stopViewport();
			stopRect();
			observer.disconnect();
		};
	}

	#spatialInput(effect: Effect) {
		const canvas = this.canvas;
		effect.event(canvas.element, "mousedown", this.#onMouseDown.bind(this));
		// Releasing the button and leaving the canvas both end a drag.
		effect.event(canvas.element, "mouseup", this.#onMouseUp.bind(this));
		effect.event(canvas.element, "wheel", this.#onMouseWheel.bind(this), { passive: false });

		// lib.dom marks the touch handlers optional, which hides their event type from `Effect.event`.
		const touch = canvas.element as HTMLCanvasElement &
			Required<Pick<GlobalEventHandlers, "ontouchstart" | "ontouchmove" | "ontouchend" | "ontouchcancel">>;
		effect.event(touch, "touchstart", this.#onTouchStart.bind(this), { passive: false });
		effect.event(touch, "touchmove", this.#onTouchMove.bind(this), { passive: false });
		effect.event(touch, "touchend", this.#onTouchEnd.bind(this), { passive: false });
		effect.event(touch, "touchcancel", this.#onTouchCancel.bind(this), { passive: false });
	}

	#arrange(effect: Effect) {
		const mode = effect.get(Settings.layout);
		if (mode !== "speaker") this.#activity.update(undefined);
		if (mode === "spatial") {
			for (const tile of this.lookup.values()) tile.slot.set(undefined);
			return;
		}
		// Chat, device changes and dragging raise a tile. Keep the grid in stable join order.
		effect.get(this.#membership);
		const tiles = [...this.lookup.values()];

		const viewport = effect.get(this.canvas.viewport);
		const measured = effect.get(this.area);
		const area =
			measured && measured.size.x > 0 && measured.size.y > 0 ? measured : new Bounds(new Vector(0, 0), viewport);
		if (!tiles.length || !area.area()) return;
		const aspects = tiles.map((tile) => {
			const size = effect.get(tile.video.targetSize);
			return size.y > 0 ? size.x / size.y : 1;
		});
		let slots: Slot[];
		if (mode === "grid") {
			slots = grid(area, aspects);
		} else {
			const speaker = effect.get(this.#speaker);
			// Most recent share wins, with the last speaker ready to return when it ends.
			const focus =
				tiles.findLast((tile) => tile.screen) ??
				speaker ??
				tiles.find((tile) => tile.source.role === "watch" && tile.path !== Demo.PATH) ??
				tiles.find((tile) => tile.source.role === "watch") ??
				tiles[0];
			slots = stage(area, aspects, tiles.indexOf(focus));
		}
		tiles.forEach((tile, i) => {
			const nextSlot = slots[i];
			const prevSlot = tile.slot.peek();
			if (!prevSlot || prevSlot.strip !== nextSlot.strip || !sameBounds(prevSlot.bounds, nextSlot.bounds)) {
				tile.slot.set(nextSlot);
			}
			if (!sameBounds(tile.bounds.peek(), nextSlot.bounds)) {
				tile.bounds.set(nextSlot.bounds);
			}
			tile.velocity.x = 0;
			tile.velocity.y = 0;
			tile.deform.reset();
			if (tile.source.role === "watch") tile.source.audio.pan.set(0);
		});
		this.canvas.invalidate();
	}

	#runRenderers(effect: Effect) {
		const context = effect.get(this.canvas.context);
		if (!context) return;

		let renderers: Renderers;
		try {
			renderers = new Renderers(context);
		} catch (error) {
			this.canvas.reportFailure(error);
			return;
		}
		this.#renderers = renderers;
		this.canvas.invalidate();
		effect.cleanup(() => {
			this.#renderers = undefined;
			renderers.close();
		});
	}

	// Sample AnalyserNodes and update active-speaker state off the WebGL rAF loop so parking rAF
	// in camera-off grid/speaker layouts never stalls active-speaker switching or the mic meter.
	#runAudio(effect: Effect) {
		if (!effect.get(this.canvas.visible)) return;
		const tiles = effect.get(this.ordered);
		const active = tiles.some((tile) => effect.get(tile.audio.active));
		const hasDecaying = () => {
			for (const tile of this.lookup.values()) {
				if (tile.audio.volume > 0) return true;
			}
			return false;
		};
		if (!active && !hasDecaying()) return;

		this.#audioPolling = true;
		effect.cleanup(() => {
			this.#audioPolling = false;
		});

		const poll = () => {
			if (this.#sampleAudio()) this.canvas.invalidate();
			if (active || hasDecaying()) effect.timer(poll, AUDIO_INTERVAL);
			else this.#audioPolling = false;
		};
		effect.timer(poll, AUDIO_INTERVAL);
	}

	#sampleAudio(): boolean {
		const mode = Settings.layout.peek();
		let ringChanged = false;
		let loudest: Broadcast | undefined;
		for (const tile of this.#rip) tile.audio.tick();
		for (const tile of this.lookup.values()) {
			const border = tile.border;
			const hadRing = ringVisible(tile.audio.volume, tile.opacity, border);
			tile.audio.tick();
			const hasRing = ringVisible(tile.audio.volume, tile.opacity, border);
			if (hasRing || hadRing) ringChanged = true;
			if (mode !== "speaker" || tile.screen || tile.path === Demo.PATH) continue;
			if (tile.source.role !== "watch" || tile.source.muted.peek()) continue;
			if (tile.audio.volume > (loudest?.audio.volume ?? 0.0125)) loudest = tile;
		}
		if (mode === "speaker") {
			const speaker = this.#activity.update(loudest);
			if (speaker && speaker !== this.#speaker.peek()) this.#speaker.set(speaker);
		} else {
			this.#activity.update(undefined);
		}
		return ringChanged;
	}

	#onMouseDown(e: MouseEvent) {
		if (!this.#canDrag) return;
		const broadcast = this.#gesture.down(this.canvas.relative(e.clientX, e.clientY));
		if (broadcast) document.body.style.cursor = Gesture.locked(broadcast) ? "not-allowed" : "grabbing";
	}

	#onMouseUp(e: MouseEvent) {
		this.#release(this.#gesture.up());
		this.#hover(this.#gesture.at(this.canvas.relative(e.clientX, e.clientY)));
	}

	#onMouseLeave() {
		this.#pointer = undefined;
		this.#release(this.#gesture.up());
		document.body.style.cursor = "default";
	}

	// Leaving the canvas ends hover even when no tile was held.
	#release(tile: Broadcast | undefined) {
		this.#hover(undefined);
		if (tile) document.body.style.cursor = "default";
	}

	#onMouseMove(e: MouseEvent) {
		const mouse = this.canvas.relative(e.clientX, e.clientY);
		if (Settings.layout.peek() !== "spatial") {
			this.#hover(this.#gesture.at(mouse));
			return;
		}
		const viewport = this.canvas.viewport.peek();
		// Before the first resize the viewport is empty, and dividing by it would publish NaN.
		this.#pointer =
			viewport.x > 0 && viewport.y > 0 ? { x: mouse.x / viewport.x - 0.5, y: mouse.y / viewport.y - 0.5 } : undefined;
		if (this.#gesture.move(mouse)) return;

		const broadcast = this.#gesture.at(mouse);
		if (broadcast) {
			this.#hover(broadcast);
			document.body.style.cursor = this.#canDrag && !Gesture.locked(broadcast) ? "grab" : "default";
		} else {
			this.#hover(undefined);
			document.body.style.cursor = "default";
		}
	}

	#onMouseWheel(e: WheelEvent) {
		const mouse = this.canvas.relative(e.clientX, e.clientY);
		const dragging = this.#gesture.dragging;

		const broadcast = this.#gesture.wheel(mouse, e.deltaY);
		// Not over a broadcast, so let the page scroll.
		if (!broadcast) return;

		if (!dragging) this.#hover(broadcast);
		e.preventDefault();

		if (e.deltaY > 0) {
			document.body.style.cursor = "zoom-out";
		} else if (e.deltaY < 0) {
			document.body.style.cursor = "zoom-in";
		}
	}

	// Only fingers that began on the canvas count, not one holding a control over it.
	#onTouchStart(e: TouchEvent) {
		if (this.#gesture.touchStart(this.#fingers(e.targetTouches))) e.preventDefault();
	}

	#onTouchMove(e: TouchEvent) {
		if (this.#gesture.touchMove(this.#fingers(e.targetTouches))) e.preventDefault();
	}

	#onTouchEnd(e: TouchEvent) {
		const ended = Array.from(e.changedTouches, (touch) => touch.identifier);
		this.#release(this.#gesture.touchEnd(ended, this.#fingers(e.targetTouches)));

		// Cancel the last finger's lift even when no tile was held, so a tap on the canvas sends no emulated mouse
		// events: they would leave a ghost cursor for peers. Scrolling has started by then, which cancels nothing.
		if (e.targetTouches.length === 0 && e.cancelable) e.preventDefault();
	}

	#onTouchCancel() {
		this.#release(this.#gesture.touchCancel());
	}

	#fingers(touches: TouchList): Gesture.Touch[] {
		return Array.from(touches, (touch) => ({
			id: touch.identifier,
			point: this.canvas.relative(touch.clientX, touch.clientY),
		}));
	}

	// Show the name and volume control of the broadcast under the pointer, if any.
	#hover(broadcast: Broadcast | undefined) {
		if (this.#hovering === broadcast) return;
		this.#hovering?.name.setHovering(false);
		this.#hovering?.volume?.setHovering(false);
		this.#hovering = broadcast;
		broadcast?.name.setHovering(true);
		broadcast?.volume?.setHovering(true);
	}

	/** Add a tile for `source` under `id`, which must be new. */
	add<T extends BroadcastSource>(id: string, source: T, screen = false): Broadcast<T> {
		if (this.lookup.has(id)) {
			throw new Error(`broadcast already exists: ${id}`);
		}

		const broadcast = new Broadcast({
			path: id,
			source,
			screen,
			canvas: this.canvas,
			area: this.area,
			scale: this.#scale,
			onOverlayDirty: () => this.#scheduleOverlayFlush(),
		});

		// Put new broadcasts on top of the stack.
		// NOTE: This is not sent over the network.
		this.#stack.push(broadcast.z);

		const debug = new Debug(broadcast);
		broadcast.signals.cleanup(() => debug.close());

		this.lookup.set(id, broadcast);
		this.#membership.update((n) => n + 1);

		// Append the broadcast; the effect below keeps the list sorted by z-index.
		this.ordered.update((prev) => [...prev, broadcast]);
		if (!this.canvas.scene.peek()) this.canvas.scene.set(this.#frame.bind(this));
		this.canvas.invalidate();
		broadcast.signals.watch(broadcast.bounds, () => this.canvas.invalidate());

		// Resort the broadcasts when the z-index changes.
		broadcast.signals.run((effect) => {
			// Get our z-index so we resort when it changes.
			const z = effect.get(broadcast.z);
			if (z > this.#stack.top) {
				// Save the higher z-index so we can use it for new broadcasts.
				this.#stack.top = z;
			}

			// Sorts in place, so mutate to notify.
			this.ordered.mutate((ordered) =>
				ordered.sort(
					// Peek at the other broadcasts' z-index to avoid re-sorting every time.
					(a, b) => a.z.peek() - b.z.peek(),
				),
			);
			this.canvas.invalidate();
		});

		if (source.role === "publish") {
			// When the media source changes, bump the z-index to the highest known value.
			broadcast.signals.run((effect) => {
				if (!effect.get(source.enabled)) return;
				if (!effect.get(source.video.source) && !effect.get(source.audio.source)) return;

				this.#stack.push(broadcast.z);
			});
		}

		broadcast.signals.run((effect) => {
			const message = effect.get(broadcast.source.chat.message.latest);
			if (!message) return;

			this.#stack.push(broadcast.z);
		});

		this.#runHeld(broadcast);

		if (source.role === "watch") {
			broadcast.signals.run((effect) => {
				if (effect.get(Settings.layout) !== "spatial") return;
				const cursor = new Cursor(broadcast, source);
				effect.cleanup(() => cursor.close());
			});

			// A peer dragging its own window streams where it is.
			broadcast.signals.run((effect) => {
				hold(effect, broadcast, broadcast, effect.get(source.location.live.window));
			});

			// A peer dragging someone's window streams it by the handle that window publishes. Resolved
			// reactively, since a viewer joining mid-drag may learn the window or its handle after the first
			// datagram, and a window that locks or rotates its handle mid-drag stops following. Only a new
			// target reruns the hold, so reordering tiles doesn't replay a stale position.
			const dragged = broadcast.signals.computed((effect) => effect.get(source.location.live.peer)?.handle);
			const target = broadcast.signals.computed((effect) => {
				const handle = effect.get(dragged);
				return handle ? this.#addressed(handle, effect) : undefined;
			});
			broadcast.signals.run((effect) => {
				const window = effect.get(target);
				if (!window) return;
				const handle = effect.get(dragged);
				effect.run((effect) => {
					// A datagram that switches windows can reach this run before the new target does.
					const peer = effect.get(source.location.live.peer);
					hold(effect, window, broadcast, peer && peer.handle === handle ? translation(peer.position) : undefined);
				});
			});

			broadcast.signals.run((effect) => {
				const handle = effect.get(source.location.window.handle);
				if (!handle) return;

				// Stop asking a peer to move once it leaves or locks its tile.
				effect.cleanup(() => {
					if (this.#gesture.revoke(broadcast, handle)) document.body.style.cursor = "default";
				});

				effect.run((effect) => {
					this.#gesture.settle(handle, effect.get(source.location.window.applied));
				});
			});
		}

		return broadcast;
	}

	async remove(path: string): Promise<BroadcastSource | undefined> {
		const broadcast = this.lookup.get(path);
		if (!broadcast) return undefined;

		broadcast.leave();

		this.lookup.delete(path);
		this.#membership.update((n) => n + 1);
		this.#leave(broadcast);

		// Move it from the main list to the rip list.
		this.ordered.update((prev) => prev.filter((b) => b !== broadcast));
		this.#activity.forget(broadcast);
		if (this.#speaker.peek() === broadcast) this.#speaker.set(undefined);
		if (Settings.layout.peek() !== "spatial") {
			broadcast.close();
			this.#rest();
			this.canvas.invalidate();
			return broadcast.source;
		}
		this.#rip.push(broadcast);
		this.canvas.invalidate();

		// Retire the tile as soon as its fade-out finishes, unless the entire space closes first.
		const signal = this.#signals.abort;
		try {
			await Clock.sleep(Clock.Duration.millis(FADE), { signal });
		} catch (error) {
			if (error !== signal.reason) throw error;
		}

		// Space.close may have closed it already.
		const index = this.#rip.indexOf(broadcast);
		if (index < 0) return broadcast.source;

		this.#rip.splice(index, 1);
		this.#rest();
		this.canvas.invalidate();
		broadcast.close();

		return broadcast.source;
	}

	#rest() {
		if (!this.lookup.size && !this.#rip.length) this.canvas.scene.set(undefined);
	}

	// Drop input immediately, even on tiles without a remote handle to revoke.
	#leave(broadcast: Broadcast) {
		if (this.#gesture.drop(broadcast) || this.#hovering === broadcast) document.body.style.cursor = "default";
		if (this.#hovering === broadcast) this.#hover(undefined);
		broadcast.heldFrom.set(undefined);

		// A reused publisher (such as a new screen share) would replay the old moves.
		if (broadcast.source.role !== "publish") return;
		const location = broadcast.source.location;
		location.peers.positions.set(undefined);
		location.live.cursor.set(undefined);
		location.live.window.set(undefined);
		location.live.peer.set(undefined);
	}

	// Follow a peer's drag of this window while it streams, then fall back to the durable snapshot.
	#runHeld(broadcast: Broadcast) {
		broadcast.signals.run((effect) => {
			if (!effect.get(broadcast.visible)) return;

			// Keep listening while we move it ourselves, so the next peer update after release still takes effect.
			const live = [...effect.get(broadcast.holds).values()].at(-1);
			if (this.#gesture.moving === broadcast) return;
			if (live) {
				// Clearing the return position must not replay a still-live hold over a local zoom.
				if (!broadcast.heldFrom.peek()) broadcast.heldFrom.set(broadcast.position.peek());
				broadcast.place(live);
				return;
			}
			const from = effect.get(broadcast.heldFrom);
			if (!from) return;

			// The drag's end can beat the snapshot it settles into, and a refused move never lands in one,
			// so wait a moment before putting the window back where the snapshot says, or where it sat
			// before the drag when it never published a position.
			effect.timer(() => {
				// A gesture or leave can win even after the timer's wakeup was queued.
				if (!broadcast.visible.peek() || !broadcast.heldFrom.peek()) return;
				broadcast.heldFrom.set(undefined);
				const placed = broadcast.source.location.window.position.peek();
				broadcast.place({
					x: placed?.x ?? from.x,
					y: placed?.y ?? from.y,
					s: placed?.s ?? from.s,
				});
			}, LIVE_EXPIRY);
		});
	}

	// The window publishing `handle`, which peers may move.
	#addressed(handle: string, effect: Effect): Broadcast | undefined {
		for (const broadcast of effect.get(this.ordered)) {
			if (handleOf(broadcast, effect) === handle) return broadcast;
		}
		return undefined;
	}

	// Stream the pointer and the dragged window to peers over datagrams, once per frame at most.
	#stream() {
		const moving = this.#gesture.moving;
		const position = moving?.position.peek();

		// The pointer and peer drags ride the camera, like the moves in #carrier.
		let carrier: HangLocalSource | undefined;
		for (const broadcast of this.lookup.values()) {
			const source = broadcast.source;
			if (source.role !== "publish") continue;
			carrier ??= source;
			source.location.live.window.set(moving === broadcast ? position : undefined);
		}
		if (!carrier) return;

		carrier.location.live.cursor.set(this.#pointer);
		const handle = moving?.source.role === "watch" ? moving.source.location.window.handle.peek() : undefined;
		// Without our zoom, which would resize the tile for everyone.
		carrier.location.live.peer.set(
			handle && position ? { handle, position: { x: position.x, y: position.y } } : undefined,
		);
	}

	// Step the physics for the time since the last frame, then draw it.
	// Returns true while animation must continue on the next display refresh.
	#frame(now: DOMHighResTimeStamp): boolean {
		const mode = Settings.layout.peek();
		const steps = this.#stepper.advance();
		this.#inFrame = true;
		let active = mode === "spatial" || this.#rip.length > 0;
		try {
			if (mode === "spatial") {
				this.#stream();
				for (let i = 0; i < steps; i++) this.#step();
			}
			// When no AnalyserNode timer is active (e.g. direct test ticks), still advance decay and speaker state.
			if (!this.#audioPolling && (mode !== "spatial" || steps > 0)) {
				this.#sampleAudio();
			}

			for (const broadcast of this.#rip) broadcast.tick(now);
			const ordered = this.ordered.peek();
			for (const broadcast of ordered) {
				broadcast.tick(now);
				if (active) continue;
				if (
					broadcast.fading ||
					broadcast.video.fading ||
					broadcast.deform.active ||
					ringVisible(broadcast.audio.volume, broadcast.opacity, broadcast.border)
				) {
					active = true;
				}
			}
		} finally {
			this.#inFrame = false;
		}

		this.#flushOverlays();
		this.#render(now);
		return active;
	}

	#scheduleOverlayFlush() {
		if (this.#inFrame || this.#flushScheduled) return;
		this.#flushScheduled = true;
		queueMicrotask(() => {
			this.#flushScheduled = false;
			this.#flushOverlays();
		});
	}

	#flushOverlays() {
		let canvas: DOMRect | undefined;
		let area: DOMRect | undefined;
		const flush = (tile: Broadcast) => {
			if (!tile.overlaysDirty) return;
			if (!canvas) {
				canvas = this.canvas.rect.peek();
				const measured = this.area.peek();
				area = measured ? this.canvas.page(measured, canvas) : canvas;
			}
			tile.flushOverlays(canvas, area ?? canvas);
		};
		for (const tile of this.lookup.values()) flush(tile);
		for (const tile of this.#rip) flush(tile);
	}

	#step() {
		for (const broadcast of this.#rip) {
			broadcast.step();
		}

		const broadcasts = this.ordered.peek();

		for (const broadcast of broadcasts) {
			broadcast.step();
		}

		// Check for collisions.
		// We might need to optimize this with a quadtree or something.
		const dragging = this.#gesture.dragging;
		for (let i = 0; i < broadcasts.length; i++) {
			const a = broadcasts[i];
			const aBounds = a.bounds.peek();

			for (let j = i + 1; j < broadcasts.length; j++) {
				const b = broadcasts[j];
				const scale = dragging !== a && dragging !== b ? 10 : 1;
				Physics.repelInto(aBounds, b.bounds.peek(), scale, a.velocity, b.velocity);
			}
		}
	}

	// Render using WebGL
	#render(now: DOMHighResTimeStamp) {
		const renderers = this.#renderers;
		if (!renderers) return;

		const ordered = this.ordered.peek();
		for (const tile of ordered) {
			if (tile.opacity <= 0) continue;
			try {
				tile.video.upload();
			} catch (err) {
				console.error("render error: video upload failed", err);
			}
		}

		const draw = (tiles: Broadcast[], dragging?: Broadcast) => {
			const camera = this.canvas.camera;
			const top = this.#stack.top;
			for (const tile of tiles) renderers.border.render(tile, camera, top, { filled: tile === dragging });
			for (const tile of tiles) renderers.audio.render(tile, camera, top, now);
			for (const tile of tiles) {
				if (tile !== dragging) renderers.broadcast.render(tile, camera, top);
			}
			if (dragging) renderers.broadcast.render(dragging, camera, top, { dragging: true });
		};

		draw(ordered, this.#gesture.dragging);
		// Blend departures over the live scene without occluding anything behind them.
		if (!this.#rip.length) return;
		const gl = renderers.gl;
		gl.depthMask(false);
		try {
			draw(this.#rip);
		} finally {
			gl.depthMask(true);
		}
	}

	#runScale(effect: Effect) {
		effect.get(this.#membership);
		if (this.lookup.size === 0) {
			// Avoid division by zero.
			return;
		}

		const canvasArea = effect.get(this.canvas.viewport).area();
		if (!canvasArea) return;

		let broadcastArea = 0;
		for (const broadcast of this.lookup.values()) {
			const size = effect.get(broadcast.video.targetSize);
			broadcastArea += size.x * size.y;
		}

		const fillRatio = broadcastArea / canvasArea;
		const targetFill = 0.25;

		const scale = Math.min(Math.sqrt(targetFill / fillRatio), 1);
		this.#scale.set(scale);
	}

	close() {
		this.#signals.close();

		for (const broadcast of this.ordered.peek()) {
			this.#leave(broadcast);
			broadcast.close();
		}

		for (const broadcast of this.#rip) {
			broadcast.close();
		}

		this.#activity.update(undefined);
		this.#speaker.set(undefined);
		this.#rip = [];
		this.ordered.set([]);
		this.lookup.clear();
	}
}

function sameBounds(a: Bounds, b: Bounds): boolean {
	return (
		a.position.x === b.position.x && a.position.y === b.position.y && a.size.x === b.size.x && a.size.y === b.size.y
	);
}

// The handle a window publishes for peers to address its moves, if it takes any.
function handleOf(broadcast: Broadcast, effect: Effect): string | undefined {
	const source = broadcast.source;
	if (source.role !== "publish") return effect.get(source.location.window.handle);
	return effect.get(source.location.window.movable) ? effect.get(source.location.window.handle) : undefined;
}

// Hold `target` at `position` for this run on behalf of `sender`, leaving other senders' holds alone.
function hold(effect: Effect, target: Broadcast, sender: Broadcast, position: Position | undefined) {
	if (!position) return;
	// Re-added last, so the sender that moved most recently shows.
	target.holds.update((prev) => {
		const next = new Map(prev);
		next.delete(sender);
		return next.set(sender, position);
	});
	effect.cleanup(() =>
		target.holds.update((prev) => {
			const next = new Map(prev);
			next.delete(sender);
			return next;
		}),
	);
}

// The WebGL renderers for one live context.
class Renderers {
	readonly gl: WebGL2RenderingContext;
	border: BorderRenderer;
	audio: AudioRenderer;
	broadcast: BroadcastRenderer;

	constructor(context: GLContext) {
		this.gl = context.gl;
		this.border = new BorderRenderer(context);
		try {
			this.audio = new AudioRenderer(context);
			try {
				this.broadcast = new BroadcastRenderer(context);
			} catch (error) {
				this.audio.close();
				throw error;
			}
		} catch (error) {
			this.border.close();
			throw error;
		}
	}

	close() {
		this.border.close();
		this.audio.close();
		this.broadcast.close();
	}
}
