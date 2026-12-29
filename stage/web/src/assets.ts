import * as Moq from "@moq/net";
import type { AssetRef, Manifest } from "./wire.ts";

export type AssetLevel = "coarse" | "fine";
export interface LoadedAsset {
	readonly bytes: Uint8Array;
	readonly level: AssetLevel;
	readonly ref: AssetRef;
}

/** SHA-256 without a Node dependency. Used on LAN pages where SubtleCrypto is unavailable. */
export function sha256(bytes: Uint8Array): string {
	const words = new Uint32Array(64);
	const hash = new Uint32Array([
		0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
	]);
	const bitLength = bytes.length * 8;
	const paddedLength = ((bytes.length + 9 + 63) >> 6) << 6;
	const padded = new Uint8Array(paddedLength);
	padded.set(bytes);
	padded[bytes.length] = 0x80;
	const lengthView = new DataView(padded.buffer);
	lengthView.setUint32(paddedLength - 4, bitLength >>> 0, false);
	lengthView.setUint32(paddedLength - 8, Math.floor(bitLength / 0x100000000), false);
	const rotate = (value: number, count: number) => (value >>> count) | (value << (32 - count));
	for (let offset = 0; offset < paddedLength; offset += 64) {
		for (let i = 0; i < 16; i++) words[i] = lengthView.getUint32(offset + i * 4, false);
		for (let i = 16; i < 64; i++) {
			const a = words[i - 15],
				b = words[i - 2];
			words[i] =
				(((rotate(a, 7) ^ rotate(a, 18) ^ (a >>> 3)) +
					words[i - 16] +
					(rotate(b, 17) ^ rotate(b, 19) ^ (b >>> 10)) +
					words[i - 7]) |
					0) >>>
				0;
		}
		let [a, b, c, d, e, f, g, h] = hash;
		for (let i = 0; i < 64; i++) {
			const k = K[i];
			const sigma1 = rotate(e, 6) ^ rotate(e, 11) ^ rotate(e, 25);
			const choice = (e & f) ^ (~e & g);
			const temp1 = (h + sigma1 + choice + k + words[i]) | 0;
			const sigma0 = rotate(a, 2) ^ rotate(a, 13) ^ rotate(a, 22);
			const majority = (a & b) ^ (a & c) ^ (b & c);
			const temp2 = (sigma0 + majority) | 0;
			h = g;
			g = f;
			f = e;
			e = (d + temp1) | 0;
			d = c;
			c = b;
			b = a;
			a = (temp1 + temp2) | 0;
		}
		hash[0] = (hash[0] + a) >>> 0;
		hash[1] = (hash[1] + b) >>> 0;
		hash[2] = (hash[2] + c) >>> 0;
		hash[3] = (hash[3] + d) >>> 0;
		hash[4] = (hash[4] + e) >>> 0;
		hash[5] = (hash[5] + f) >>> 0;
		hash[6] = (hash[6] + g) >>> 0;
		hash[7] = (hash[7] + h) >>> 0;
	}
	return [...hash].map((value) => value.toString(16).padStart(8, "0")).join("");
}

const K = [
	0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98,
	0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786,
	0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8,
	0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13,
	0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819,
	0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a,
	0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
	0xc67178f2,
];

async function digest(bytes: Uint8Array): Promise<string> {
	if (globalThis.crypto?.subtle) {
		try {
			return [...new Uint8Array(await globalThis.crypto.subtle.digest("SHA-256", bytes as BufferSource))]
				.map((value) => value.toString(16).padStart(2, "0"))
				.join("");
		} catch {
			// Plain HTTP and older browser contexts fall through to the local implementation.
		}
	}
	return sha256(bytes);
}

