// Everything measured about one live call's audio, on the publish media clock (milliseconds).
//
// Three sources feed it:
// - Your mic frames: `@moq/publish` stamps each with its capture time on this clock, so the media
//   timestamp the agent reports is already a local media-clock time.
// - The agent's `voice.json` (version 2): its view of the call on its own
//   monotonic clock.
// - The reply: `@moq/watch` reports the newest frame's arrival and cumulative decoder stats.
//
// The agent's clock is placed on ours NTP-style, from the fastest transit each way: request frames
// bound the offset from one side and reply frames from the other, so it needs no clock agreement.

import { origin } from "@moq/clock";
import type { Audio } from "@moq/watch";

// The agent's Opus frames, and the span each packet of a word covers.
export const FRAME_MS = 20;

type AudioStats = Pick<Audio.Stats, "frames" | "arrival" | "skips" | "underruns" | "stalls" | "late">;

/** A `voice.json` record. Unknown types are skipped. */
export type AgentRecord = { version?: number; type?: string; [key: string]: unknown };

/**
 * One frame of a word, as far as it has travelled. `delivered` is at the agent for your words and
 * played for its own; `buffered` is a reply frame here ahead of the playhead.
 */
export type Packet = "delivered" | "buffered" | "reordered" | "flight" | "interrupted" | "lost";

export interface MicFrame {
	capture: number; // local
	arrive: number; // agent
	reordered: boolean; // reached the agent after a frame captured later: retransmitted or reordered
}

export interface BufferedRange {
	start: number;
	end: number;
}

// @moq/watch can briefly split the decoded floor from the still-encoded tail while a packet and
// Opus pre-skip cross the decoder handoff. Keep that packet-sized seam in the visible lead while
// leaving real gaps distinct.
const BUFFER_LEAD_GAP_TOLERANCE_MS = 250;

export interface ReplyFrame {
	media: number; // reply media time
	arrive: number; // local
	late: boolean; // arrived behind the playhead, too late to play
	// Which publish carried it, once known. A barge-in starts a new track where the old one's
	// playhead was, so two tracks can hold the same media time.
	track?: string;
	published?: number; // agent
	played?: boolean;
	discarded?: boolean;
}

export interface Word {
	text: string;
	start: number; // local capture time for yours, reply media time for the agent's
	end: number;
	track?: string;
}

interface Publish {
	track: string;
	start: number; // reply media
	end: number;
	at: number; // agent
}

// A record's media time in milliseconds on its own track.
function ms(record: AgentRecord, field: string): number | undefined {
	const ticks = record[field];
	const scale = record.timescale;
	if (typeof ticks !== "number" || typeof scale !== "number" || scale <= 0) return undefined;
	return (ticks * 1000) / scale;
}

function agentMs(record: AgentRecord, field: string): number | undefined {
	const ns = record[field];
	return typeof ns === "number" ? ns / 1e6 : undefined;
}

// Insert keeping `list` sorted by `key`. Records arrive in about time order, so append in O(1)
// when already in order and otherwise scan from the back. Returns where it went.
function insert<T>(list: T[], item: T, key: (t: T) => number): number {
	const n = list.length;
	if (n === 0 || key(list[n - 1]) <= key(item)) {
		list.push(item);
		return n;
	}
	let i = n - 1;
	while (i > 0 && key(list[i - 1]) > key(item)) i--;
	list.splice(i, 0, item);
	return i;
}

// The first index satisfying a monotone predicate over a sorted list.
function first<T>(list: T[], matches: (item: T) => boolean): number {
	let lo = 0;
	let hi = list.length;
	while (lo < hi) {
		const mid = (lo + hi) >> 1;
		if (matches(list[mid])) hi = mid;
		else lo = mid + 1;
	}
	return lo;
}

// Single-pass lead calculation over already-valid ranges sorted by `start` ascending.
function sortedBufferLead(playhead: number, ranges: readonly BufferedRange[]): number {
	let found = false;
	let end = playhead;
	for (let i = 0; i < ranges.length; i++) {
		const range = ranges[i];
		if (!found) {
			if (range.start > playhead) return 0;
			if (playhead < range.end) {
				found = true;
				end = range.end;
			}
		} else if (range.start <= end + BUFFER_LEAD_GAP_TOLERANCE_MS) {
			if (range.end > end) end = range.end;
		} else {
			break;
		}
	}
	return found ? Math.max(0, (end - playhead) / 1000) : 0;
}

