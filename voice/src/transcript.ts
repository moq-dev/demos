// Both sides' words, each underlined by its own audio: one segment per 20 ms packet, colored by how
// far it got. Your words fill in as the agent receives them, behind a bar of the speech it has not
// recognized yet; its words land in your buffer well ahead of the playhead and turn solid as you
// hear them. Reply delivery between decoder samples is estimated from the playhead.

import { create } from "@moq/demo-ui/dom";
import { MediaClock } from "@moq/publish";
import type { Effect } from "@moq/signals";
import { align, type CallLog, FRAME_MS, type Packet, type Word } from "./call.ts";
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

type Token = { text: string; span: HTMLElement; word?: Word; packets?: string };

// Re-align when either text or timing changes, never just because the playhead moved.
// Finals append in place. A new interim result replaces its word array.
class Line {
	tokens: Token[] = [];
	#timed?: Word[];
	#count = 0;

	align(timed: Word[]) {
		if (timed === this.#timed && timed.length === this.#count) return;
		this.#timed = timed;
		this.#count = timed.length;
		const matched = align(
			this.tokens.map((token) => token.text),
			timed,
		);
		this.tokens.forEach((token, i) => {
			token.word = matched[i];
		});
	}

	draw(packets: (word: Word) => Packet[]) {
		for (const token of this.tokens) {
			const next = token.word ? packets(token.word) : [];
			const key = next.join();
			if (token.packets === key) continue;
			token.packets = key;
			underline(token.span, next);
		}
	}
}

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
	let pendingLength: number | undefined;
	let lines = { you: new Line(), ai: new Line(), interim: new Line() };
	const bar = create("span", { className: "pending", attributes: { "aria-hidden": "true" } }, "\u200b");
	const opening = row("you", create("p", {}, bar));
	let tail: HTMLElement | undefined;

	return (turns: readonly Turn[], log: CallLog | undefined, live: boolean) => {
		const changed = previous !== turns;
		if (changed) {
			// Keep all unchanged rows and replace only the suffix that speech revised.
			let keep = 0;
			while (keep < turns.length && previous?.[keep] === turns[keep]) keep++;
			if (!keep) {
				lines = { you: new Line(), ai: new Line(), interim: new Line() };
				if (!turns.length || !previous?.length) following = true;
			}
			opening.remove();
			bar.remove();
			while (list.children.length > keep) list.lastElementChild?.remove();
			for (const who of ["you", "ai", "interim"] as const) {
				const line = new Line();
				line.tokens = lines[who].tokens.filter(({ span }) => list.contains(span));
				lines[who] = line;
			}
			tail = undefined;
			for (const turn of turns.slice(keep)) {
				const body = create("p");
				for (const text of words(turn.text)) {
					const span = create("span", {}, text);
					lines[turn.who].tokens.push({ text, span });
					body.append(span);
				}
				for (const text of words(turn.interim)) {
					const span = create("span", { className: "voice__interim" }, text);
					lines.interim.tokens.push({ text, span });
					body.append(span);
				}
				list.append(row(turn.who, body));
			}
			if (turns.at(-1)?.who === "you") tail = list.lastElementChild?.querySelector("p") ?? undefined;
			previous = turns;
		}
		const pending = live ? log?.pending(MediaClock.now().asMillis()) : undefined;
		section.hidden = !log || (!turns.length && !pending);
		if (!log || section.hidden) return;
		lines.you.align(log.userWords);
		lines.ai.align(log.agentWords);
		lines.interim.align(log.interims);
		lines.you.draw((word) => log.sent(word));
		lines.ai.draw((word) => log.heard(word));
		lines.interim.draw((word) => log.sent(word));
		if (pending) {
			underline(bar, pending);
			bar.style.width = `${pending.length * FRAME_MS * PX_PER_MS}px`;
			const parent = tail ?? opening.lastElementChild;
			if (bar.parentElement !== parent) parent?.append(bar);
			if (!tail && !opening.parentElement) list.append(opening);
		} else {
			bar.remove();
			opening.remove();
		}
		const { late, skips, underruns, stalls } = log.audio;
		stats.textContent = `Reply delivery is estimated. ${late} late frames · ${skips} skips · ${underruns} underruns · ${stalls} stalls`;
		if (following && (changed || pendingLength !== pending?.length)) list.scrollTop = list.scrollHeight;
		pendingLength = pending?.length;
	};
}
