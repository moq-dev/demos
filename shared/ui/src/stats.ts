/** Network diagnostics for an active embed. */
import { Duration, now } from "@moq/clock";
import type * as Moq from "@moq/net";
import { type Effect, Signal } from "@moq/signals";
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
	publisher?: { rtt: Duration; hops?: number };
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
		return seconds > 0 && a !== undefined && b !== undefined && b >= a ? (b - a) / seconds : undefined;
	};
	const audio = rate("audio");
	const video = rate("video");
	const sent = rate("sentAudioBytes");
	const total =
		audio === undefined && video === undefined && sent === undefined
			? undefined
			: 8 * ((audio ?? 0) + (video ?? 0) + (sent ?? 0));
	return {
		total,
		fps: rate("frames"),
		audio: audio === undefined ? undefined : audio * 8,
		sent: sent === undefined ? undefined : sent * 8,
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
			attributes: { "aria-label": "Network stats", "aria-expanded": "false" },
		},
		create("span", { className: "network-bars", attributes: { "aria-hidden": "true" } }),
		this.#label,
	);
	readonly #open = new Signal(false);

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
			effect.run((poll) => {
				const open = poll.get(this.#open);
				this.#button.setAttribute("aria-expanded", String(open));
				const panel = open ? this.#panel(poll, link, props.audioOnly) : undefined;
				const tick = () => {
					const media = props.media();
					const current = counters(media);
					const speed = rates(previous ?? current, current);
					previous = current;
					const probe = link.probe.peek();
					const hop = probe?.rtt?.asMillis() || panel?.stats()?.rtt?.asMillis() || undefined;
					const kind = link.transport.peek();
					const badge = kind === "webtransport" ? "QUIC" : kind === "websocket" ? "QMux" : dash;
					const rtt = media.controlMs ?? hop;
					const source = media.controlMs === undefined ? "Relay" : "Control";
					this.#label.replaceChildren(`${source} ${millis(rtt)} · ${bitrate(speed.total)} · `, create("b", {}, badge));
					this.#button.title = `Network stats · ${this.#label.textContent}`;
					panel?.draw(media, speed, hop);
				};
				tick();
				poll.interval(tick, Duration.millis(open ? 250 : 1000));
			});
		});
	}

	#panel(effect: Effect, link: BorrowedConnection, audioOnly = false) {
		const rtt = graph(effect, "RTT", { color: "var(--_accent)", format: formatMillis });
		const traffic = graph(effect, "Bitrate", { color: "var(--_marker)", format: formatBitrate });
		const playback = graph(effect, audioOnly ? "Audio jitter" : "Frame rate", {
			color: "var(--_accent)",
			format: audioOnly ? formatMillis : formatFps,
		});
		const rows = create("dl");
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
		let stats: Moq.Connection.Stats | undefined;
		let pending = false;
		const read = async () => {
			if (pending) return;
			pending = true;
			try {
				stats = link.sample.peek() ?? (await link.stats());
			} catch {
				stats = undefined;
			} finally {
				pending = false;
			}
		};

		const draw = (media: MediaStats, speed: ReturnType<typeof rates>, hop?: number) => {
			void read();
			rtt.push(media.controlMs ?? hop);
			traffic.push(speed.total);
			playback.push(audioOnly ? media.jitter?.asMillis() : speed.fps);
			const kind = link.transport.peek();
			// QMux introduced liveness and datagrams together. Peers may decline datagrams.
			const capable = kind === "webtransport" || link.liveness.peek() !== undefined;
			const { video, audio, publisher } = media;
			const stalls = (d: Decoder) => `${d.stalls} · ${formatMillis(d.stalled.asMillis())}`;
			const values: Record<string, string | undefined> = {
				"Control RTT": media.controlMs === undefined ? undefined : millis(media.controlMs),
				"Relay hop RTT": millis(hop),
				"Publisher path":
					publisher &&
					[formatMillis(publisher.rtt.asMillis()), publisher.hops === undefined ? "" : `${publisher.hops} hops`]
						.filter(Boolean)
						.join(" · "),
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
			};
			rows.replaceChildren(
				...Object.entries(values).flatMap(([key, value]) =>
					value === undefined ? [] : [create("dt", {}, key), create("dd", {}, value)],
				),
			);
		};
		return { draw, stats: () => link.sample.peek() ?? stats };
	}
}