/**
 * The seconds of reply audio buffered ahead of a playhead.
 *
 * Only the range containing the playhead counts. Adjacent and overlapping ranges extend that
 * range, while a gap stops the lead. Media timestamps and range bounds are milliseconds.
 */
export function calculateBufferLead(
	playhead: number | undefined,
	ranges: readonly BufferedRange[],
	playing = true,
): number {
	if (!playing || playhead === undefined || !Number.isFinite(playhead) || ranges.length === 0) return 0;

	// Fast path: single-pass O(R) with zero allocation when ranges are sorted by `start` ascending.
	let prevStart = Number.NEGATIVE_INFINITY;
	let sorted = true;
	let found = false;
	let end = playhead;
	let stopped = false;
	for (let i = 0; i < ranges.length; i++) {
		const range = ranges[i];
		const { start, end: rEnd } = range;
		if (!Number.isFinite(start) || !Number.isFinite(rEnd) || rEnd <= start) continue;
		if (start < prevStart) {
			sorted = false;
			break;
		}
		prevStart = start;
		if (stopped) continue;
		if (!found) {
			if (start > playhead) stopped = true;
			else if (playhead < rEnd) {
				found = true;
				end = rEnd;
			}
		} else if (start <= end + BUFFER_LEAD_GAP_TOLERANCE_MS) {
			if (rEnd > end) end = rEnd;
		} else {
			stopped = true;
		}
	}
	if (sorted) return found ? Math.max(0, (end - playhead) / 1000) : 0;

	// Unsorted fallback: filter, sort once by `start` ascending, then single-pass O(R).
	const valid: BufferedRange[] = [];
	for (let i = 0; i < ranges.length; i++) {
		const range = ranges[i];
		if (Number.isFinite(range.start) && Number.isFinite(range.end) && range.end > range.start) valid.push(range);
	}
	valid.sort((a, b) => a.start - b.start);
	return sortedBufferLead(playhead, valid);
}

// No word lasts this long; a longer span is a timing bug, and gets no underline.
const MAX_WORD_MS = 10_000;

// Number of FRAME_MS slots a word spans, or 0 for invalid spans.
function slotCount(word: Word): number {
	const span = word.end - word.start;
	if (!(span >= 0 && span <= MAX_WORD_MS)) return 0;
	return Math.max(1, Math.round(span / FRAME_MS));
}

// Module-internal friend accessors so `transcript.ts` and `session.ts` stay fast without widening
// the published `@moq/demo-voice/embed` class surfaces.
let timelinePruner: (timeline: Timeline, before: number) => void;
let timelineCounter: (timeline: Timeline) => number;
let callMicRewindReader: (log: CallLog) => number;
let callReplyRewindReader: (log: CallLog) => number;

/** Internal: drop remembered timeline records strictly below `before`. */
export function pruneTimeline(timeline: Timeline, before: number) {
	timelinePruner(timeline, before);
}

/** Internal: count of retained deduplication entries in `timeline` (for tests). */
export function timelineSize(timeline: Timeline): number {
	return timelineCounter(timeline);
}

/** Internal: monotonic rewind counter bumped on out-of-order mic arrivals. */
export function callMicRewind(log: CallLog): number {
	return callMicRewindReader(log);
}

/** Internal: monotonic rewind counter bumped on late/out-of-order reply frames, reclaims, or retires. */
export function callReplyRewind(log: CallLog): number {
	return callReplyRewindReader(log);
}

/** Internal: newest captured mic timestamp seen so far, if any. */
export function callMicTail(log: CallLog): number | undefined {
	return log.mic.at(-1)?.capture;
}

/**
 * Applies each `voice.json` record once across the window restating itself on every resubscribe.
 *
 * The worker restarting a call's pipeline under the same call id starts a new producer counting
 * from 0, so an index alone can't tell a restated record from a new one: a repeated index with a
 * different record means a new producer, and everything from that index on is forgotten.
 */
export class Timeline {
	#applied = new Map<number, string>();
	#floor = 0;
	#ordered = true;
	#lastInserted = -1;

	static {
		timelinePruner = (timeline, before) => timeline.#prune(before);
		timelineCounter = (timeline) => timeline.#applied.size;
	}

