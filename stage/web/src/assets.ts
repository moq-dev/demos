import * as Moq from "@moq/net";
import { sha256 as hash } from "@noble/hashes/sha2.js";
import { bytesToHex } from "@noble/hashes/utils.js";
import { type AssetRef, MAX_COARSE_BYTES, MAX_FINE_BYTES, type Manifest } from "./wire.ts";

export type AssetLevel = "coarse" | "fine";
export interface LoadedAsset {
	readonly bytes: Uint8Array;
	readonly level: AssetLevel;
	readonly ref: AssetRef;
}

/** Use the published pure TypeScript implementation for LAN pages without WebCrypto.
 * @noble/hashes avoids a second implementation and is exercised against the fixture digests. */
export function sha256(bytes: Uint8Array): string {
	return bytesToHex(hash(bytes));
}
async function digest(bytes: Uint8Array): Promise<string> {
	if (!globalThis.crypto?.subtle) return sha256(bytes);
	const result = await crypto.subtle.digest("SHA-256", bytes as BufferSource);
	return bytesToHex(new Uint8Array(result));
}

export function rejectExternalGlb(bytes: Uint8Array): void {
	if (bytes.length < 20) throw new Error("invalid GLB header");
	const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
	if (
		view.getUint32(0, true) !== 0x46546c67 ||
		view.getUint32(4, true) !== 2 ||
		view.getUint32(8, true) !== bytes.length
	)
		throw new Error("invalid GLB header");
	let offset = 12;
	let chunkIndex = 0;
	let sawJson = false;
	while (offset + 8 <= bytes.length) {
		const length = view.getUint32(offset, true);
		const type = view.getUint32(offset + 4, true);
		const end = offset + 8 + length;
		if (length % 4 || end > bytes.length) throw new Error("invalid GLB chunk");
		if (type === 0x4e4f534a) {
			if (sawJson || chunkIndex !== 0) throw new Error("invalid GLB JSON chunk");
			sawJson = true;
			const text = new TextDecoder().decode(bytes.subarray(offset + 8, end));
			let json: unknown;
			try {
				json = JSON.parse(text);
			} catch {
				throw new Error("invalid GLB JSON");
			}
			if (!json || typeof json !== "object" || Array.isArray(json)) throw new Error("invalid GLB JSON");
			const gltf = json as { asset?: { version?: unknown }; buffers?: unknown; images?: unknown };
			for (const list of [gltf.buffers, gltf.images]) {
				if (list === undefined) continue;
				if (!Array.isArray(list)) throw new Error("invalid GLB resource list");
				for (const item of list) {
					if (!item || typeof item !== "object" || Array.isArray(item)) throw new Error("invalid GLB resource");
					if ("uri" in item) throw new Error("external GLB URI is forbidden");
				}
			}
			if (gltf.asset?.version !== "2.0") throw new Error("expected glTF 2.0");
		}
		offset = end;
		chunkIndex++;
	}
	if (offset !== bytes.length || !sawJson) throw new Error("GLB JSON chunk is missing");
}
/** Validate an asset's exact bytes before handing it to a renderer. */
export async function validateAsset(ref: AssetRef, bytes: Uint8Array, kind?: "glb" | "spz"): Promise<void> {
	if (bytes.byteLength !== ref.bytes) throw new Error("asset byte length mismatch");
	if (bytes.byteLength === 0 || bytes.byteLength > MAX_FINE_BYTES) throw new Error("asset byte cap exceeded");
	if ((await digest(bytes)) !== ref.sha256) throw new Error("asset SHA-256 mismatch");
	if (kind === "glb") rejectExternalGlb(bytes);
}

/** Validation depends on the kind, so the same bytes under another kind must be checked again. */
export function cacheKey(kind: "glb" | "spz", ref: AssetRef): string {
	return `${kind}:${ref.sha256}`;
}

/** Share a transfer across references to the same digest and kind. */
export class AssetLoader {
	#tracks = new Map<Moq.Track.Subscriber, Moq.Group.Consumer | undefined>();
	readonly #cache: Map<string, Uint8Array>;
	readonly #pending = new Map<string, Promise<Uint8Array>>();
	readonly #shared: boolean;
	#closed = false;
	constructor(
		private broadcast: Pick<Moq.Broadcast.Consumer, "track">,
		readonly manifest: Manifest,
		private received: (bytes: number) => void = () => {},
		cache?: Map<string, Uint8Array>,
	) {
		this.#shared = !!cache;
		this.#cache = cache ?? new Map();
	}

