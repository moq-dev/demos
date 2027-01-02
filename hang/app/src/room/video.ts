import { type Effect, Signal } from "@moq/signals";
import { randomAvatar } from "../random";
import Settings from "../settings";
import type { Broadcast } from "./broadcast";
import { FADE, fade, timestamp } from "./canvas";
import { Vector } from "./geometry";
import type { GLContext } from "./gl/context";
import * as Sanitize from "./sanitize";

/** Limit a tile's influence on room scale and simulcast demand, preserving ordinary aspect ratios. */
export function displaySize(display: { width: number; height: number } | undefined) {
	if (!display) return;
	const { width, height } = display;
	if (!Number.isFinite(width) || !Number.isFinite(height) || width <= 0 || height <= 0) return;
	const scale = Math.min(1, 1920 / Math.max(width, height));
	return { width: Math.max(1, width * scale), height: Math.max(1, height * scale) };
}

/** The pixel dimensions WebGL2 uploads for `source`, or undefined when unknown. */
function sourceSize(source: TexImageSource): { width: number; height: number } | undefined {
	if (typeof VideoFrame !== "undefined" && source instanceof VideoFrame) {
		return source.displayWidth > 0 && source.displayHeight > 0
			? { width: source.displayWidth, height: source.displayHeight }
			: undefined;
	}
	if ("videoWidth" in source) {
		return source.videoWidth > 0 && source.videoHeight > 0
			? { width: source.videoWidth, height: source.videoHeight }
			: undefined;
	}
	if ("naturalWidth" in source) {
		const width = source.naturalWidth || source.width;
		const height = source.naturalHeight || source.height;
		return width > 0 && height > 0 ? { width, height } : undefined;
	}
	if ("width" in source && "height" in source && source.width > 0 && source.height > 0) {
		return { width: source.width, height: source.height };
	}
	return undefined;
}

/** One tile's textures on a live GL context. */
export class Textures {
	gl: WebGL2RenderingContext;
	/** The latest video frame. */
	frame: WebGLTexture;
	/** The avatar shown without video. */
	avatar: WebGLTexture;
	#sizes = new WeakMap<WebGLTexture, { width: number; height: number }>();

	constructor(context: GLContext) {
		const gl = context.gl;
		this.gl = gl;
		this.frame = gl.createTexture();
		this.avatar = gl.createTexture();

		// Start each as a transparent pixel so it is renderable before its first upload.
		const empty = new Uint8Array([0, 0, 0, 0]);
		for (const texture of [this.frame, this.avatar]) {
			gl.bindTexture(gl.TEXTURE_2D, texture);
			gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, 1, 1, 0, gl.RGBA, gl.UNSIGNED_BYTE, empty);
			gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
			gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
			gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
			gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
			this.#sizes.set(texture, { width: 1, height: 1 });
		}
		gl.bindTexture(gl.TEXTURE_2D, null);
	}

	/** Replace a texture's contents with `source`, reusing GPU storage via `texSubImage2D` when dimensions match. */
	upload(texture: WebGLTexture, source: TexImageSource) {
		const gl = this.gl;
		const size = sourceSize(source);
		const current = this.#sizes.get(texture);
		gl.bindTexture(gl.TEXTURE_2D, texture);
		if (size && current && current.width === size.width && current.height === size.height) {
			gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, gl.RGBA, gl.UNSIGNED_BYTE, source);
		} else {
			gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, source);
			if (size) this.#sizes.set(texture, size);
			else this.#sizes.delete(texture);
		}
		gl.bindTexture(gl.TEXTURE_2D, null);
	}

	close() {
		this.gl.deleteTexture(this.frame);
		this.gl.deleteTexture(this.avatar);
	}
}

/** A tile's video: the latest frame, or the avatar without one. */
export class Video {
	broadcast: Broadcast;

	// The avatar URL last shown, kept while the user details are missing.
	#avatar?: string;
	// Keep the last good image ready to upload if the context is restored during a replacement.
	#avatarImage = new Signal<HTMLImageElement | undefined>(undefined);

	// The size of the avatar in pixels.
	avatarSize = new Signal<Vector | undefined>(undefined);

	// The desired size of the video in pixels.
	targetSize = new Signal<Vector>(Vector.create(128, 128));

	// Time-based transition tracking (in milliseconds); initialized settled even at t = 0.
	#frameTransition: DOMHighResTimeStamp = -FADE;
	frameActive: boolean = false;

	// Computed opacity values (calculated once per frame instead of per pixel)
	frameOpacity: number = 0;

	// Last uploaded VideoFrame and texture set, so #render() uploads at most once per unique frame.
	#uploadedFrame?: VideoFrame;
	#uploadedTextures?: Textures;

	/** This tile's textures on the live GL context, unset while it is lost. */
	textures = new Signal<Textures | undefined>(undefined);

	// Render avatars at this size
	#renderSize = new Signal<number>(128);
	// Track the last uploaded (image, textures, size) tuple so deferred uploads run once when visible.
	#uploadedAvatar?: { image: HTMLImageElement; textures: Textures; size: number };

