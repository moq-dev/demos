/** Network diagnostics for an active embed. */
import { Duration, now } from "@moq/clock";
import type * as Moq from "@moq/net";
import { type Effect, type Getter, Signal } from "@moq/signals";
import type { BorrowedConnection } from "./connection.ts";
import { create, render } from "./dom.ts";
import { formatBitrate, formatFps, formatMillis } from "./format.ts";
import { graph } from "./graph.ts";
import css from "./stats.css?inline";

interface Decoder {
	bytes: number;
	late: number;
	stalls: number;
	stalled: Duration;
}

/** Peek at counters without subscribing at the decoder's frame rate. */
export interface MediaStats {
	video?: Decoder & { frames: number };
	audio?: Decoder & { underruns: number };
	sentAudioBytes?: number;
	jitter?: Duration;
	delay?: Duration;
	controlMs?: number;
	extra?: Record<string, string | undefined>;
}

export interface NetworkStatsProps {
	/** Use effect.get for a link that changes during the demo. */
	connection: (effect: Effect) => BorrowedConnection;
	media: () => MediaStats;
	audioOnly?: boolean;
	/** Labels for sent and received audio rows when `audioOnly` is true. */
	audioLabels?: { sent?: string; received?: string };
}

const dash = "—";
const bitrate = (bps?: number) => (bps === undefined ? dash : formatBitrate(bps));
const millis = (ms?: number) => (ms === undefined ? dash : formatMillis(ms));
// Opening or closing the panel redraws between samples. Too little arrives in less time than this to give a rate.
const MIN_SAMPLE_MS = 200;
const transport = { webtransport: "WebTransport / QUIC", websocket: "WebSocket / QMux" };

// Copy cumulative counters. Decoders can mutate them in place or reset on a switch.
function counters({ audio, video, sentAudioBytes }: MediaStats) {
	return { at: now(), audio: audio?.bytes, video: video?.bytes, frames: video?.frames, sentAudioBytes };
}

function rates(previous: ReturnType<typeof counters>, current: ReturnType<typeof counters>) {
	const seconds = current.at.since(previous.at).asMillis() / 1000;
	const rate = (key: Exclude<keyof typeof current, "at">) => {
		const a = previous[key];
		const b = current[key];
		return a !== undefined && b !== undefined && b >= a ? (b - a) / seconds : undefined;
	};
	const bits = (key: "audio" | "video" | "sentAudioBytes") => {
		const bytes = rate(key);
		return bytes === undefined ? undefined : bytes * 8;
	};
	// A stream that started, ended or reset since the last sample has no rate, so the sum has none either.
	const streams = (["audio", "video", "sentAudioBytes"] as const).filter(
		(key) => previous[key] !== undefined || current[key] !== undefined,
	);
	const total = streams.map(bits).reduce((a, b) => (a === undefined || b === undefined ? undefined : a + b), 0);
	return {
		total: streams.length ? total : undefined,
		fps: rate("frames"),
		audio: bits("audio"),
		sent: bits("sentAudioBytes"),
	};
}

/** Empty until two samples are far enough apart to compare. */
type Rates = Partial<ReturnType<typeof rates>>;

/** Show `values` in `list`. Existing rows keep their nodes, so a reader can select their text. */
function table(list: HTMLElement) {
	const rows = new Map<string, { dt: HTMLElement; dd: HTMLElement; text: Text }>();
	return (values: Record<string, string | undefined>) => {
		for (const [key, { dt, dd }] of rows) {
			if (values[key] !== undefined) continue;
			dt.remove();
			dd.remove();
			rows.delete(key);
		}
		let next = list.firstChild;
		for (const [key, value] of Object.entries(values)) {
			if (value === undefined) continue;
			const row = rows.get(key);
			if (row) {
				// Writing even the same text would collapse a selection.
				if (row.text.data !== value) row.text.data = value;
				next = row.dd.nextSibling;
				continue;
			}
			const text = document.createTextNode(value);
			const dt = create("dt", {}, key);
			const dd = create("dd");
			dd.append(text);
			list.insertBefore(dt, next);
			list.insertBefore(dd, next);
			rows.set(key, { dt, dd, text });
		}
	};
}

/** Mount element in a positioned container. Closing the parent releases all resources. */
export class NetworkStatsHud {
	readonly element = create("div", { className: "network-stats" });
	readonly #summary = document.createTextNode("");
	readonly #badgeText = document.createTextNode("");
	readonly #badge = create("b");
	readonly #label = create("span");
	readonly #button: HTMLButtonElement;
	readonly #open = new Signal(false);

	/** Whether the details popover is open. */
	get open(): Getter<boolean> {
		return this.#open;
	}

