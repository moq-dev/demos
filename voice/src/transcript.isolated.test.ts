import { describe, expect, test } from "bun:test";
import { MediaClock } from "@moq/publish";
import { Effect } from "@moq/signals";
import * as fc from "fast-check";
import "../../shared/test/test-dom.ts";
import { align, CallLog, FRAME_MS, type Packet, Timeline } from "./call.ts";
import type { Turn } from "./session.ts";
import { mountTranscript } from "./transcript.ts";

const VOCAB = ["hello", "world", "the", "quick", "fox", "um", "Café!", "can't", "---", "voice", "audio", "stop"];

type TurnSnapshot = {
	who: string;
	spans: { text: string; interim: boolean; bg: string; cut: boolean }[];
};

type DomSnapshot = {
	hidden: boolean;
	turns: TurnSnapshot[];
	stats: string;
	hasPending: boolean;
	pendingBg: string;
	pendingWidth: string;
};

function words(text: string): string[] {
	return text.split(/\s+/).filter(Boolean);
}

function expectedBackground(packets: Packet[]): { bg: string; cut: boolean } {
	const stops: string[] = [];
	let from = 0;
	packets.forEach((packet, i) => {
		if (packets[i + 1] === packet) return;
		const to = ((i + 1) / packets.length) * 100;
		stops.push(`var(--_${packet}) ${from}% ${to}%`);
		from = to;
	});
	return {
		bg: stops.length ? `linear-gradient(to right, ${stops.join(", ")})` : "",
		cut: packets.length > 0 && packets.every((packet) => packet === "interrupted"),
	};
}

/** Full-recompute reference oracle with zero incremental state. */
function referenceSnapshot(turns: readonly Turn[], log: CallLog | undefined, live: boolean): DomSnapshot {
	const pending = live ? log?.pending(MediaClock.now().asMillis()) : undefined;
	const hidden = !log || (!turns.length && !pending);
	if (!log || hidden) {
		return { hidden: true, turns: [], stats: "", hasPending: false, pendingBg: "", pendingWidth: "" };
	}

	const youTexts: string[] = [];
	const aiTexts: string[] = [];
	const interimTexts: string[] = [];
	for (const turn of turns) {
		for (const w of words(turn.text)) (turn.who === "you" ? youTexts : aiTexts).push(w);
		for (const w of words(turn.interim)) interimTexts.push(w);
	}
	const matchedYou = align(youTexts, log.userWords);
	const matchedAi = align(aiTexts, log.agentWords);
	const matchedInterim = align(interimTexts, log.interims);

	let youIdx = 0;
	let aiIdx = 0;
	let interimIdx = 0;
	const turnSnaps: TurnSnapshot[] = turns.map((turn) => {
		const spans: TurnSnapshot["spans"] = [];
		for (const text of words(turn.text)) {
			const word = turn.who === "you" ? matchedYou[youIdx++] : matchedAi[aiIdx++];
			const packets = word ? (turn.who === "you" ? log.sent(word) : log.heard(word)) : [];
			const { bg, cut } = expectedBackground(packets);
			spans.push({ text, interim: false, bg, cut });
		}
		for (const text of words(turn.interim)) {
			const word = matchedInterim[interimIdx++];
			const packets = word ? log.sent(word) : [];
			const { bg, cut } = expectedBackground(packets);
			spans.push({ text, interim: true, bg, cut });
		}
		return { who: turn.who, spans };
	});

	const { late, skips, underruns, stalls } = log.audio;
	const pendingStyle = pending ? expectedBackground(pending) : { bg: "", cut: false };
	return {
		hidden: false,
		turns: turnSnaps,
		stats: `Reply delivery is estimated. ${late} late frames · ${skips} skips · ${underruns} underruns · ${stalls} stalls`,
		hasPending: !!pending,
		pendingBg: pendingStyle.bg,
		pendingWidth: pending ? `${pending.length * FRAME_MS * 0.12}px` : "",
	};
}