function rejectExternalGlb(bytes: Uint8Array): void {
	if (
		bytes.length < 20 ||
		new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength).getUint32(0, true) !== 0x46546c67
	)
		throw new Error("invalid GLB header");
	const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
	let offset = 12;
	while (offset + 8 <= bytes.length) {
		const length = view.getUint32(offset, true);
		const type = view.getUint32(offset + 4, true);
		if (length < 8 || offset + length > bytes.length) throw new Error("invalid GLB chunk");
		if (type === 0x4e4f534a) {
			const text = new TextDecoder().decode(bytes.subarray(offset + 8, offset + length));
			let json: unknown;
			try {
				json = JSON.parse(text);
			} catch {
				throw new Error("invalid GLB JSON");
			}
			const gltf = json as { buffers?: Array<{ uri?: unknown }>; images?: Array<{ uri?: unknown }> };
			if (gltf.buffers?.some((item) => item.uri !== undefined) || gltf.images?.some((item) => item.uri !== undefined))
				throw new Error("external GLB URI is forbidden");
			return;
		}
		offset += length;
	}
	throw new Error("GLB JSON chunk is missing");
}

/** Validate an asset's exact bytes before handing it to a renderer. */
export async function validateAsset(ref: AssetRef, bytes: Uint8Array, kind?: "glb" | "spz"): Promise<void> {
	if (bytes.byteLength !== ref.bytes) throw new Error("asset byte length mismatch");
	if (bytes.byteLength === 0 || bytes.byteLength > 24 * 1024 * 1024) throw new Error("asset byte cap exceeded");
	if ((await digest(bytes)) !== ref.sha256) throw new Error("asset SHA-256 mismatch");
	if (kind === "glb") rejectExternalGlb(bytes);
}

interface Pull {
	track: Moq.Track.Subscriber;
	closed: boolean;
}

/** Content-addressed immutable asset subscription with coarse-first LOD replacement. */
export class AssetLoader {
	readonly assets = new Map<string, LoadedAsset>();
	#broadcast: Moq.Broadcast.Consumer;
	#pulls = new Set<Pull>();
	#closed = false;

	constructor(
		broadcast: Moq.Broadcast.Consumer,
		readonly manifest: Manifest,
	) {
		this.#broadcast = broadcast;
	}

	async load(assetId: string, level: AssetLevel = "coarse"): Promise<LoadedAsset> {
		if (this.#closed) throw new Error("asset loader is closed");
		const asset = this.manifest.assets[assetId];
		if (!asset) throw new Error(`unknown asset ${assetId}`);
		const ref = asset.lods[level];
		if (!ref) {
			if (level === "coarse") return this.load(assetId, "fine");
			throw new Error(`asset ${assetId} has no ${level} LOD`);
		}
		const live = { min: Moq.Clock.Duration.ZERO, max: Moq.Clock.Duration.secs(1) };
		const track = this.#broadcast
			.track(ref.track)
			.subscribe({ ranges: [{ start: { live }, priority: level === "coarse" ? 10 : 0 }] });
		const pull = { track, closed: false };
		this.#pulls.add(pull);
		try {
			const group = await track.recvGroup();
			if (!group) throw new Error("asset group unavailable");
			try {
				const chunks: Uint8Array[] = [];
				let size = 0;
				for (;;) {
					const frame = await group.readFrame();
					if (!frame) break;
					const payload = frame.payload;
					if (
						!(payload instanceof Uint8Array) ||
						payload.byteLength === 0 ||
						payload.byteLength > 65536 ||
						size + payload.byteLength > ref.bytes
					)
						throw new Error("invalid asset frame");
					chunks.push(payload);
					size += payload.byteLength;
				}
				if (size !== ref.bytes) throw new Error("incomplete asset group");
				const bytes = new Uint8Array(size);
				let offset = 0;
				for (const chunk of chunks) {
					bytes.set(chunk, offset);
					offset += chunk.byteLength;
				}
				await validateAsset(ref, bytes, asset.kind);
				const loaded = { bytes, level, ref } satisfies LoadedAsset;
				this.assets.set(assetId, loaded);
				return loaded;
			} finally {
				group.close();
			}
		} finally {
			this.#pulls.delete(pull);
			track.close();
		}
	}

	close(): void {
		this.#closed = true;
		for (const pull of this.#pulls) {
			pull.closed = true;
			pull.track.close();
		}
		this.#pulls.clear();
	}
}