	constructor(broadcast: Broadcast) {
		this.broadcast = broadcast;

		// Set up texture upload effects
		this.broadcast.signals.run(this.#runTextures.bind(this));
		this.broadcast.signals.run(this.#runFrame.bind(this));
		this.broadcast.signals.run(this.#runAvatar.bind(this));
		this.broadcast.signals.run(this.#uploadAvatar.bind(this));
		this.broadcast.signals.run(this.#runTargetSize.bind(this));
		this.broadcast.signals.run(this.#runRenderSize.bind(this));
		this.broadcast.signals.watch(this.broadcast.source.video.flip, () => this.broadcast.canvas.invalidate());
		this.broadcast.signals.cleanup(() => {
			this.#uploadedFrame = undefined;
			this.#uploadedTextures = undefined;
			this.#uploadedAvatar = undefined;
		});
	}

	/** Whether `frameOpacity` is still transitioning between avatar and video. */
	get fading(): boolean {
		return this.frameActive ? this.frameOpacity < 1 : this.frameOpacity > 0;
	}

	// Each new context needs its own textures, which the upload effects then fill again.
	#runTextures(effect: Effect) {
		const context = effect.get(this.broadcast.canvas.context);
		if (!context) return;

		const textures = new Textures(context);
		this.#uploadedFrame = undefined;
		this.#uploadedTextures = undefined;
		effect.cleanup(() => {
			this.#uploadedFrame = undefined;
			this.#uploadedTextures = undefined;
			this.#uploadedAvatar = undefined;
			textures.close();
		});
		effect.set(this.textures, textures);
		this.broadcast.canvas.invalidate();
	}

	#runAvatar(effect: Effect) {
		// The peer chose this URL, so load it only from our own origin; anywhere else would learn our IP.
		const safe = Sanitize.peerAvatar(effect.get(this.broadcast.source.user.avatar));
		const saved = this.#avatar;
		// Missing user details don't invalidate an image we already have.
		if (!safe && saved) return;

		const first = new URL(safe || randomAvatar(), location.href);
		// The requested URL is already backed by a loaded image. Keep it through a repeated
		// catalog update instead of turning a transient refetch failure into a new avatar.
		if (first.href === saved) return;
		const load = (url: URL, failed?: () => void) => {
			const image = new Image();
			// An SVG may have no intrinsic size, so give it the largest size we render at.
			if (url.pathname.endsWith(".svg")) {
				image.width = 512;
				image.height = 512;
			}

			effect.event(image, "load", () => {
				this.#avatar = url.href;
				this.#avatarImage.set(image);
				this.avatarSize.set(Vector.create(image.naturalWidth || image.width, image.naturalHeight || image.height));
			});
			if (failed) effect.event(image, "error", failed, { once: true });
			image.src = url.href;
		};

		// Try the previous URL once, then one distinct bundled image, even if the random pick would repeat.
		const previous = saved ? new URL(saved) : undefined;
		const bundled = () => load(new URL(randomAvatar(first.pathname, previous?.pathname), location.href));
		load(first, previous ? () => load(previous, bundled) : bundled);
	}

	#uploadAvatar(effect: Effect) {
		effect.get(this.#avatarImage);
		effect.get(this.textures);
		effect.get(this.#renderSize);
		this.#uploadAvatarNow(true);
	}

	#uploadAvatarNow(invalidate: boolean) {
		if (this.frameOpacity >= 1) return;
		const image = this.#avatarImage.peek();
		const textures = this.textures.peek();
		if (!image || !textures) return;

		const size = this.#renderSize.peek();
		const last = this.#uploadedAvatar;
		if (last && last.image === image && last.textures === textures && last.size === size) return;
		this.#uploadedAvatar = { image, textures, size };

		const canvas = document.createElement("canvas");
		canvas.width = size;
		canvas.height = size;
		const ctx = canvas.getContext("2d");
		if (!ctx) throw new Error("Failed to get context");
		ctx.drawImage(image, 0, 0, size, size);
		textures.upload(textures.avatar, canvas);
		if (invalidate) this.broadcast.canvas.invalidate();
	}

	#runTargetSize(effect: Effect) {
		const display = displaySize(effect.get(this.broadcast.source.video.display));
		if (display) {
			this.targetSize.set(Vector.create(display.width, display.height));
			return;
		}

		const avatar = effect.get(this.avatarSize);
		if (avatar && avatar.x > 0 && avatar.y > 0) {
			// Scale the avatar to match a 256x256 target area, preserving its aspect ratio.
			const ratio = Math.sqrt(avatar.x * avatar.y) / 256;
			this.targetSize.set(avatar.div(ratio));
			return;
		}

		this.targetSize.set(Vector.create(128, 128));
	}

	#runFrame(effect: Effect) {
		const frame = effect.get(this.broadcast.source.video.frame);

		if (!!frame !== this.frameActive) {
			this.#frameTransition = timestamp();
			this.frameActive = !!frame;
		}

		// Drop the previous uploaded reference immediately so closed frames are never retained.
		if (frame !== this.#uploadedFrame) {
			this.#uploadedFrame = undefined;
			this.#uploadedTextures = undefined;
		}

		// Coalesce uploads into #render() instead of uploading every incoming frame outside rAF.
		this.broadcast.canvas.invalidate();
	}

	/** Upload the latest video frame inside #render(), at most once per unique frame while visible. */
	upload() {
		if (!this.broadcast.canvas.visible.peek()) return;
		const frame = this.broadcast.source.video.frame.peek();
		const textures = this.textures.peek();
		if (!frame || !textures) return;
		if (frame === this.#uploadedFrame && textures === this.#uploadedTextures) return;

		textures.upload(textures.frame, frame);
		this.#uploadedFrame = frame;
		this.#uploadedTextures = textures;
	}

	#runRenderSize(effect: Effect) {
		const scale = effect.get(Settings.render.scale);
		const target = effect.get(this.broadcast.size);
		const size = Math.sqrt(target.x * target.y) * scale;
		// Increase to the nearest power of 2
		const power = Math.ceil(Math.log2(size));
		this.#renderSize.set(Math.max(1, Math.min(2 ** power, 512 * scale) || 1));
	}

	// Update opacity values based on current time (called once per frame)
	tick(now: DOMHighResTimeStamp) {
		this.frameOpacity = fade(this.frameActive, this.#frameTransition, now);
		if (this.frameOpacity < 1) this.#uploadAvatarNow(false);
	}
}