	async load(id: string, level: AssetLevel): Promise<LoadedAsset> {
		if (this.#closed) throw new Error("Asset loader closed");
		const asset = this.manifest.assets[id];
		const ref = asset?.lods[level];
		if (!ref) throw new Error("Unknown asset level");
		if (ref.bytes <= 0 || ref.bytes > (level === "coarse" ? MAX_COARSE_BYTES : MAX_FINE_BYTES))
			throw new Error("Invalid asset length");
		const key = cacheKey(asset.kind, ref);
		let bytes = this.#cache.get(key);
		if (!bytes) {
			let pending = this.#pending.get(key);
			if (!pending) {
				pending = this.#read(ref, asset.kind, level);
				this.#pending.set(key, pending);
				void pending
					.then(
						(value) => {
							if (!this.#closed) this.#cache.set(key, value);
						},
						() => {},
					)
					.then(() => {
						if (this.#pending.get(key) === pending) this.#pending.delete(key);
					});
			}
			bytes = await pending;
		}
		return { bytes: await bytes, level, ref };
	}

	async #read(ref: AssetRef, kind: "glb" | "spz", level: AssetLevel) {
		const track = this.broadcast.track(ref.track).subscribe({
			ranges: [
				{
					start: { live: { min: Moq.Clock.Duration.ZERO, max: Moq.Clock.Duration.ZERO } },
					priority: level === "coarse" ? 1 : 0,
				},
			],
		});
		this.#tracks.set(track, undefined);
		try {
			const group = await track.recvGroup();
			if (!group) throw new Error("Missing asset group");
			if (this.#closed) {
				group.close();
				throw new Error("Asset loader closed");
			}
			this.#tracks.set(track, group);
			const bytes = new Uint8Array(ref.bytes);
			let offset = 0;
			for (;;) {
				const frame = await group.readFrame();
				if (!frame) break;
				const chunk = frame.payload;
				if (!chunk.length || chunk.length > 65536 || offset + chunk.length > ref.bytes)
					throw new Error("Invalid asset chunk");
				bytes.set(chunk, offset);
				offset += chunk.length;
			}
			if (offset !== ref.bytes || this.#closed) throw new Error("Incomplete asset group");
			await validateAsset(ref, bytes, kind);
			if (!this.#closed) this.received(bytes.length);
			return bytes;
		} finally {
			this.#tracks.get(track)?.close();
			track.close();
			this.#tracks.delete(track);
		}
	}

	/** Start coarse requests first. Serialize fine transfers to give live state headroom. */
	async stream(show: (id: string, asset: LoadedAsset) => Promise<void>, failed: (id: string, error: unknown) => void) {
		const ids = Object.keys(this.manifest.assets);
		const finalKeys = new Set(Object.values(this.manifest.assets).map(({ kind, lods }) => cacheKey(kind, lods.fine)));
		const present = async (id: string, level: AssetLevel) => {
			if (this.#closed) return;
			try {
				const loaded = await this.load(id, level);
				// Simple parts use one file for both levels, so its coarse request is already final.
				const final = loaded.ref.sha256 === this.manifest.assets[id].lods.fine.sha256;
				if (this.#closed) return;
				await show(id, final ? { ...loaded, level: "fine" } : loaded);
				const { kind, lods } = this.manifest.assets[id];
				if (!this.#closed && final && lods.coarse) {
					const key = cacheKey(kind, lods.coarse);
					if (!finalKeys.has(key)) this.#cache.delete(key);
				}
				return true;
			} catch (error) {
				if (this.#closed) return;
				const { kind, lods } = this.manifest.assets[id];
				if (level === "fine") this.#cache.delete(cacheKey(kind, lods.fine));
				failed(id, error);
				return false;
			}
		};
		let fine = Promise.resolve();

		const coarse = ids.map(async (id) => {
			const { kind, lods } = this.manifest.assets[id];
			// A cached final model may still be undecodable (or the previous
			// revision may have ended before decode). Keep the coarse fallback.
			const cached = this.#cache.has(cacheKey(kind, lods.fine));
			if (lods.coarse && !cached) {
				await present(id, "coarse");
				if (lods.coarse.sha256 === lods.fine.sha256) return;
			}
			fine = fine.then(async () => {
				const shown = await present(id, "fine");
				if (!shown && cached && lods.coarse && lods.coarse.sha256 !== lods.fine.sha256) await present(id, "coarse");
			});
		});
		await Promise.all(coarse);
		await fine;
		if (!this.#shared) this.#cache.clear();
	}

	close() {
		this.#closed = true;
		for (const [track, group] of this.#tracks) {
			group?.close();
			track.close();
		}
		this.#tracks.clear();
		this.#pending.clear();
		if (!this.#shared) this.#cache.clear();
	}
}
