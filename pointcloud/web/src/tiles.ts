import * as Moq from "@moq/net";
import { type Camera, detail, visible } from "./camera.ts";
import { decode, type Frame, HEADER, type Lod, type Manifest, STRIDE, type Tile } from "./wire.ts";

const LEAVE_MS = 250;

export interface DrawTile {
	lod: Lod;
	frame?: Frame & { lod: Lod };
}

interface Pull extends DrawTile {
	track: Moq.Track.Subscriber;
	pending: Set<Moq.Group.Consumer>;
	last?: bigint;
	since: number;
	frames: number;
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

/** A single broadcast incarnation. At most one subscription and one displayed frame per tile. */
export class Tiles {
	readonly active: ReadonlyMap<Tile, DrawTile>;
	readonly stats: Stats = { fine: 0, coarse: 0, pointsPerSecond: 0, bitsPerSecond: 0, saved: 1 };
	readonly manifest: Manifest;
	#broadcast: Moq.Broadcast.Consumer;
	#pulls = new Map<Tile, Pull>();
	#retry = new Map<Tile, number>();
	#limited = new Set<Tile>();
	#nextProbe = 0;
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
				const lod = this.#lod(tile, camera, pull);
				if (!pull || lod !== pull.lod) {
					if ((this.#retry.get(tile) ?? 0) > now) continue;
					if (pull) this.#drop(tile, pull);
					// Join at the edge. Let a slow frame finish within the producer's
					// retention window, unless a newer frame finishes first.
					const live = { min: Moq.Clock.Duration.ZERO, max: Moq.Clock.Duration.secs(1) };
					const priority = lod === "coarse" ? 1 : 0;
					const track = this.#broadcast
						.track(tile.lods[lod].track)
						.subscribe({ ranges: [{ start: { live }, priority }] });
					// Keep the previous layer's last live frame while the new one wakes.
					pull = {
						track,
						lod,
						since: now,
						frames: 0,
						pending: new Set(),
						frame: pull?.frame,
						received: pull?.received,
					};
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

	#lod(tile: Tile, camera: Camera, pull?: Pull): Lod {
		if (detail(tile, camera.eye, pull?.lod) === "coarse") return "coarse";

		// Newer groups may repeatedly preempt a fine tile on a slow link. Count
		// complete, advancing frames, including the case where none arrive at all.
		const window = Math.max(1000, 3000 / this.manifest.targetHz);
		if (pull?.lod === "fine" && this.#now - pull.since >= window) {
			const expected = ((this.#now - pull.since) * this.manifest.targetHz) / 1000;
			if (pull.frames < expected * 0.5) {
				this.#nextProbe = this.#now + 8000;
				this.#limited.add(tile);
			}
			pull.since = this.#now;
			pull.frames = 0;
		}

		if (this.#limited.has(tile)) {
			// Keep coarse coverage while testing one upgrade at a time.
			if (this.#now < this.#nextProbe || !pull?.frame) return "coarse";
			this.#limited.delete(tile);
			this.#nextProbe = this.#now + 3 * window;
		}
		return "fine";
	}

	async #read(tile: Tile, pull: Pull) {
		try {
			while (this.#pulls.get(tile) === pull) {
				const group = await pull.track.recvGroup();
				if (!group) break;
				if (this.#pulls.get(tile) !== pull || (pull.last !== undefined && group.start <= pull.last)) {
					group.close();
					continue;
				}
				pull.pending.add(group);
				void this.#receive(tile, pull, group);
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

	// Read groups independently so an incomplete older picture cannot hold up the newest.
	async #receive(tile: Tile, pull: Pull, group: Moq.Group.Consumer) {
		try {
			const raw = await group.readFrame().catch(() => undefined);
			if (!raw || this.#pulls.get(tile) !== pull) return;
			this.#bytes += raw.payload.byteLength;
			const frame = decode(raw.payload, tile.lods[pull.lod].maxPoints);
			if (!frame || frame.timestamp !== group.start || (pull.last !== undefined && frame.timestamp <= pull.last))
				return;
			for (const older of pull.pending) if (older.start < group.start) older.close();
			// The first frame can predate a long sleep. Never compare producer and client clocks.
			const awake = pull.last !== undefined;
			pull.last = frame.timestamp;
			if (!awake) {
				// Measure delivery after startup. A silent track still times out from subscribe.
				pull.since = this.#now;
				return;
			}
			if (pull.frame && frame.timestamp <= pull.frame.timestamp) return;
			pull.frame = { ...frame, lod: pull.lod };
			pull.received = this.#now;
			pull.frames++;
			this.#points += frame.count;
		} finally {
			pull.pending.delete(group);
			group.close();
		}
	}

	#drop(tile: Tile, pull: Pull) {
		this.#pulls.delete(tile);
		for (const group of pull.pending) group.close();
		pull.track.close();
	}

	close() {
		this.#closed = true;
		for (const [tile, pull] of this.#pulls) this.#drop(tile, pull);
	}
}
