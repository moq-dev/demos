import { Effect, type Getter, Signal } from "@moq/signals";
import Settings from "../settings";
import { Audio } from "./audio";
import { type Canvas, fade, timestamp } from "./canvas";
import { Chat, text } from "./chat";
import { Bounds, targetPixels, Vector } from "./geometry";
import { pixels, type Slot } from "./layout";
import type { HangLocalSource } from "./local";
import type * as Metadata from "./metadata";
import { Name } from "./name";
import { Deform } from "./physics";
import { badge } from "./status";
import { displaySize, Video } from "./video";
import { Volume } from "./volume";
import { WatchBroadcast } from "./watch";

// Anything a tile can show: a remote broadcast or one of ours.
export type BroadcastSource = WatchBroadcast | HangLocalSource;

// Metadata.Position with all fields required.
type Position = {
	x: number;
	y: number;
	s: number;
};

// What a tile is built from.
interface BroadcastProps<T extends BroadcastSource = BroadcastSource> {
	/** Where the broadcast sits beneath the room. */
	path: string;
	screen?: boolean;
	source: T;
	canvas: Canvas;
	area: Getter<Bounds | undefined>;
	scale: Signal<number>;
	/** Notifies the owning room when this tile's overlays need placement outside a frame. */
	onOverlayDirty?: () => void;
}

// One tile in the room: a broadcast's placement, video, audio, chat, and name.
export class Broadcast<T extends BroadcastSource = BroadcastSource> {
	readonly path: string;
	readonly screen: boolean;
	source: T;
	canvas: Canvas;
	#area: Getter<Bounds | undefined>;

	audio: Audio;
	video: Video;
	chat: Chat;
	name: Name;
	/** The volume control, on remote tiles only. */
	volume?: Volume;

	// The current chat message, if any.
	message = new Signal<HTMLElement | undefined>(undefined);

	bounds: Signal<Bounds>; // 0 to canvas
	/** The tile's current bounds size, notifying only when width or height changes. */
	readonly size: Signal<Vector>;
	// A viewer-local layout overrides the drawing bounds, never the shared spatial position.
	readonly slot = new Signal<Slot | undefined>(undefined);

	get border() {
		const slot = this.slot.peek();
		return slot ? Math.min(7, slot.bounds.size.x / 12, slot.bounds.size.y / 12) : 12 * this.zoom.peek();
	}
	velocity = Vector.create(0, 0); // in pixels per ?

	// Drag point in normalized coordinates (0-1) relative to the broadcast
	dragPoint = new Signal<Vector>(Vector.create(0.5, 0.5));

	// Drag and zoom wobble, decaying independently from the physics velocity.
	deform = new Deform();

	// Zoom center point in normalized coordinates (0-1) relative to the broadcast
	zoomCenter = new Signal<Vector>(Vector.create(0.5, 0.5));

	visible = new Signal(true);
	#visibleTransition: DOMHighResTimeStamp = 0;

	// The target position of the broadcast, while bounds contains the actual position.
	// This is separate from the source's location window so we can temporarily use our own value.
	// After we learn the real position over the network, we'll replace it.
	position: Signal<Position>;

	/** Where this tile stacks among the others, highest on top. Strictly local, so peers never see it. */
	z = new Signal(0);

	/** Where peers' drags hold this window right now, by sender, streamed over datagrams until the snapshot catches up. */
	holds = new Signal<ReadonlyMap<object, Metadata.Position>>(new Map());
	/** Where this tile sat before the first live peer drag. Moving it locally cancels its return. */
	heldFrom = new Signal<Metadata.Position | undefined>(undefined);

	scale: Signal<number>; // room scale, 1 is 100%
	zoom = new Signal<number>(1.0); // local zoom, 1 is 100%

	// Computed opacity based on fade-in/fade-out (0-1)
	opacity: number = 1;

	#overlays = new Set<(tile: DOMRect, area: DOMRect, canvas: DOMRect) => void>();
	#overlaysDirty = false;
	#onOverlayDirty?: () => void;
	#standaloneFlush = false;

	signals = new Effect();