	#setLabel(summary: string, badge: string, title: string): void {
		if (this.#summary.data !== summary) this.#summary.data = summary;
		if (this.#badgeText.data !== badge) this.#badgeText.data = badge;
		this.#badge.hidden = badge.length === 0;
		if (this.#button.title !== title) this.#button.title = title;
	}

	constructor(parent: Effect, props: NetworkStatsProps) {
		this.#badge.append(this.#badgeText);
		this.#label.append(this.#summary, this.#badge);
		this.#button = create(
			"button",
			{
				className: "network-pill",
				type: "button",
				disabled: true,
				attributes: { "aria-expanded": "false" },
			},
			// Named here, so that the button's name also includes the readings it shows.
			create("span", { className: "network-bars", attributes: { role: "img", "aria-label": "Network stats" } }),
			this.#label,
		);
		this.element.append(create("style", { textContent: css }), this.#button);
		const shown = new Signal(false);
		const visible = new Signal(!document.hidden);
		const observer = new IntersectionObserver((entries) => {
			for (const entry of entries) shown.set(entry.isIntersecting);
		});
		observer.observe(this.#button);
		parent.cleanup(() => observer.disconnect());
		parent.event(document, "visibilitychange", () => visible.set(!document.hidden));
		parent.event(this.#button, "click", () => this.#open.set(!this.#open.peek()));
		parent.event(this.element, "keydown", (event) => {
			// Let the browser activate buttons and scroll the panel. Document-level
			// game controls should see neither those keys nor any other panel input.
			if (event.target === this.#button) {
				const openEscape = event.key === "Escape" && this.#open.peek();
				if (event.key !== "Enter" && event.key !== " " && !openEscape) return;
			}
			event.stopPropagation();
			if (event.key === "Escape" && this.#open.peek()) {
				event.preventDefault();
				this.#open.set(false);
				this.#button.focus();
			}
		});

		parent.run((effect) => {
			if (!effect.get(visible) || !effect.get(shown)) return;
			const link = props.connection(effect);
			const status = effect.get(link.status);
			if (status !== "connected") {
				if (status === "connecting") {
					this.#setLabel("Connecting…", "", "Connecting…");
				} else {
					this.#setLabel("Offline", "", "Offline");
					this.#open.set(false);
				}
				return;
			}
			this.#button.disabled = false;
			effect.cleanup(() => {
				this.#button.disabled = true;
				this.#button.setAttribute("aria-expanded", "false");
			});
			// The relay only sends PROBE while someone subscribes.
			effect.cleanup(link.probe.subscribe(() => {}));
			let previous: ReturnType<typeof counters> | undefined;
			let speed: Rates = {};
			effect.run((poll) => {
				const open = poll.get(this.#open);
				this.#button.setAttribute("aria-expanded", String(open));
				let media: MediaStats = {};
				const draw = () => {
					const hop = (link.probe.peek()?.rtt ?? panel?.stats()?.rtt)?.asMillis();
					const kind = link.transport.peek();
					const badge = kind === "webtransport" ? "QUIC" : kind === "websocket" ? "QMux" : dash;
					const rtt = media.controlMs ?? hop;
					const source = media.controlMs === undefined ? "Relay" : "Control";
					const summary = `${source} ${millis(rtt)} · ${bitrate(speed.total)} · `;
					this.#setLabel(summary, badge, `Network stats · ${summary}${badge}`);
					panel?.draw(media, speed, hop);
					return rtt;
				};
				const panel = open ? this.#panel(poll, link, props.audioOnly, props.audioLabels) : undefined;
				let generation = 0;
				// Folding the panel reruns this effect, which replaces its signal.
				const { abort } = poll;
				const tick = () => {
					const gen = ++generation;
					media = props.media();
					const current = counters(media);
					if (!previous) previous = current;
					else if (current.at.since(previous.at).asMillis() >= MIN_SAMPLE_MS) {
						speed = rates(previous, current);
						previous = current;
					}
					const finish = () => {
						if (abort.aborted) return;
						// Push one sparkline sample per tick even if a slow stats() resolves after a newer tick ran.
						const latest = gen === generation;
						// Read styles before draw() writes to the DOM.
						if (latest) panel?.refreshColors();
						const rtt = draw();
						if (latest) panel?.sample(media, speed, rtt);
					};
					const reading = panel?.read();
					if (reading) void reading.then(finish);
					else finish();
				};
				tick();
				poll.interval(tick, Duration.millis(open ? 250 : 1000));
			});
		});
	}

	#panel(
		effect: Effect,
		link: BorrowedConnection,
		audioOnly = false,
		audioLabels?: { sent?: string; received?: string },
	) {
		const sentLabel = audioLabels?.sent ?? "Sent audio";
		const receivedLabel = audioLabels?.received ?? "Received audio";
		// Resolved by CSS, since a canvas cannot resolve a host's `light-dark()` or `currentColor` token itself.
		// One element carries both, in properties it does not paint, so that a tick reads one computed style.
		let accentColor = "";
		let markerColor = "";
		const refreshColors = () => {
			const style = getComputedStyle(rtt.el);
			accentColor = style.outlineColor;
			markerColor = style.textDecorationColor;
		};
		const rtt = graph(effect, "RTT", {
			color: "var(--_accent)",
			format: formatMillis,
			resolveColor: () => {
				if (!accentColor) refreshColors();
				return accentColor;
			},
		});
		const traffic = graph(effect, "Bitrate", {
			color: "var(--_marker)",
			format: formatBitrate,
			resolveColor: () => {
				if (!markerColor) refreshColors();
				return markerColor;
			},
		});
		const playback = graph(effect, audioOnly ? "Audio jitter" : "Frame rate", {
			color: "var(--_accent)",
			format: audioOnly ? formatMillis : formatFps,
			resolveColor: () => {
				if (!accentColor) refreshColors();
				return accentColor;
			},
		});
		rtt.el.style.outlineColor = "var(--_accent)";
		rtt.el.style.textDecorationColor = "var(--_marker)";
		const rows = create("dl");
		const show = table(rows);
		const panel = create(
			"section",
			{ className: "network-panel", tabIndex: 0, attributes: { "aria-label": "Network stats" } },
			create("strong", {}, "Network stats"),
			rtt.el,
			traffic.el,
			playback.el,
			rows,
		);
		render(effect, this.element, panel);
		effect.event(
			document,
			"click",
			(event) => {
				if (!event.composedPath().includes(this.element)) this.#open.set(false);
			},
			true,
		);
		// Folding the panel reruns this effect, which replaces its signal.
		const { abort } = effect;
		let stats: Moq.Connection.Stats | undefined;
		let pending = false;
		effect.cleanup(
			link.sample.subscribe((current) => {
				if (current !== undefined) stats = undefined;
			}),
		);
		const counted = () => {
			const live = link.sample.peek();
			if (live !== undefined) {
				stats = undefined;
				return live;
			}
			return stats;
		};
		const read = (): Promise<void> | undefined => {
			if (link.sample.peek() !== undefined) {
				stats = undefined;
				return;
			}
			if (pending) return;
			pending = true;
			return link
				.stats()
				.then(
					(value) => {
						if (!abort.aborted && link.sample.peek() === undefined) stats = value;
					},
					() => {
						if (!abort.aborted && link.sample.peek() === undefined) stats = undefined;
					},
				)
				.finally(() => {
					pending = false;
				});
		};

		/** Extend the graphs, once per tick. */
		const sample = (media: MediaStats, speed: Rates, roundTrip?: number) => {
			rtt.push(roundTrip);
			traffic.push(speed.total);
			playback.push(audioOnly ? media.jitter?.asMillis() : speed.fps);
		};

		const draw = (media: MediaStats, speed: Rates, hop?: number) => {
			const stats = counted();
			const kind = link.transport.peek();
			// QMux introduced liveness and datagrams together. Peers may decline datagrams.
			const capable = kind === "webtransport" || link.liveness.peek() !== undefined;
			const { video, audio } = media;
			const stalls = (d: Decoder) => `${d.stalls} · ${formatMillis(d.stalled.asMillis())}`;
			show({
				"Control RTT": media.controlMs === undefined ? undefined : millis(media.controlMs),
				"Relay hop RTT": millis(hop),
				Transport: kind && transport[kind],
				Datagrams: kind && (capable ? "Capable" : "Unsupported"),
				"Downlink est.": bitrate(link.probe.peek()?.estimatedRecvRate),
				"Uplink est.": bitrate(stats?.estimatedSendRate),
				"Packets lost": stats?.packetsLost?.toLocaleString(),
				"Bytes lost": stats?.bytesLost?.toLocaleString(),
				"Credit stalls":
					stats?.creditStalls === undefined
						? undefined
						: `${stats.creditStalls} · ${millis(stats.creditStalled?.asMillis())}`,
				"Playout delay": media.delay && formatMillis(media.delay.asMillis()),
				"Video late": video?.late.toString(),
				"Video stalls": video && stalls(video),
				[sentLabel]: audioOnly ? bitrate(speed.sent) : undefined,
				[receivedLabel]: audioOnly ? bitrate(speed.audio) : undefined,
				"Audio late": audio?.late.toString(),
				"Audio stalls": audio && stalls(audio),
				Underruns: audio?.underruns.toString(),
				...media.extra,
			});
		};
		return { draw, read, refreshColors, sample, stats: counted };
	}
}
