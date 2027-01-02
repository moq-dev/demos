import { Effect } from "@moq/signals";
import type { BroadcastSource } from "./broadcast";

// Snap decaying volume below this floor to 0 so silent tiles stop decaying toward denormals.
const SILENCE_FLOOR = 0.001;
const ANALYSER_SAMPLES = 1024;

/** Let a quarter of full scale fill the microphone meter and speaking ring. */
export function meterLevel(volume: number) {
	return Math.min(1, volume * 4);
}

/** Quantize the UI meter level to 1% steps so sub-percent jitter does not notify listeners. */
function quantizeLevel(volume: number): number {
	return Math.round(meterLevel(volume) * 100) / 100;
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
	#analyserBuffer?: Uint8Array<ArrayBuffer>;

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
			const buffer = new Uint8Array(ANALYSER_SAMPLES);
			const analyser = new AnalyserNode(root.context, { fftSize: 2 * buffer.length });
			this.#analyser = analyser;
			this.#analyserBuffer = buffer;
			root.connect(analyser);

			effect.cleanup(() => {
				detach(root, analyser);
				this.#analyser = undefined;
				this.#analyserBuffer = undefined;
				if (this.#source.role === "publish") this.#source.audio.level.set(0);
			});
		});
	}

	tick() {
		const analyser = this.#analyser;
		const buffer = this.#analyserBuffer;
		if (!analyser || !buffer) {
			// Without audio, settle the ring back to silence without looping over zeros or decaying into denormals.
			if (this.volume === 0) return;
			this.volume = this.volume < SILENCE_FLOOR ? 0 : this.volume * 0.7;
			return;
		}

		analyser.getByteTimeDomainData(buffer);
		let sum = 0;
		for (let i = 0; i < buffer.length; i++) {
			const d = buffer[i] - 128;
			sum += d * d;
		}

		if (sum === 0) {
			this.volume = this.volume < SILENCE_FLOOR ? 0 : this.volume * 0.7;
		} else {
			this.volume = this.volume * 0.7 + (Math.sqrt(sum / buffer.length) / 128) * 0.3;
		}

		if (this.#source.role === "publish") {
			this.#source.audio.level.set(quantizeLevel(this.volume));
		}
	}

	close() {
		this.#signals.close();
	}
}