	constructor(props: BroadcastProps<T>) {
		this.path = props.path;
		this.screen = !!props.screen;
		this.source = props.source;
		this.canvas = props.canvas;
		this.#area = props.area;
		this.scale = props.scale;
		this.#onOverlayDirty = props.onOverlayDirty;

		// Unless provided, start them at the center of the screen with a tiiiiny bit of variance to break ties.
		const start = () => (Math.random() - 0.5) / 100;
		const position = {
			x: start(),
			y: start(),
			s: 1,
		};

		this.position = new Signal(position);

		this.video = new Video(this);
		this.audio = new Audio(this.source);

		const viewport = this.canvas.viewport.peek();

		let startPosition = Vector.create(position.x, position.y);
		if (position.x === 0 && position.y === 0) {
			// If we're in the center, avoid dividing by zero.
			startPosition = Vector.create(Math.random() - 0.5, Math.random() - 0.5);
		}

		// Normalize to find the closest edge of the screen.
		startPosition = startPosition.normalize().mult(viewport.length()).add(viewport.div(2));

		const initialSize = this.video.targetSize.peek();
		this.bounds = new Signal(new Bounds(startPosition, initialSize));
		this.size = new Signal(Vector.create(initialSize.x, initialSize.y));

		this.signals.cleanup(
			this.bounds.subscribe((bounds) => {
				this.#updateSize(bounds.size.x, bounds.size.y);
				this.markOverlaysDirty();
			}),
		);

		this.chat = new Chat(this);
		this.name = new Name(this);

		this.signals.run(this.#runLocation.bind(this));
		this.signals.run(this.#runChat.bind(this));
		const { source } = this;
		if (source instanceof WatchBroadcast) {
			// The zoom we're headed for, since following the animated one would switch targets every step.
			const zoom = this.signals.computed((effect) => effect.get(this.position).s);
			this.signals.run(this.#runTarget.bind(this, source, zoom));
			this.signals.run((effect) => badge(effect, this, source));
			this.volume = new Volume(this, source);
		}
	}

	// Load the broadcaster's position from the network.
	#runLocation(effect: Effect) {
		if (!effect.get(this.visible)) {
			// Change the target position to somewhere outside the screen.
			this.position.update((prev) => {
				let away = Vector.create(prev.x, prev.y).normalize();
				// A tile at the exact center has no direction to leave in, so it leaves downward.
				if (away.length() === 0) away = Vector.create(0, 1);
				const offscreen = away.mult(2);
				return { ...prev, x: offscreen.x, y: offscreen.y };
			});

			return;
		}

		// Update the target position from the network.
		const location = effect.get(this.source.location.window.position);
		if (location) this.place(location);
	}

	/**
	 * Head for where the network puts this tile, keeping whatever `to` omits. A remote tile's zoom is our own,
	 * so its owner resizing it never undoes ours.
	 */
	place(to: Metadata.Position) {
		this.position.update((prev) => ({
			...prev,
			x: to.x ?? prev.x,
			y: to.y ?? prev.y,
			s: this.source.role === "watch" ? prev.s : (to.s ?? prev.s),
		}));
	}

	#runChat(effect: Effect) {
		const msg = effect.get(this.source.chat.message.latest);
		if (msg) effect.set(this.message, text(msg));
	}

	// Decides the simulcast size to use based on the number of pixels.
	#runTarget(source: WatchBroadcast, settled: Getter<number | undefined>, effect: Effect) {
		const slot = effect.get(this.slot);
		const ratio = effect.get(Settings.render.scale);
		if (slot) {
			effect.set(source.video.target, { pixels: pixels(slot, ratio) });
			return;
		}
		const display = displaySize(effect.get(source.video.display));
		if (!display) return;

		const scale = effect.get(this.scale);
		const zoom = effect.get(settled);
		if (zoom === undefined) return;

		effect.set(source.video.target, { pixels: targetPixels(display, scale, zoom, ratio) });
	}

	// Update the time-based fades for a frame at `now`.
	tick(now: DOMHighResTimeStamp) {
		this.video.tick(now);

		this.opacity = fade(this.visible.peek(), this.#visibleTransition, now);
	}

	#updateSize(x: number, y: number) {
		const current = this.size.peek();
		if (current.x === x && current.y === y) return;
		this.size.set(Vector.create(x, y));
	}

	/** Whether this tile has overlay writes waiting for the post-step flush. */
	get overlaysDirty(): boolean {
		return this.#overlaysDirty;
	}