function readDomSnapshot(root: HTMLElement): DomSnapshot {
	const section = root.querySelector<HTMLElement>("section.transcript");
	if (!section || section.hidden) {
		return { hidden: true, turns: [], stats: "", hasPending: false, pendingBg: "", pendingWidth: "" };
	}
	const list = section.querySelector("ol");
	const turnEls = [...(list?.children ?? [])].filter(
		(li) => !li.querySelector("span.pending") || li.querySelectorAll("p span:not(.pending)").length > 0,
	);
	const turns: TurnSnapshot[] = turnEls.map((li) => {
		const who = li.classList.contains("turn--ai") ? "ai" : "you";
		const spans = [...li.querySelectorAll<HTMLElement>("p span:not(.pending)")].map((span) => ({
			text: span.textContent ?? "",
			interim: span.classList.contains("voice__interim"),
			bg: span.style.backgroundImage,
			cut: span.classList.contains("cut"),
		}));
		return { who, spans };
	});
	const pendingEl = section.querySelector<HTMLElement>("span.pending");
	const statsEl = section.querySelector<HTMLElement>("p.stats");
	return {
		hidden: false,
		turns,
		stats: statsEl?.textContent ?? "",
		hasPending: !!pendingEl && pendingEl.isConnected,
		pendingBg: pendingEl?.isConnected ? pendingEl.style.backgroundImage : "",
		pendingWidth: pendingEl?.isConnected ? pendingEl.style.width : "",
	};
}

type Op =
	| { kind: "interim"; words: string[] }
	| { kind: "userFinal"; words: string[]; dropTimed: boolean }
	| { kind: "aiTurn"; words: string[]; dropTimed: boolean }
	| { kind: "micArrival"; offsetMs: number; outOfOrder: boolean }
	| { kind: "replyFrame"; offsetMs: number; late: boolean; outOfOrder: boolean }
	| { kind: "playhead"; advanceMs: number }
	| { kind: "bargeIn" }
	| { kind: "buffer"; ranges: { start: number; len: number }[] }
	| { kind: "replay" }
	| { kind: "clear" };

const wordListArb = fc.array(fc.constantFrom(...VOCAB), { minLength: 1, maxLength: 4 });
const opArb: fc.Arbitrary<Op> = fc.oneof(
	{
		weight: 5,
		arbitrary: fc.record({
			kind: fc.constant("interim" as const),
			words: fc.array(fc.constantFrom(...VOCAB), { minLength: 0, maxLength: 4 }),
		}),
	},
	{
		weight: 4,
		arbitrary: fc.record({ kind: fc.constant("userFinal" as const), words: wordListArb, dropTimed: fc.boolean() }),
	},
	{
		weight: 4,
		arbitrary: fc.record({ kind: fc.constant("aiTurn" as const), words: wordListArb, dropTimed: fc.boolean() }),
	},
	{
		weight: 4,
		arbitrary: fc.record({
			kind: fc.constant("micArrival" as const),
			offsetMs: fc.integer({ min: 0, max: 120 }),
			outOfOrder: fc.boolean(),
		}),
	},
	{
		weight: 4,
		arbitrary: fc.record({
			kind: fc.constant("replyFrame" as const),
			offsetMs: fc.integer({ min: 0, max: 120 }),
			late: fc.boolean(),
			outOfOrder: fc.boolean(),
		}),
	},
	{
		weight: 4,
		arbitrary: fc.record({ kind: fc.constant("playhead" as const), advanceMs: fc.integer({ min: 20, max: 200 }) }),
	},
	{ weight: 2, arbitrary: fc.constant({ kind: "bargeIn" as const }) },
	{
		weight: 2,
		arbitrary: fc.record({
			kind: fc.constant("buffer" as const),
			ranges: fc.array(fc.record({ start: fc.integer({ min: 0, max: 600 }), len: fc.integer({ min: 20, max: 400 }) }), {
				maxLength: 4,
			}),
		}),
	},
	{ weight: 2, arbitrary: fc.constant({ kind: "replay" as const }) },
	{ weight: 1, arbitrary: fc.constant({ kind: "clear" as const }) },
);

