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
	readonly #label = create("span");
	readonly #button = create(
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
	readonly #open = new Signal(false);

	/** Whether the details popover is open. */
	get open(): Getter<boolean> {
		return this.#open;
	}

	constructor(parent: Effect, props: NetworkStatsProps) {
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
			if (event.target === this.#button && !["Enter", " ", "Escape"].includes(event.key)) return;
			event.stopPropagation();
			if (event.key === "Escape") {
				event.preventDefault();
				this.#open.set(false);
				this.#button.focus();
			}
		});

		parent.run((effect) => {
			if (!effect.get(visible) || !effect.get(shown)) return;
			const link = props.connection(effect);
			if (effect.get(link.status) !== "connected") {
				this.#label.textContent = "Offline";
				this.#button.title = "Offline";
				this.#open.set(false);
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
					this.#label.replaceChildren(`${source} ${millis(rtt)} · ${bitrate(speed.total)} · `, create("b", {}, badge));
					this.#button.title = `Network stats · ${this.#label.textContent}`;
					panel?.draw(media, speed, hop);
					return rtt;
				};
				const panel = open ? this.#panel(poll, link, draw, props.audioOnly) : undefined;
				const tick = () => {
					media = props.media();
					const current = counters(media);
					if (!previous) previous = current;
					else if (current.at.since(previous.at).asMillis() >= MIN_SAMPLE_MS) {
						speed = rates(previous, current);
						previous = current;
					}
					const rtt = draw();
					panel?.sample(media, speed, rtt);
				};
				tick();
				poll.interval(tick, Duration.millis(open ? 250 : 1000));
			});
		});
	}

	/** `redraw` runs when transport counters arrive, which is after the tick that asked for them. */
	#panel(effect: Effect, link: BorrowedConnection, redraw: () => void, audioOnly = false) {
		const rtt = graph(effect, "RTT", { color: "var(--_accent)", format: formatMillis });
		const traffic = graph(effect, "Bitrate", { color: "var(--_marker)", format: formatBitrate });
		const playback = graph(effect, audioOnly ? "Audio jitter" : "Frame rate", {
			color: "var(--_accent)",
			format: audioOnly ? formatMillis : formatFps,
		});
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
		effect.cleanup(link.sample.subscribe(() => {}));
		// Folding the panel reruns this effect, which replaces its signal.
		const { abort } = effect;
		let stats: Moq.Connection.Stats | undefined;
		let pending = false;
		const counted = () => link.sample.peek() ?? stats;
		const read = async () => {
			if (pending || link.sample.peek()) return;
			pending = true;
			try {
				stats = await link.stats();
			} catch {
				stats = undefined;
			} finally {
				pending = false;
			}
			if (!abort.aborted) redraw();
		};

		/** Extend the graphs, once per tick. */
		const sample = (media: MediaStats, speed: Rates, roundTrip?: number) => {
			void read();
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
				"Caller audio": audioOnly ? bitrate(speed.sent) : undefined,
				"Agent audio": audioOnly ? bitrate(speed.audio) : undefined,
				"Audio late": audio?.late.toString(),
				"Audio stalls": audio && stalls(audio),
				Underruns: audio?.underruns.toString(),
				...media.extra,
			});
		};
		return { draw, sample, stats: counted };
	}
}
