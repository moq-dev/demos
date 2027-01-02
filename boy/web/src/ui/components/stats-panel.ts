import { Duration } from "@moq/clock";
import * as DOM from "@moq/demo-ui/dom";
import type { Effect } from "@moq/signals";
import type { LatencyEntry } from "../../schemas.ts";
import type { CardState } from "../state.ts";

/** The panel's id, for the button that unfolds it. Only the expanded game has one. */
export const DETAILS_ID = "boy-details";

/** Right-side panel (and mobile disclosure content) showing volume, buffer, location, encoding stats, and latency. */
export function statsPanel(parent: Effect, state: CardState): HTMLElement {
	return DOM.create(
		"div",
		{ className: "boy__stats" },
		volume(parent, state),
		buffer(parent, state),
		location(parent, state),
		encoding(parent, state),
		DOM.create(
			"div",
			{ className: "boy__stats-note" },
			"Emulation and encoding are paused when there are no viewers. Try muting or tabbing away!",
		),
		latency(parent, state),
	);
}

function volume(parent: Effect, { game }: CardState): HTMLElement {
	const label = DOM.create("span", { className: "boy__volume-label" });
	const slider = DOM.create("input", {
		type: "range",
		className: "boy__volume-slider",
		min: "0",
		max: "100",
		attributes: { "aria-label": "Volume" },
	});
	parent.event(slider, "input", () => game.volume.set(slider.valueAsNumber / 100));
	parent.run((effect) => {
		const percent = Math.round(effect.get(game.volume) * 100);
		label.textContent = `Vol ${percent}`;
		slider.value = `${percent}`;
	});

	return DOM.create("div", { className: "boy__volume" }, label, slider);
}

function setText(node: Text, value: string): void {
	if (node.data !== value) node.data = value;
}

function location(parent: Effect, { game }: CardState): HTMLElement {
	const valueText = document.createTextNode("");
	const value = DOM.create("div", { className: "boy__location-value" });
	value.appendChild(valueText);
	const root = DOM.create(
		"div",
		{ className: "boy__location" },
		DOM.create("div", { className: "boy__location-label" }, "Emulator Location"),
		value,
	);

	const loc = parent.computed((effect) => effect.get(game.status)?.location);
	parent.run((effect) => {
		const text = effect.get(loc);
		root.hidden = !text;
		setText(valueText, text ?? "");
	});

	return root;
}

function buffer(parent: Effect, { game }: CardState): HTMLElement {
	const label = DOM.create("span", { className: "boy__jitter-label" });
	const slider = DOM.create("input", { type: "range", className: "boy__jitter-slider", min: "0", max: "500" });
	parent.event(slider, "input", () => game.delay.set(Duration.millis(slider.valueAsNumber)));
	parent.run((effect) => {
		const ms = Math.round(effect.get(game.sync.out.delay).asMillis());
		label.textContent = `Buffer: ${ms}ms`;
		slider.value = `${ms}`;
	});

	return DOM.create("label", { className: "boy__jitter" }, label, slider);
}

function statRow(label: string): { row: HTMLElement; text: Text } {
	const text = document.createTextNode("");
	const value = DOM.create("span", {});
	value.appendChild(text);
	const row = DOM.create("div", { className: "boy__stats-entry" }, DOM.create("span", {}, label), value);
	return { row, text };
}

function formatStat(secs: number, wall: number): string {
	const percent = wall > 0 ? Math.round((secs / wall) * 100) : 0;
	return `${secs}s (${percent}%)`;
}

function encoding(parent: Effect, { game }: CardState): HTMLElement {
	const headerText = document.createTextNode("");
	const header = DOM.create("div", { className: "boy__stats-header" });
	header.appendChild(headerText);
	const emulation = statRow("Emulation");
	const video = statRow("Video");
	const audio = statRow("Audio");
	const root = DOM.create("div", { className: "boy__stats-list" }, header, emulation.row, video.row, audio.row);

	const stats = parent.computed((effect) => effect.get(game.status)?.stats);
	parent.run((effect) => {
		const current = effect.get(stats);
		root.hidden = !current;
		if (!current) return;

		const wall = current.wall_secs;
		setText(headerText, `Uptime (${wall}s)`);
		setText(emulation.text, formatStat(current.emulation_secs, wall));
		setText(video.text, formatStat(current.video_secs, wall));
		setText(audio.text, formatStat(current.audio_secs, wall));
	});

	return root;
}

interface LatencyRow {
	row: HTMLElement;
	labelText: Text;
	valueText: Text;
}

function sameLatency(a: readonly LatencyEntry[], b: readonly LatencyEntry[]): boolean {
	if (a.length !== b.length) return false;
	for (let i = 0; i < a.length; i++) {
		if (a[i].label !== b[i].label || a[i].ms !== b[i].ms) return false;
	}
	return true;
}

function latency(parent: Effect, { game, players }: CardState): HTMLElement {
	const header = DOM.create("div", { className: "boy__latency-header" }, "Your latency");
	const note = DOM.create("div", { className: "boy__stats-note" }, "Press a button to see your latency breakdown.");
	const root = DOM.create("div", { className: "boy__latency-list" }, header, note);

	parent.run((effect) => {
		root.hidden = effect.get(players).total === 0;
	});

	const rows: LatencyRow[] = [];
	let prevEntries: readonly LatencyEntry[] | undefined;

	const entries = parent.computed((effect) => {
		const id = effect.get(game.viewerId);
		return (id && effect.get(game.status)?.latency[id]) || [];
	});
	parent.run((effect) => {
		const next = effect.get(entries) ?? [];
		if (prevEntries !== undefined && sameLatency(prevEntries, next)) return;
		prevEntries = next;

		note.hidden = next.length > 0;
		for (let i = 0; i < next.length; i++) {
			let slot = rows[i];
			if (!slot) {
				const labelText = document.createTextNode("");
				const label = DOM.create("span", {});
				label.appendChild(labelText);
				const valueText = document.createTextNode("");
				const value = DOM.create("span", {});
				value.appendChild(valueText);
				const row = DOM.create("div", { className: "boy__latency-entry" }, label, value);
				slot = { row, labelText, valueText };
				rows.push(slot);
				root.appendChild(row);
			}
			setText(slot.labelText, next[i].label);
			setText(slot.valueText, `${next[i].ms}ms`);
		}
		while (rows.length > next.length) {
			const removed = rows.pop();
			if (removed) root.removeChild(removed.row);
		}
	});

	return root;
}
