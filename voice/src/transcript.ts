// Both sides' words, each underlined by its own audio: one segment per 20 ms packet, colored by how
// far it got. Your words fill in as the agent receives them, behind a bar of the speech it has not
// recognized yet; its words land in your buffer well ahead of the playhead and turn solid as you
// hear them. Reply delivery between decoder samples is estimated from the playhead.

import { create } from "@moq/demo-ui/dom";
import { MediaClock } from "@moq/publish";
import type { Effect } from "@moq/signals";
import { type CallLog, FRAME_MS, norm, type Packet, SKIP, type Word } from "./call.ts";
import type { Turn } from "./session.ts";

const LEGEND: [Packet, string][] = [
	["delivered", "delivered"],
	["buffered", "buffered ahead"],
	["reordered", "arrived out of order"],
	["flight", "in flight"],
	["interrupted", "interrupted"],
	["lost", "lost"],
];

// About the width the words take to say, so the bar gives way to them without a jump.
const PX_PER_MS = 0.12;

function words(text: string): string[] {
	return text.split(/\s+/).filter(Boolean);
}

// Coalesce adjacent packets into a single gradient stop pair. Colors are theme
// aliases shared by the legend and the underlines.
function underline(element: HTMLElement, packets: Packet[]) {
	const stops: string[] = [];
	let from = 0;
	packets.forEach((packet, i) => {
		if (packets[i + 1] === packet) return;
		const to = ((i + 1) / packets.length) * 100;
		stops.push(`var(--_${packet}) ${from}% ${to}%`);
		from = to;
	});
	element.style.backgroundImage = stops.length ? `linear-gradient(to right, ${stops.join(", ")})` : "";
	element.classList.toggle("cut", packets.length > 0 && packets.every((packet) => packet === "interrupted"));
}

const EMPTY_PACKETS: Packet[] = [];

function sentTerminal(packets: Packet[]): boolean {
	for (let i = 0; i < packets.length; i++) {
		if (packets[i] === "flight") return false;
	}
	return true;
}

function heardTerminal(packets: Packet[]): boolean {
	for (let i = 0; i < packets.length; i++) {
		const p = packets[i];
		if (p === "buffered" || p === "flight") return false;
	}
	return true;
}

type Token = {
	text: string;
	norm: string;
	span: HTMLElement;
	word?: Word;
	packets: string;
	nextAfter: number;
	matchedIndex: number;
	usedLookahead: boolean;
};

// Incrementally align and draw tokens so steady-state ticks and interim suffix edits do O(1) work
// while staying identical to a full recompute over the entire call.
class Line {
	tokens: Token[] = [];
	#timed?: Word[];
	#timedNorms: string[] = [];
	#stablePrefix = 0;
	#firstUnsettled = 0;
	#lastRewindSeq = -1;
	#dirty = true;

	push(text: string, span: HTMLElement) {
		this.tokens.push({
			text,
			norm: norm(text),
			span,
			packets: "",
			nextAfter: 0,
			matchedIndex: -1,
			usedLookahead: false,
		});
		this.#dirty = true;
	}