describe("incremental transcript equivalence", () => {
	test("matches full recompute across random interim edits, barge-ins, out-of-order frames, and replays", () => {
		fc.assert(
			fc.property(fc.array(opArb, { minLength: 5, maxLength: 40 }), (ops) => {
				const scope = new Effect();
				const root = document.createElement("div");
				const draw = mountTranscript(scope, root);
				let log = new CallLog();
				let timeline = new Timeline();
				let turns: Turn[] = [];
				let recordIdx = 0;
				const history: [number, Record<string, unknown>][] = [];
				let userTime = 0;
				let replyTime = 0;
				let playhead = 0;
				let trackId = 0;
				let activeTrack = `bot-${trackId}`;
				let interimSeq = 1;

				const emit = (record: Record<string, unknown>) => {
					const idx = recordIdx++;
					history.push([idx, record]);
					if (timeline.accept(idx, record)) log.agent(record);
				};

				const say = (who: Turn["who"], text: string, final: boolean) => {
					const next = turns.slice();
					const last = next.at(-1);
					if (last?.interim && last.who !== who) {
						next.pop();
						if (last.text) next.push({ ...last, interim: "" });
					}
					const prev = next.at(-1)?.who === who ? (next.pop()?.text ?? "") : "";
					next.push({ who, text: final ? `${prev} ${text}`.trim() : prev, interim: final ? "" : text });
					turns = next;
				};

				try {
					for (const op of ops) {
						switch (op.kind) {
							case "interim": {
								const at = interimSeq++ * 100;
								const text = op.words.join(" ");
								let t = userTime;
								for (const w of op.words) {
									emit({
										version: 2,
										type: "interim",
										speaker: "user",
										text: w,
										timescale: 1000,
										start_ticks: t,
										end_ticks: t + 60,
										at_ns: at * 1e6,
									});
									t += 80;
								}
								say("you", text, false);
								break;
							}
							case "userFinal": {
								for (const w of op.words) {
									if (!op.dropTimed) {
										emit({
											version: 2,
											type: "word",
											speaker: "user",
											track: "mic",
											text: w,
											timescale: 1000,
											start_ticks: userTime,
											end_ticks: userTime + 60,
										});
									}
									userTime += 80;
								}
								say("you", op.words.join(" "), true);
								break;
							}
							case "aiTurn": {
								const start = replyTime;
								const span = op.words.length * 80;
								emit({
									version: 2,
									type: "publish",
									track: activeTrack,
									timescale: 1000,
									start_ticks: start,
									end_ticks: start + span + 80,
									at_ns: (start + 10) * 1e6,
								});
								for (const w of op.words) {
									if (!op.dropTimed) {
										emit({
											version: 2,
											type: "word",
											speaker: "agent",
											track: activeTrack,
											text: w,
											timescale: 1000,
											start_ticks: replyTime,
											end_ticks: replyTime + 60,
										});
									}
									replyTime += 80;
								}
								say("ai", op.words.join(" "), true);
								break;
							}
							case "micArrival": {
								const capture = op.outOfOrder ? Math.max(0, userTime - 200 + op.offsetMs) : userTime + op.offsetMs;
								emit({
									version: 2,
									type: "arrival",
									timescale: 1000,
									media_ticks: capture - (capture % 20),
									arrival_ns: (capture + 50 + (op.outOfOrder ? 300 : 0)) * 1e6,
								});
								break;
							}
							case "replyFrame": {
								const media = op.outOfOrder
									? Math.max(0, playhead - 100 + op.offsetMs)
									: Math.max(0, replyTime - 160 + op.offsetMs);
								log.received(media - (media % 20), media + 40, op.late);
								break;
							}
							case "playhead": {
								playhead += op.advanceMs;
								log.playhead(playhead);
								break;
							}
							case "bargeIn": {
								emit({ version: 2, type: "retire", track: activeTrack });
								log.reset();
								trackId++;
								activeTrack = `bot-${trackId}`;
								replyTime = playhead;
								break;
							}
							case "buffer": {
								log.buffer(op.ranges.map((r) => ({ start: playhead + r.start, end: playhead + r.start + r.len })));
								break;
							}
							case "replay": {
								for (const [idx, rec] of history.slice(-10)) {
									if (timeline.accept(idx, rec)) log.agent(rec);
								}
								break;
							}
							case "clear": {
								turns = [];
								log = new CallLog();
								timeline = new Timeline();
								recordIdx = 0;
								history.length = 0;
								userTime = 0;
								replyTime = 0;
								playhead = 0;
								trackId = 0;
								activeTrack = `bot-${trackId}`;
								break;
							}
						}
						draw(turns, log, false);
						expect(readDomSnapshot(root)).toEqual(referenceSnapshot(turns, log, false));
					}
				} finally {
					scope.close();
				}
			}),
			{ numRuns: 150 },
		);
	});

	test("steady-state draw performs zero no-op DOM writes and preserves spans across interim edits", () => {
		const scope = new Effect();
		const root = document.createElement("div");
		const draw = mountTranscript(scope, root);
		const log = new CallLog();
		log.agent({ version: 2, type: "arrival", timescale: 1000, media_ticks: 0, arrival_ns: 10e6 });
		log.agent({
			version: 2,
			type: "word",
			speaker: "user",
			track: "mic",
			text: "Hello",
			timescale: 1000,
			start_ticks: 0,
			end_ticks: 20,
		});
		const turns: Turn[] = [{ who: "you", text: "Hello", interim: "wor" }];
		try {
			draw(turns, log, false);
			const finalSpan = root.querySelector<HTMLElement>(".turn--you p span:not(.voice__interim)");
			const statsEl = root.querySelector<HTMLElement>("p.stats");
			if (!finalSpan || !statsEl) throw new Error("missing transcript nodes");

			let statsWrites = 0;
			const desc = Object.getOwnPropertyDescriptor(Node.prototype, "textContent");
			Object.defineProperty(statsEl, "textContent", {
				get: () => desc?.get?.call(statsEl),
				set: (v) => {
					statsWrites++;
					desc?.set?.call(statsEl, v);
				},
				configurable: true,
			});

			// Steady-state redraw: zero stats writes.
			draw(turns, log, false);
			draw(turns, log, false);
			expect(statsWrites).toBe(0);

			// Interim suffix edit preserves the final word's exact DOM span instance.
			draw([{ who: "you", text: "Hello", interim: "world" }], log, false);
			const afterSpan = root.querySelector<HTMLElement>(".turn--you p span:not(.voice__interim)");
			expect(afterSpan).toBe(finalSpan);
			expect(statsWrites).toBe(0);
		} finally {
			scope.close();
		}
	});

	test("a permanently lost mic packet does not stall the settled cursor, yet a late arrival still updates it", () => {
		const scope = new Effect();
		const root = document.createElement("div");
		const draw = mountTranscript(scope, root);
		const log = new CallLog();
		const turns: Turn[] = [];
		const wordsList: string[] = [];
		// Word 0 spans [0, 60] and misses its middle packet at capture=20.
		log.agent({ version: 2, type: "arrival", timescale: 1000, media_ticks: 0, arrival_ns: 10e6 });
		log.agent({ version: 2, type: "arrival", timescale: 1000, media_ticks: 40, arrival_ns: 50e6 });
		log.agent({
			version: 2,
			type: "word",
			speaker: "user",
			track: "mic",
			text: "lost",
			timescale: 1000,
			start_ticks: 0,
			end_ticks: 60,
		});
		wordsList.push("lost");
		// 100 later words whose mic packets all arrived cleanly.
		for (let i = 1; i <= 100; i++) {
			const start = i * 100;
			log.agent({ version: 2, type: "arrival", timescale: 1000, media_ticks: start, arrival_ns: (start + 10) * 1e6 });
			log.agent({
				version: 2,
				type: "word",
				speaker: "user",
				track: "mic",
				text: `w${i}`,
				timescale: 1000,
				start_ticks: start,
				end_ticks: start + 20,
			});
			wordsList.push(`w${i}`);
		}
		turns.push({ who: "you", text: wordsList.join(" "), interim: "" });
		try {
			draw(turns, log, false);
			const firstSpan = root.querySelector<HTMLElement>(".turn--you p span");
			expect(firstSpan?.style.backgroundImage).toContain("--_flight");

			let sentCalls = 0;
			const origSent = log.sent.bind(log);
			log.sent = (w) => {
				sentCalls++;
				return origSent(w);
			};

			// Steady-state redraws skip all 101 settled words, including word 0 with its lost packet.
			draw(turns, log, false);
			draw(turns, log, false);
			expect(sentCalls).toBe(0);

			// If the missing packet does eventually arrive out of order, micRewindSeq rewinds and repaints word 0.
			log.agent({ version: 2, type: "arrival", timescale: 1000, media_ticks: 20, arrival_ns: 20_000e6 });
			draw(turns, log, false);
			expect(firstSpan?.style.backgroundImage).toContain("--_reordered");
			expect(firstSpan?.style.backgroundImage).not.toContain("--_flight");
		} finally {
			scope.close();
		}
	});
});
