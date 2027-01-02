import { Effect, Signal } from "@moq/signals";
import type { BroadcastSource } from "./broadcast";

/** Smooth `previous` toward the RMS of `magnitudes`, each a sample's distance from silence in an analyser's bytes. */
function smooth(previous: number, magnitudes: ArrayLike<number>): number {
	let sum = 0;
	for (let i = 0; i < magnitudes.length; i++) sum += magnitudes[i] * magnitudes[i];
	return previous * 0.7 + (Math.sqrt(sum / magnitudes.length) / 128) * 0.3;
}

/** Let a quarter of full scale fill the microphone meter and speaking ring. */
export function meterLevel(volume: number) {
	return Math.min(1, volume * 4);
}

/** Visibility threshold for the speaking ring (`audio.frag` discards at or below 0.01). */
export const RING_THRESHOLD = 0.01;

// Conservative corner reach of `audio.frag`'s ring from the video edge:
// `videoDist > 2.0` and `colorDist <= 0.42 * border`, while expanding a rounded box by
// `totalExpand <= 1.1 * meter * border` lowers its SDF by at most `SQRT2 * totalExpand` at a 45° corner.
const RING_MAX_REACH = Math.SQRT2 * 1.1;
const RING_LINE_REACH = 0.42;
const RING_INNER_CLIP = 2;

/** The opacity of a tile's speaking ring for a given volume and tile opacity. */
export function ringOpacity(volume: number, tileOpacity: number): number {
	return Math.min(10 * meterLevel(volume), 1) * tileOpacity;
}

/** Whether `audio.frag` can emit any visible pixel for this tile's volume, opacity, and border width. */
export function ringVisible(volume: number, tileOpacity: number, border: number): boolean {
	if (ringOpacity(volume, tileOpacity) <= RING_THRESHOLD) return false;
	return border * (RING_MAX_REACH * meterLevel(volume) + RING_LINE_REACH) > RING_INNER_CLIP;
}

/**
 * Drop only the edge from `source` to `node`, leaving other tiles' connections intact.
 * Capture teardown may have disconnected the source's outputs already, and disconnecting a missing edge throws.
 */
export function detach(source: AudioNode, node: AudioNode) {
	try {
		source.disconnect(node);
	} catch (err) {
		if (!(err instanceof DOMException && err.name === "InvalidAccessError")) throw err;
	}
}

/** A tile's volume ring, measured before the player's gain and pan. */
export class Audio {
	readonly #source: BroadcastSource;

	#analyser?: AnalyserNode;
	#analyserBuffer = new Uint8Array(1024);

	/** Whether an AnalyserNode is currently attached to this tile's audio source. */
	readonly active = new Signal(false);

	// Public volume for visualization (0 to 1)
	volume = 0;

	#signals = new Effect();

	constructor(source: BroadcastSource) {
		this.#source = source;

		this.#signals.run((effect) => {
			const root = effect.get(this.#source.audio.root);
			if (!root) return;

			// We analyze the audio to get the volume before gain/pan.
			// getByteTimeDomainData reads the first buffer-length (1024) samples of the 2048-sample window.
			const analyser = new AnalyserNode(root.context, { fftSize: 2 * this.#analyserBuffer.length });
			this.#analyser = analyser;
			root.connect(analyser);
			effect.set(this.active, true, false);

			effect.cleanup(() => {
				detach(root, analyser);
				this.#analyser = undefined;
				if (this.#source.role === "publish") this.#source.audio.level.set(0);
			});
		});
	}

	tick() {
		if (!this.#analyser) {
			if (this.volume === 0) return;
			// Decay smoothly back to silence without running a 1,024-sample RMS loop or tailing into denormals.
			this.volume = this.volume < 0.0001 ? 0 : this.volume * 0.7;
			return;
		}

		const buffer = this.#analyserBuffer;
		// Take the absolute value of the distance from 128 (silence)
		this.#analyser.getByteTimeDomainData(buffer);
		for (let i = 0; i < buffer.length; i++) buffer[i] = Math.abs(buffer[i] - 128);

		this.volume = smooth(this.volume, buffer);
		if (this.#source.role === "publish") {
			this.#source.audio.level.set(this.volume);
		}
	}

	close() {
		this.#signals.close();
	}
}
