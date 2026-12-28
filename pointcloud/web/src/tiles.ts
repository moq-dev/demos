import type * as Moq from "@moq/net";
import { type Camera, detail, visible } from "./camera.ts";
import { decode, type Frame, HEADER, type Lod, type Manifest, STRIDE, type Tile } from "./wire.ts";

const LEAVE_MS = 250;

export interface DrawTile {
	lod: Lod;
	frame?: Frame;
}

interface Pull extends DrawTile {
	track: Moq.Track.Subscriber;
	group?: Moq.Group.Consumer;
	outsideSince?: number;
	received?: number;
}

export interface Stats {
	fine: number;
	coarse: number;
	pointsPerSecond: number;
	bitsPerSecond: number;
	/** Fraction of the full-detail point payload avoided at the manifest budgets. */
	saved: number;
}

/** A single broadcast incarnation. At most one subscription and one pending frame per tile. */
export class Tiles {
	readonly active: ReadonlyMap<Tile, DrawTile>;
	readonly stats: Stats = { fine: 0, coarse: 0, pointsPerSecond: 0, bitsPerSecond: 0, saved: 1 };
	readonly manifest: Manifest;
	#broadcast: Moq.Broadcast.Consumer;
	#pulls = new Map<Tile, Pull>();
	#retry = new Map<Tile, number>();
	#since?: number;
	#now = 0;
	#bytes = 0;
	#points = 0;
	#closed = false;

	constructor(broadcast: Moq.Broadcast.Consumer, manifest: Manifest) {
		this.#broadcast = broadcast;
		this.manifest = manifest;
		this.active = this.#pulls;
	}

	update(camera: Camera, now: number) {
		if (this.#closed) return;
		this.#now = now;
		const { stats } = this;
		stats.fine = stats.coarse = 0;
		let all = 0;
		let selected = 0;
		for (const tile of this.manifest.tiles) {
			all += HEADER + STRIDE * tile.lods.fine.maxPoints;
			let pull = this.#pulls.get(tile);
			if (visible(tile, camera.matrix, pull ? 0.08 : 0)) {
				const lod = detail(tile, camera.eye, pull?.lod);
				if (!pull || lod !== pull.lod) {
					if ((this.#retry.get(tile) ?? 0) > now) continue;
					if (pull) this.#drop(tile, pull);
					const track = this.#broadcast.track(tile.lods[lod].track).subscribe();
					// Keep the previous layer's last live frame while the new one wakes.
					pull = { track, lod, frame: pull?.frame, received: pull?.received };
					this.#pulls.set(tile, pull);
					void this.#read(tile, pull);
				}
				pull.outsideSince = undefined;
			} else if (pull) {
				pull.outsideSince ??= now;
				if (now - pull.outsideSince >= LEAVE_MS) {
					this.#drop(tile, pull);
					continue;
				}
			}
			if (!pull) continue;
			if (pull.received !== undefined && now - pull.received > Math.max(1500, 3000 / this.manifest.targetHz)) {
				pull.frame = undefined;
			}
			stats[pull.lod]++;
			selected += HEADER + STRIDE * tile.lods[pull.lod].maxPoints;
		}
		stats.saved = Math.max(0, 1 - selected / all);
		this.#since ??= now;
		const elapsed = now - this.#since;
		if (elapsed >= 500) {
			stats.pointsPerSecond = (this.#points * 1000) / elapsed;
			stats.bitsPerSecond = (this.#bytes * 8000) / elapsed;
			this.#since = now;
			this.#bytes = this.#points = 0;
		}
	}

	async #read(tile: Tile, pull: Pull) {
		let last: bigint | undefined;
		try {
			while (this.#pulls.get(tile) === pull) {
				// The default zero-delay subscription skips superseded groups, including
				// rejecting an incomplete read when a newer group overtakes it.
				const group = await pull.track.recvGroup();
				if (!group) break;
				try {
					if (this.#pulls.get(tile) !== pull) return;
					pull.group = group;
					const raw = await group.readFrame().catch(() => undefined);
					if (!raw || this.#pulls.get(tile) !== pull) continue;
					this.#bytes += raw.payload.byteLength;
					const frame = decode(raw.payload, tile.lods[pull.lod].maxPoints);
					if (!frame || frame.timestamp !== group.start || (last !== undefined && frame.timestamp <= last)) continue;
					// The first frame can predate a long sleep. Never compare producer and client clocks.
					const awake = last !== undefined;
					last = frame.timestamp;
					if (!awake || (pull.frame && frame.timestamp <= pull.frame.timestamp)) continue;
					pull.frame = frame;
					pull.received = this.#now;
					this.#points += frame.count;
				} finally {
					group.close();
					pull.group = undefined;
				}
			}
		} catch {
			// A failed tile can be retried independently of all the others.
		} finally {
			if (this.#pulls.get(tile) === pull) {
				this.#drop(tile, pull);
				this.#retry.set(tile, this.#now + 1000);
			}
		}
	}

	#drop(tile: Tile, pull: Pull) {
		this.#pulls.delete(tile);
		pull.group?.close();
		pull.track.close();
	}

	close() {
		this.#closed = true;
		for (const [tile, pull] of this.#pulls) this.#drop(tile, pull);
	}
}