	/** Mark this tile's overlays for batched placement on the next flush. */
	markOverlaysDirty() {
		if (this.#overlays.size === 0) return;
		this.#overlaysDirty = true;
		if (this.#onOverlayDirty) {
			this.#onOverlayDirty();
		} else if (!this.#standaloneFlush) {
			this.#standaloneFlush = true;
			queueMicrotask(() => {
				this.#standaloneFlush = false;
				if (!this.#overlaysDirty) return;
				const canvas = this.canvas.rect.peek();
				const area = this.#area.peek();
				this.flushOverlays(canvas, area ? this.canvas.page(area, canvas) : canvas);
			});
		}
	}

	/** Place all registered overlays for this tile using precomputed canvas and usable-area rectangles. */
	flushOverlays(canvas: DOMRect, area: DOMRect) {
		if (!this.#overlaysDirty) return;
		this.#overlaysDirty = false;
		if (this.#overlays.size === 0) return;
		const tile = this.canvas.page(this.bounds.peek(), canvas);
		for (const place of this.#overlays) place(tile, area, canvas);
	}

	/**
	 * Keep `root`, an element floating over the canvas, stacked with this tile and placed by `place` from the
	 * tile, usable area and full canvas page rectangles whenever they change or the page scrolls.
	 * Returns a function that places it again now, for when its own size changes.
	 */
	overlay(
		effect: Effect,
		root: HTMLElement,
		place: (tile: DOMRect, area: DOMRect, canvas: DOMRect) => void,
	): () => void {
		const update = () => {
			const area = this.#area.peek();
			const canvas = this.canvas.rect.peek();
			place(this.canvas.page(this.bounds.peek(), canvas), area ? this.canvas.page(area, canvas) : canvas, canvas);
		};

		this.#overlays.add(place);
		effect.cleanup(() => this.#overlays.delete(place));
		update();

		effect.run((effect) => {
			root.style.zIndex = `${100 + effect.get(this.z)}`;
		});

		return update;
	}

	// Advance the physics by one fixed step.
	step() {
		this.audio.tick();
		this.deform.step();

		const bounds = this.bounds.peek();
		const viewport = this.canvas.viewport.peek();
		const targetPosition = this.position.peek();

		// Guide the body towards the target position with a bit of force.
		let targetX = (targetPosition.x + 0.5) * viewport.x;
		let targetY = (targetPosition.y + 0.5) * viewport.y;

		// Departing tiles aim offscreen and pass straight through the walls.
		if (this.visible.peek()) {
			targetX = Math.max(0, Math.min(targetX, viewport.x));
			targetY = Math.max(0, Math.min(targetY, viewport.y));

			const padding = 32;
			const nearX = padding - bounds.position.x;
			const farX = bounds.position.x + bounds.size.x - viewport.x + padding;
			if (!(nearX > 0 && farX > 0)) {
				targetX += Math.max(0, nearX) - Math.max(0, farX);
			}

			const nearY = padding - bounds.position.y;
			const farY = bounds.position.y + bounds.size.y - viewport.y + padding;
			if (!(nearY > 0 && farY > 0)) {
				targetY += Math.max(0, nearY) - Math.max(0, farY);
			}
		}

		const midX = bounds.position.x + bounds.size.x * 0.5;
		const midY = bounds.position.y + bounds.size.y * 0.5;
		this.velocity.x += targetX - midX;
		this.velocity.y += targetY - midY;

		// Apply everything now.
		const zoom = this.zoom.peek();
		const baseSize = this.video.targetSize.peek();
		const scale = zoom * this.scale.peek();
		const targetW = baseSize.x * scale;
		const targetH = baseSize.y * scale;

		const dz = (targetPosition.s - zoom) * 0.1;
		if (Math.abs(dz) >= 0.002) {
			this.zoom.set(zoom + dz);
		}

		// Apply the velocity and size.
		const dx = this.velocity.x / 50;
		const dy = this.velocity.y / 50;
		const dw = (targetW - bounds.size.x) / 10;
		const dh = (targetH - bounds.size.y) / 10;

		// Only update the bounds if there's a significant change, to avoid recalculating minutiae.
		const moved = Math.abs(dx) >= 0.05 || Math.abs(dy) >= 0.05;
		const resized = Math.abs(dw) >= 0.05 || Math.abs(dh) >= 0.05;
		if (moved || resized) {
			bounds.size.x += dw;
			bounds.size.y += dh;
			bounds.position.x += dx;
			bounds.position.y += dy;
			this.markOverlaysDirty();
			if (resized) this.#updateSize(bounds.size.x, bounds.size.y);
		}

		// Pan the audio left or right based on the position.
		// If a broadcast is visible, then it will be between -0.5 and 0.5.
		if (this.source.role !== "publish" && viewport.x > 0) {
			const pan = (bounds.position.x + bounds.size.x * 0.5) / viewport.x - 0.5;
			this.source.audio.pan.set(Math.min(Math.max(pan, -1), 1));
		}

		// Slow down the velocity for the next frame, snapping tiny residuals to rest.
		this.velocity.x *= 0.5;
		this.velocity.y *= 0.5;
		if (Math.abs(this.velocity.x) < 1e-4) this.velocity.x = 0;
		if (Math.abs(this.velocity.y) < 1e-4) this.velocity.y = 0;
	}

	/** Fly this tile offscreen and fade it out as it leaves the room. */
	leave() {
		this.visible.set(false);
		this.#visibleTransition = timestamp();
		this.audio.close();
	}

	close() {
		this.signals.close();
		this.audio.close();
		this.chat.close();
		this.name.close();
		this.volume?.close();
	}
}