	#prune(before: number) {
		if (before <= this.#floor) return;
		this.#floor = before;
		for (const i of this.#applied.keys()) {
			if (i < before) this.#applied.delete(i);
			else if (this.#ordered) break;
		}
	}

	/** Whether the record at `index` is new and should be applied. */
	accept(index: number, record: AgentRecord): boolean {
		const key = JSON.stringify(record);
		const prior = this.#applied.get(index);
		if (prior === key) return false;
		if (prior !== undefined) {
			for (const i of this.#applied.keys()) if (i >= index) this.#applied.delete(i);
		} else if (index < this.#floor) {
			// Below the pruned window floor: the producer restarted from an earlier index.
			this.#applied.clear();
			this.#floor = index;
			this.#ordered = true;
			this.#lastInserted = -1;
		}
		if (index < this.#lastInserted) this.#ordered = false;
		else this.#lastInserted = index;
		this.#applied.set(index, key);
		return true;
	}
}

export class CallLog {
	mic: MicFrame[] = [];
	reply: ReplyFrame[] = [];
	// Reply media the player holds but has not played: received, decoded or not.
	buffered: BufferedRange[] = [];
	// The current reply track has ended, although its decoded tail may still be buffered.
	replyFinished = false;
	// Cumulative decoder counters, used to explain skipped or late reply audio.
	audio: AudioStats = { frames: 0, skips: 0, underruns: 0, stalls: 0, late: 0 };
	// In the order the agent settled on them, which is the order they were said.
	userWords: Word[] = [];
	agentWords: Word[] = [];
	// The STT's latest interim result for your words since its last final ones.
	interims: Word[] = [];
	#interimAt?: number;
	// Whether the reply is playing, and when it last stopped.
	#replying = false;
	#replyStopped?: number;
	publishes: Publish[] = [];
	// The longest publish, which bounds how far back one can still hold a media time.
	#longest = 0;
	// Freeze playback at a barge-in. A replacement can reuse that track's media times.
	#retired = new Map<string, number>();
	// Active (unretired) reply frames indexed by track so barge-in `retire` is O(track), not O(call).
	#trackFrames = new Map<string, ReplyFrame[]>();
	// A reconnect restates the window, so a word can come twice.
	#seen = new Set<string>();
	// The reply's media time only moves forward, across track changes too.
	#head?: number;
	// The first reply frame playback hasn't considered yet, in media order.
	#playedCursor = 0;
	// `reset()` marks a barge-in before the player reports its replacement playhead.
	#leadReset = false;
	// Incremented when an event can mutate a previously settled word (out-of-order frame, retire, reclaim).
	#micRewindSeq = 0;
	#replyRewindSeq = 0;

	static {
		callMicRewindReader = (log) => log.#micRewindSeq;
		callReplyRewindReader = (log) => log.#replyRewindSeq;
	}

	// The fastest transit each way, each including the clock offset.
	minUp?: number; // agent - local
	minDown?: number; // local - agent

	/** Agent time minus local time, once both directions have been measured. */
	get offset(): number | undefined {
		if (this.minUp === undefined || this.minDown === undefined) return undefined;
		return (this.minUp - this.minDown) / 2;
	}

	/** The most the offset can be wrong by: half the fastest round trip. */
	get error(): number | undefined {
		if (this.minUp === undefined || this.minDown === undefined) return undefined;
		return (this.minUp + this.minDown) / 2;
	}

	/** Ingest one `voice.json` record. */
	agent(record: AgentRecord) {
		if (record.version !== 2) return;
		switch (record.type) {
			case "arrival": {
				const capture = ms(record, "media_ticks");
				const arrive = agentMs(record, "arrival_ns");
				if (capture === undefined || arrive === undefined) return;
				const frame = { capture, arrive, reordered: false };
				const at = insert(this.mic, frame, (f) => f.capture);
				if (at < this.mic.length - 1) this.#micRewindSeq++;
				for (let i = at + 1; i < this.mic.length && !frame.reordered; i++) {
					frame.reordered = this.mic[i].arrive < arrive;
				}
				const up = arrive - capture;
				if (this.minUp === undefined || up < this.minUp) this.minUp = up;
				return;
			}
			case "word": {
				const start = ms(record, "start_ticks");
				const end = ms(record, "end_ticks");
				if (typeof record.text !== "string" || start === undefined || end === undefined) return;
				const track = typeof record.track === "string" ? record.track : undefined;
				const key = `word:${record.speaker}:${track}:${start}:${record.text}`;
				if (this.#seen.has(key)) return;
				this.#seen.add(key);
				const word = { text: record.text, start, end, track };
				if (record.speaker === "user") {
					this.userWords.push(word);
					// A final result settles the interims it covers.
					this.interims = this.interims.filter((w) => w.start >= end);
				} else if (record.speaker === "agent") this.agentWords.push(word);
				return;
			}
			case "interim": {
				const start = ms(record, "start_ticks");
				const end = ms(record, "end_ticks");
				const at = agentMs(record, "at_ns");
				if (typeof record.text !== "string" || start === undefined || end === undefined || at === undefined) return;
				// One result's words share its time, and each result restates the words since the last final.
				if (at !== this.#interimAt) {
					this.#interimAt = at;
					this.interims = [];
				}
				this.interims.push({ text: record.text, start, end });
				return;
			}
			case "publish": {
				const start = ms(record, "start_ticks");
				const end = ms(record, "end_ticks");
				const at = agentMs(record, "at_ns");
				if (typeof record.track !== "string" || start === undefined || end === undefined || at === undefined) return;
				// A reconnect restates the window, and a repeated publish would look like an overlapping one.
				const key = `publish:${record.track}:${start}:${at}`;
				if (this.#seen.has(key)) return;
				this.#seen.add(key);
				const publish = { track: record.track, start, end, at };
				insert(this.publishes, publish, (p) => p.start);
				this.#longest = Math.max(this.#longest, end - start);
				// The audio can beat its own record here, leaving a frame on the retired track's publish
				// of the same media time; the newest publish sent before it arrived claims it.
				// The first unambiguous match seeds the clock, so preserve media order.
				let claimed = false;
				for (let i = first(this.reply, (f) => f.media >= start); i < this.reply.length; i++) {
					const frame = this.reply[i];
					if (frame.media >= end) break;
					if (frame.published !== undefined && frame.published >= at) continue;
					if (!this.#sentBefore(at, frame.arrive)) continue;
					// A replacement can reclaim an already skipped, discarded frame.
					if (frame.discarded) this.#playedCursor = Math.min(this.#playedCursor, i);
					this.#published(frame);
					claimed = true;
				}
				if (claimed) this.#replyRewindSeq++;
				return;
			}
			case "retire": {
				if (typeof record.track !== "string") return;
				if (this.#retired.has(record.track)) return;
				this.#retired.set(record.track, this.#head ?? 0);
				const frames = this.#trackFrames.get(record.track);
				if (frames) {
					for (const frame of frames) {
						if (frame.track === record.track) this.#discard(frame);
					}
					this.#trackFrames.delete(record.track);
				}
				this.#replyRewindSeq++;
				return;
			}
		}
	}

	/** Whether a publish at agent time `at` can have been sent before local time `arrive`. */
	#sentBefore(at: number, arrive: number): boolean {
		// Trusting the offset's midpoint would turn away the faster frames that would refine it.
		const offset = this.offset;
		const error = this.error;
		return offset === undefined || error === undefined || at - offset - error <= arrive;
	}

	#published(frame: ReplyFrame) {
		// Count all overlapping publishes, even ones too new to have sent this frame.
		// Only an unambiguous transit can refine the clock estimate.
		let publish: Publish | undefined;
		let holders = 0;
		for (let i = first(this.publishes, (p) => p.start > frame.media) - 1; i >= 0; i--) {
			const p = this.publishes[i];
			if (p.start + this.#longest <= frame.media) break;
			if (frame.media >= p.end) continue;
			holders++;
			if ((!publish || p.at > publish.at) && this.#sentBefore(p.at, frame.arrive)) publish = p;
		}
		if (!publish) return;
		// A frame claimed from a retired track is not what that retirement discarded.
		const previousTrack = frame.track;
		if (previousTrack !== undefined && previousTrack !== publish.track) frame.discarded = false;
		frame.track = publish.track;
		frame.published = publish.at;
		const down = frame.arrive - publish.at;
		if (holders === 1 && (this.minDown === undefined || down < this.minDown)) this.minDown = down;
		if (this.#retired.has(publish.track)) {
			this.#discard(frame);
		} else if (previousTrack !== publish.track) {
			let list = this.#trackFrames.get(publish.track);
			if (!list) {
				list = [];
				this.#trackFrames.set(publish.track, list);
			}
			list.push(frame);
		}
	}

	/** What a retired track still held never plays. */
	#discard(frame: ReplyFrame) {
		if (!frame.played) frame.discarded = true;
	}

	/** A reply frame as `@moq/watch` received it. A `late` one still plays if playback stalled short of it. */
	received(media: number, arrive: number, late: boolean) {
		const frame: ReplyFrame = { media, arrive, late: late && media < (this.#head ?? Number.POSITIVE_INFINITY) };
		this.#published(frame);
		const index = insert(this.reply, frame, (f) => f.media);
		this.#playedCursor = Math.min(this.#playedCursor, index);
		if (
			index < this.reply.length - 1 ||
			(this.#head !== undefined && media < this.#head) ||
			(frame.track === undefined && this.#retired.size > 0)
		) {
			this.#replyRewindSeq++;
		}
	}

	/** A stats update can cover several frames, or just a stall with no new frame. */
	audioStats(stats: AudioStats) {
		const frames = stats.frames - this.audio.frames;
		const late = stats.late - this.audio.late;
		this.audio = stats;
		if (!stats.arrival || frames <= 0) return;
		// Only the newest arrival is sampled. We know it was late only if the entire batch was.
		const { timestamp, wall } = stats.arrival;
		this.received(timestamp.asMillis(), wall.asUnixMillis() - origin().asUnixMillis(), late === frames);
	}

	/** The reply media the player holds, which runs ahead of the arrivals its decoder has reached. */
	buffer(ranges: readonly BufferedRange[]) {
		const valid: BufferedRange[] = [];
		for (let i = 0; i < ranges.length; i++) {
			const { start, end } = ranges[i];
			if (Number.isFinite(start) && Number.isFinite(end) && end > start) valid.push({ start, end });
		}
		valid.sort((a, b) => a.start - b.start);
		this.buffered = valid;
	}

	/** Seconds of contiguous reply audio buffered ahead of the current playhead. */
	get bufferLead(): number {
		if (this.#leadReset) return 0;
		return calculateBufferLead(this.#head, this.buffered, this.#replying);
	}

	/** Clear the displayed lead immediately when the player drops a reply on barge-in. */
	reset() {
		this.buffered = [];
		this.#leadReset = true;
	}

	/** The reply's playhead is at `media`, or nothing is playing. */
	playhead(media: number | undefined) {
		// An idle player reports zero.
		if (media === undefined || (this.#head !== undefined && media < this.#head)) return;
		this.#head = media;
		this.#leadReset = false;
		while (this.#playedCursor < this.reply.length) {
			const frame = this.reply[this.#playedCursor];
			// Strictly past its start: the ring's read index sits on the first frame before playing any of it.
			if (frame.media >= media) break;
			if (!frame.discarded) frame.played = true;
			this.#playedCursor++;
		}
	}

	/** Your word's frames, one per FRAME_MS, as the agent received them. */
	sent(word: Word): Packet[] {
		const count = slotCount(word);
		if (count === 0) return [];
		const out = new Array<Packet>(count);
		for (let k = 0; k < count; k++) {
			const t = word.start + (k + 0.5) * FRAME_MS;
			// The frame whose 20 ms holds this slot's middle.
			const i = first(this.mic, (f) => f.capture > t - FRAME_MS);
			const frame = this.mic[i];
			if (!frame || frame.capture > t) out[k] = "flight";
			else out[k] = frame.reordered ? "reordered" : "delivered";
		}
		return out;
	}

	/** Whether reply audio is currently playing. */
	get isReplying(): boolean {
		return this.#replying;
	}

	/** The reply started or stopped playing at local time `at`. */
	replying(playing: boolean, at: number) {
		if (this.#replying && !playing) this.#replyStopped = at;
		this.#replying = playing;
	}

	/**
	 * Your audio the STT has not made words of, up to `now`: its frames, as far as they have got.
	 * Nothing while the reply plays, and it starts over once it stops.
	 */
	pending(now: number): Packet[] | undefined {
		const first = this.mic[0];
		if (this.#replying || !first) return undefined;
		const none = Number.NEGATIVE_INFINITY;
		let start = Math.max(first.capture, this.#replyStopped ?? none, this.userWords.at(-1)?.end ?? none);
		for (const word of this.interims) start = Math.max(start, word.end);
		// A long quiet stretch shows its end, kept under the longest span `slots` draws.
		start = Math.max(start, now - MAX_WORD_MS + FRAME_MS);
		if (now - start < FRAME_MS) return undefined;
		return this.sent({ text: "", start, end: now });
	}

	/** The agent's word's frames, one per FRAME_MS, as they reached you. */
	heard(word: Word): Packet[] {
		const count = slotCount(word);
		if (count === 0) return [];
		const out = new Array<Packet>(count);
		const retired = word.track === undefined ? undefined : this.#retired.get(word.track);
		const buffered = this.buffered;
		for (let k = 0; k < count; k++) {
			const t = word.start + (k + 0.5) * FRAME_MS;
			let packet: Packet | undefined;
			for (let i = first(this.reply, (f) => f.media > t - FRAME_MS); i < this.reply.length; i++) {
				const frame = this.reply[i];
				if (frame.media > t) break;
				// A frame can beat the record of the track that carries it.
				if (frame.track !== undefined && word.track !== undefined && frame.track !== word.track) continue;
				if (frame.discarded) packet = "interrupted";
				else if (frame.late) packet = "lost";
				else packet = frame.played ? "delivered" : "buffered";
				break;
			}
			if (packet === undefined) {
				// Between arrival samples, estimate delivery from playback. Aggregate skips don't say
				// which frames were lost, and a later track's playhead cannot advance a retired one.
				if (retired !== undefined) packet = t < retired ? "delivered" : "interrupted";
				else if (this.#head !== undefined && t < this.#head) packet = "delivered";
				else {
					// The decoder reports a frame only once playback nears it; the player holds it before that.
					packet = "flight";
					for (let b = 0; b < buffered.length; b++) {
						const r = buffered[b];
						if (t >= r.start && t < r.end) {
							packet = "buffered";
							break;
						}
					}
				}
			}
			out[k] = packet;
		}
		return out;
	}
}

// Words as compared across the transcript and `voice.json`: case and punctuation aside.
function norm(text: string): string {
	return text
		.normalize("NFKD")
		.toLowerCase()
		.replace(/[^\p{L}\p{N}]/gu, "");
}

// How far either side may run ahead on one matching word: the transcript and `voice.json` each
// leave words out.
const SKIP = 4;

// Single shared matching step used by both stateless `align()` and incremental `Aligner`.
function matchAt(
	key: string,
	nextKey: string | undefined,
	timedNorms: readonly string[],
	next: number,
): { index: number; usedLookahead: boolean } | undefined {
	if (!key) return undefined;
	const nTimed = timedNorms.length;
	for (let i = next; i < nTimed; i++) {
		if (timedNorms[i] !== key) continue;
		// Further ahead, a common word alone could skip a stretch; the next word matching too means
		// the two sides have met again.
		const lookahead = i >= next + SKIP;
		if (lookahead && (nextKey === undefined || i + 1 >= nTimed || timedNorms[i + 1] !== nextKey)) continue;
		return { index: i, usedLookahead: lookahead };
	}
	return undefined;
}

type AlignedEntry = {
	norm: string;
	word?: Word;
	nextAfter: number;
	usedLookahead: boolean;
};

/**
 * Resumable, incremental matcher sharing the exact same rule as {@link align}.
 *
 * Unmatched tokens past their `SKIP` window are indexed by their 2-word lookahead bigram so an
 * untimed filler early in a call does not force later appends to rescan from that token, while
 * any newly appended matching bigram still rewinds and produces the exact full-recompute result.
 */
export class Aligner {
	#entries: AlignedEntry[] = [];
	#timed?: readonly Word[];
	#timedNorms: string[] = [];
	#frontier = 0;
	#unmatchedLog: { k: number; bigram: string }[] = [];
	#unmatchedBigrams = new Map<string, number[]>();
	#dirty = true;

	get length(): number {
		return this.#entries.length;
	}

	push(text: string) {
		this.#entries.push({ norm: norm(text), nextAfter: 0, usedLookahead: false });
		this.#dirty = true;
	}

	truncate(length: number) {
		if (length >= this.#entries.length) return;
		this.#entries.length = length;
		if (this.#frontier > length) this.#frontier = length;
		// The new tail's match or lookahead bigram may have depended on the popped next token.
		if (this.#frontier > 0 && this.#frontier === length) {
			const tail = this.#entries[length - 1];
			if (tail.usedLookahead || (tail.norm && !tail.word)) this.#frontier--;
		}
		this.#popUnmatchedFrom(this.#frontier);
		this.#dirty = true;
	}

	reset() {
		this.#entries.length = 0;
		this.#timed = undefined;
		this.#timedNorms.length = 0;
		this.#frontier = 0;
		this.#unmatchedLog.length = 0;
		this.#unmatchedBigrams.clear();
		this.#dirty = true;
	}

	#popUnmatchedFrom(fromK: number) {
		while (this.#unmatchedLog.length > 0 && this.#unmatchedLog[this.#unmatchedLog.length - 1].k >= fromK) {
			const entry = this.#unmatchedLog.pop();
			if (!entry) break;
			const stack = this.#unmatchedBigrams.get(entry.bigram);
			if (stack) {
				stack.pop();
				if (stack.length === 0) this.#unmatchedBigrams.delete(entry.bigram);
			}
		}
	}

	#recordUnmatched(k: number, bigram: string) {
		this.#unmatchedLog.push({ k, bigram });
		let stack = this.#unmatchedBigrams.get(bigram);
		if (!stack) {
			stack = [];
			this.#unmatchedBigrams.set(bigram, stack);
		}
		stack.push(k);
	}

	/** Advance alignment and return the number of token positions inspected (used in tests). */
	align(timed: readonly Word[], onChange: (index: number, word: Word | undefined) => void): number {
		if (!this.#dirty && timed === this.#timed && timed.length === this.#timedNorms.length) return 0;
		if (timed !== this.#timed || timed.length < this.#timedNorms.length) {
			this.#timed = timed;
			this.#timedNorms = timed.map((w) => norm(w.text));
			this.#frontier = 0;
			this.#unmatchedLog.length = 0;
			this.#unmatchedBigrams.clear();
		} else if (timed.length > this.#timedNorms.length) {
			const oldLen = this.#timedNorms.length;
			for (let i = oldLen; i < timed.length; i++) this.#timedNorms.push(norm(timed[i].text));
			// Only newly completed timed bigrams can satisfy a previously skipped unmatched token.
			if (this.#unmatchedBigrams.size > 0) {
				for (let i = Math.max(0, oldLen - 1); i < timed.length - 1; i++) {
					const stack = this.#unmatchedBigrams.get(`${this.#timedNorms[i]}\0${this.#timedNorms[i + 1]}`);
					if (stack && stack.length > 0 && stack[0] < this.#frontier) {
						this.#frontier = stack[0];
					}
				}
			}
		}

		this.#popUnmatchedFrom(this.#frontier);
		const entries = this.#entries;
		const nTokens = entries.length;
		const start = this.#frontier;
		if (start >= nTokens) {
			this.#dirty = false;
			return 0;
		}

		const timedNorms = this.#timedNorms;
		const nTimed = timedNorms.length;
		let next = start > 0 ? entries[start - 1].nextAfter : 0;
		let nextFrontier = start;
		let advancing = true;

		for (let k = start; k < nTokens; k++) {
			const entry = entries[k];
			const nextKey = k + 1 < nTokens ? entries[k + 1].norm : undefined;
			const nextBefore = next;
			const hit = matchAt(entry.norm, nextKey, timedNorms, next);
			const matchedWord = hit ? timed[hit.index] : undefined;
			const usedLookahead = hit ? hit.usedLookahead : false;
			if (hit) next = hit.index + 1;
			if (entry.word !== matchedWord) {
				entry.word = matchedWord;
				onChange(k, matchedWord);
			}
			entry.nextAfter = next;
			entry.usedLookahead = usedLookahead;
			if (advancing) {
				if (!entry.norm || hit !== undefined) {
					nextFrontier = k + 1;
				} else if (nextKey !== undefined && nextBefore + SKIP <= nTimed) {
					this.#recordUnmatched(k, `${entry.norm}\0${nextKey}`);
					nextFrontier = k + 1;
				} else {
					advancing = false;
				}
			}
		}
		this.#frontier = nextFrontier;
		this.#dirty = false;
		return nTokens - start;
	}
}

/**
 * Pair each transcript word with the timed word it is, in order. The transcript shows what was
 * said; `voice.json` leaves out any word it could not time, so a word without a match is undefined.
 */
export function align(texts: string[], words: Word[]): (Word | undefined)[] {
	const keys = texts.map(norm);
	const timed = words.map((w) => norm(w.text));
	let next = 0;
	return keys.map((key, k) => {
		const hit = matchAt(key, k + 1 < keys.length ? keys[k + 1] : undefined, timed, next);
		if (!hit) return undefined;
		next = hit.index + 1;
		return words[hit.index];
	});
}