	truncate(length: number) {
		if (length >= this.tokens.length) return;
		this.tokens.length = length;
		if (this.#stablePrefix > length) this.#stablePrefix = length;
		// A lookahead match at the new tail depended on the popped next token.
		if (this.#stablePrefix > 0 && this.#stablePrefix === length && this.tokens[this.#stablePrefix - 1].usedLookahead) {
			this.#stablePrefix--;
		}
		if (this.#firstUnsettled > length) this.#firstUnsettled = length;
		this.#dirty = true;
	}

	reset() {
		this.tokens.length = 0;
		this.#timed = undefined;
		this.#timedNorms.length = 0;
		this.#stablePrefix = 0;
		this.#firstUnsettled = 0;
		this.#lastRewindSeq = -1;
		this.#dirty = true;
	}

	rewindDraw() {
		this.#firstUnsettled = 0;
		this.#lastRewindSeq = -1;
	}

	align(timed: Word[]) {
		if (!this.#dirty && timed === this.#timed && timed.length === this.#timedNorms.length) return;
		if (timed !== this.#timed || timed.length < this.#timedNorms.length) {
			this.#timed = timed;
			this.#timedNorms = timed.map((w) => norm(w.text));
			this.#stablePrefix = 0;
		} else if (timed.length > this.#timedNorms.length) {
			for (let i = this.#timedNorms.length; i < timed.length; i++) {
				this.#timedNorms.push(norm(timed[i].text));
			}
		}

		const tokens = this.tokens;
		const nTokens = tokens.length;
		const start = this.#stablePrefix;
		if (start >= nTokens) {
			this.#dirty = false;
			return;
		}

		const timedNorms = this.#timedNorms;
		const nTimed = timedNorms.length;
		let next = start > 0 ? tokens[start - 1].nextAfter : 0;
		let stable = start;
		let prefixStillStable = true;

		for (let k = start; k < nTokens; k++) {
			const token = tokens[k];
			const key = token.norm;
			let matchedWord: Word | undefined;
			let matchedIndex = -1;
			let usedLookahead = false;
			if (key) {
				for (let i = next; i < nTimed; i++) {
					if (timedNorms[i] !== key) continue;
					const lookahead = i >= next + SKIP;
					if (lookahead && (k + 1 >= nTokens || timedNorms[i + 1] !== tokens[k + 1].norm)) continue;
					matchedWord = timed[i];
					matchedIndex = i;
					usedLookahead = lookahead;
					next = i + 1;
					break;
				}
			}
			if (token.word !== matchedWord) {
				token.word = matchedWord;
				if (k < this.#firstUnsettled) this.#firstUnsettled = k;
			}
			token.nextAfter = next;
			token.matchedIndex = matchedIndex;
			token.usedLookahead = usedLookahead;
			if (prefixStillStable) {
				if (!key || matchedIndex !== -1) stable = k + 1;
				else prefixStillStable = false;
			}
		}
		this.#stablePrefix = stable;
		this.#dirty = false;
	}

	draw(packets: (word: Word) => Packet[], rewindSeq: number, isTerminal: (packets: Packet[]) => boolean) {
		if (rewindSeq !== this.#lastRewindSeq) {
			this.#lastRewindSeq = rewindSeq;
			this.#firstUnsettled = 0;
		}
		const tokens = this.tokens;
		let cursor = this.#firstUnsettled;
		let advancing = true;
		for (let i = cursor; i < tokens.length; i++) {
			const token = tokens[i];
			const next = token.word ? packets(token.word) : EMPTY_PACKETS;
			const key = next.length ? next.join() : "";
			if (token.packets !== key) {
				token.packets = key;
				underline(token.span, next);
			}
			const settled = !token.word || isTerminal(next);
			if (advancing) {
				if (settled) cursor = i + 1;
				else advancing = false;
			}
		}
		this.#firstUnsettled = cursor;
	}
}

type RowRecord = {
	who: Turn["who"];
	el: HTMLElement;
	body: HTMLElement;
	finalCount: number;
	interimCount: number;
	text: string;
	interim: string;
};

function row(who: Turn["who"], body: HTMLElement) {
	return create(
		"li",
		{ className: `turn turn--${who}` },
		create("span", { className: "speaker" }, who === "ai" ? "AI" : "you"),
		body,
	);
}

export function mountTranscript(effects: Effect, stage: HTMLElement) {
	const list = create("ol", { attributes: { "aria-label": "Transcript" } });
	const legend = create(
		"ul",
		{ attributes: { "aria-label": "Underline legend" } },
		...LEGEND.map(([packet, label]) => create("li", {}, create("i", { className: packet }), label)),
	);
	const stats = create("p", { className: "stats" });
	const section = create("section", { className: "transcript", hidden: true }, list, legend, stats);
	stage.append(section);

	let following = true;
	effects.event(list, "scroll", () => {
		following = list.scrollHeight - list.scrollTop - list.clientHeight < 24;
	});

	let previous: readonly Turn[] | undefined;
	let previousLog: CallLog | undefined;
	let pendingLength: number | undefined;
	let pendingKey = "";
	let pendingWidth = "";
	let sectionHidden = true;
	let statsText = "";
	const lines = { you: new Line(), ai: new Line(), interim: new Line() };
	const rows: RowRecord[] = [];
	const bar = create("span", { className: "pending", attributes: { "aria-hidden": "true" } }, "\u200b");
	const opening = row("you", create("p", {}, bar));
	let tail: HTMLElement | undefined;

	const popRow = () => {
		const removed = rows.pop();
		if (!removed) return;
		removed.el.remove();
		lines[removed.who].truncate(lines[removed.who].tokens.length - removed.finalCount);
		lines.interim.truncate(lines.interim.tokens.length - removed.interimCount);
	};

	const appendRow = (turn: Turn) => {
		const body = create("p");
		const finalWords = words(turn.text);
		for (const text of finalWords) {
			const span = create("span", {}, text);
			lines[turn.who].push(text, span);
			body.append(span);
		}
		const interimWords = words(turn.interim);
		for (const text of interimWords) {
			const span = create("span", { className: "voice__interim" }, text);
			lines.interim.push(text, span);
			body.append(span);
		}
		const el = row(turn.who, body);
		list.append(el);
		rows.push({
			who: turn.who,
			el,
			body,
			finalCount: finalWords.length,
			interimCount: interimWords.length,
			text: turn.text,
			interim: turn.interim,
		});
	};

	return (turns: readonly Turn[], log: CallLog | undefined, live: boolean) => {
		if (log !== previousLog) {
			previousLog = log;
			lines.you.rewindDraw();
			lines.ai.rewindDraw();
			lines.interim.rewindDraw();
		}

		const changed = previous !== turns;
		if (changed) {
			// Keep all unchanged rows and update only the revised suffix without DOM walks.
			let keep = 0;
			while (
				keep < turns.length &&
				keep < rows.length &&
				(previous?.[keep] === turns[keep] ||
					(rows[keep].who === turns[keep].who &&
						rows[keep].text === turns[keep].text &&
						rows[keep].interim === turns[keep].interim))
			) {
				keep++;
			}
			if (bar.parentElement) bar.remove();
			if (opening.parentElement) opening.remove();

			if (!turns.length || !previous?.length) following = true;
			if (!keep && (!turns.length || !rows.length || rows[0].who !== turns[0].who)) {
				if (rows.length) {
					list.replaceChildren();
					rows.length = 0;
					lines.you.reset();
					lines.ai.reset();
					lines.interim.reset();
				}
			} else {
				// Pop any rows strictly past `keep` so `rows[keep]` (if present) owns the tail tokens.
				while (rows.length > keep + 1) popRow();
				if (rows.length === keep + 1 && keep < turns.length && rows[keep].who === turns[keep].who) {
					// Patch the last kept row in place: preserve unchanged final word spans and Line tokens.
					const target = rows[keep];
					const turn = turns[keep];
					// Drop old interim spans from the end of `target.body` and `lines.interim`.
					for (let i = 0; i < target.interimCount; i++) target.body.lastElementChild?.remove();
					lines.interim.truncate(lines.interim.tokens.length - target.interimCount);
					target.interimCount = 0;
					target.interim = "";

					if (target.text !== turn.text) {
						const line = lines[target.who];
						const base = line.tokens.length - target.finalCount;
						const nextFinal = words(turn.text);
						let common = 0;
						const maxCommon = Math.min(target.finalCount, nextFinal.length);
						while (common < maxCommon && line.tokens[base + common].text === nextFinal[common]) common++;
						const drop = target.finalCount - common;
						for (let i = 0; i < drop; i++) target.body.lastElementChild?.remove();
						line.truncate(base + common);
						for (let i = common; i < nextFinal.length; i++) {
							const span = create("span", {}, nextFinal[i]);
							line.push(nextFinal[i], span);
							target.body.append(span);
						}
						target.finalCount = nextFinal.length;
						target.text = turn.text;
					}

					const nextInterim = words(turn.interim);
					for (const text of nextInterim) {
						const span = create("span", { className: "voice__interim" }, text);
						lines.interim.push(text, span);
						target.body.append(span);
					}
					target.interimCount = nextInterim.length;
					target.interim = turn.interim;
					keep++;
				} else {
					while (rows.length > keep) popRow();
				}
			}

			for (let i = keep; i < turns.length; i++) appendRow(turns[i]);
			const lastRow = rows.at(-1);
			tail = lastRow?.who === "you" ? lastRow.body : undefined;
			previous = turns;
		}
		const pending = live ? log?.pending(MediaClock.now().asMillis()) : undefined;
		const nextHidden = !log || (!turns.length && !pending);
		if (nextHidden !== sectionHidden) {
			sectionHidden = nextHidden;
			section.hidden = nextHidden;
		}
		if (!log || nextHidden) return;
		lines.you.align(log.userWords);
		lines.ai.align(log.agentWords);
		lines.interim.align(log.interims);
		lines.you.draw((word) => log.sent(word), log.micRewindSeq, sentTerminal);
		lines.ai.draw((word) => log.heard(word), log.replyRewindSeq, heardTerminal);
		lines.interim.draw((word) => log.sent(word), log.micRewindSeq, sentTerminal);
		if (pending) {
			const nextPendingKey = pending.join();
			if (nextPendingKey !== pendingKey) {
				pendingKey = nextPendingKey;
				underline(bar, pending);
			}
			const nextWidth = `${pending.length * FRAME_MS * PX_PER_MS}px`;
			if (nextWidth !== pendingWidth) {
				pendingWidth = nextWidth;
				bar.style.width = nextWidth;
			}
			const parent = tail ?? opening.lastElementChild;
			if (bar.parentElement !== parent) parent?.append(bar);
			if (!tail && !opening.parentElement) list.append(opening);
		} else {
			if (bar.parentElement) bar.remove();
			if (opening.parentElement) opening.remove();
		}
		const { late, skips, underruns, stalls } = log.audio;
		const nextStats = `Reply delivery is estimated. ${late} late frames · ${skips} skips · ${underruns} underruns · ${stalls} stalls`;
		if (nextStats !== statsText) {
			statsText = nextStats;
			stats.textContent = nextStats;
		}
		if (following && (changed || pendingLength !== pending?.length)) list.scrollTop = list.scrollHeight;
		pendingLength = pending?.length;
	};
}
