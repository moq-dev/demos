/**
 * The non-UI game session backend.
 *
 * Lives in its own module (not the package entry) so UI components can import
 * `Game`/`KEY_MAP` without pulling in `index.ts`, which re-exports the element.
 *
 * @module
 */
import { Duration, sleep } from "@moq/clock";
import { ControlPublisher } from "@moq/demo-ui/control";
import type { BorrowedConnection } from "@moq/demo-ui/embed";
import * as Json from "@moq/json";
import * as Moq from "@moq/net";
import * as Watch from "@moq/watch";
import type { GameStatus } from "./schemas.ts";
import { GameStatusSchema } from "./schemas.ts";

/** Configuration for creating a Game instance. */
export interface GameConfig {
	/** Unique session identifier (e.g. the ROM name). */
	sessionId: string;
	/** MoQ connection to the relay. */
	connection: BorrowedConnection;
	/** The origin viewer broadcasts are published into and the game broadcast arrives in. */
	origin: Moq.Origin.Table;
	/** Shared signal tracking which game is currently expanded. */
	expanded: Moq.Signals.Signal<string | undefined>;
	/** MoQ path prefix for game broadcasts (e.g. "anon/boy/game"). */
	gamePrefix: string;
	/** MoQ path prefix for viewer broadcasts (e.g. "anon/boy/viewer"). */
	viewerPrefix: string;
}

/** The parts of the catalog's video section that size the picture. */
interface Catalog {
	display?: Dimensions;
	renditions: Record<string, { codedWidth?: number; codedHeight?: number }>;
}

/** A command with captured timestamps, published via the command signal. */
interface Command {
	cmd: Record<string, unknown>;
	timestamps: { label: string; ts: number }[];
}

// Stop publishing commands after 60s of no input.
const FEEDBACK_IDLE = Duration.secs(60);

// How soon to read the status again after a read fails, doubling up to the max.
const STATUS_RETRY_MS = 1_000;
const STATUS_RETRY_MAX_MS = 30_000;

// The most controllers any supported console has.
const MAX_CONTROLLERS = 4;

/** A picture size in pixels. */
export interface Dimensions {
	/** The width in pixels. */
	width: number;
	/** The height in pixels. */
	height: number;
}

/** The console's native resolution: the catalog's display size, or else its largest rendition. */
export function nativeDimensions(catalog: Catalog | undefined): Dimensions | undefined {
	const sizes = Object.values(catalog?.renditions ?? {}).map(({ codedWidth = 0, codedHeight = 0 }) => ({
		width: codedWidth,
		height: codedHeight,
	}));
	const { width, height } =
		catalog?.display ??
		sizes.reduce((a, b) => (b.width * b.height > a.width * a.height ? b : a), { width: 0, height: 0 });
	return width > 0 && height > 0 ? { width, height } : undefined;
}

/** Key mapping from keyboard keys to console buttons. */
export const KEY_MAP: Record<string, string> = {
	ArrowUp: "up",
	w: "up",
	W: "up",
	ArrowDown: "down",
	s: "down",
	S: "down",
	ArrowLeft: "left",
	a: "left",
	A: "left",
	ArrowRight: "right",
	d: "right",
	D: "right",
	z: "b",
	Z: "b",
	x: "a",
	X: "a",
	Enter: "start",
	Shift: "select",
};

/**
 * A game streaming session for the non-UI backend.
 *
 * Manages video/audio playback, input commands, and status tracking
 * for a single game session. The UI layer reads signals from this
 * class to render the interface.
 */
export class Game {
	/** The session identifier, such as the ROM name. */
	readonly sessionId: string;
	readonly #signals = new Moq.Signals.Effect();

	/** The session currently expanded, shared by every game on the page. */
	readonly expanded: Moq.Signals.Signal<string | undefined>;

	/** Whether the pointer is over this game's tile. */
	readonly hovered = new Moq.Signals.Signal(false);
	/** Whether this game is expanded or hovered, which enables audio and input. */
	readonly active = new Moq.Signals.Signal(false);
	/** The playback delay target. */
	readonly delay = new Moq.Signals.Signal<Watch.Delay>("auto");
	/** Whether the viewer muted this game. */
	readonly userMuted = new Moq.Signals.Signal(false);
	/** The playback volume, from 0 to 1. */
	readonly volume = new Moq.Signals.Signal(0.25);
	/** The latest status the emulator published, or undefined before the first. */
	readonly status = new Moq.Signals.Signal<GameStatus | undefined>(undefined);
	#statusRead = false;
	/** How many controllers viewers can pick between. */
	readonly controllers = new Moq.Signals.Signal(1);
	/** The controller this viewer plays, counted from 0. */
	readonly controller = new Moq.Signals.Signal(0);
	/** The native resolution of the video, or undefined before the catalog arrives. */
	readonly dimensions = new Moq.Signals.Signal<Dimensions | undefined>(undefined);
	/** The identifier of this viewer's command broadcast while it publishes. */
	readonly viewerId = new Moq.Signals.Signal<string | undefined>(undefined);

	/** The latest round trip for an applied button state, independent of playout. */
	readonly controlMs = new Moq.Signals.Signal<number | undefined>(undefined);

	/** The canvas the video renders into, set by the UI once it is mounted. */
	readonly canvas = new Moq.Signals.Signal<HTMLCanvasElement | undefined>(undefined);

	// The video rendition target, owned here and wired into the video source as an input.
	readonly #target = new Moq.Signals.Signal<Watch.Video.Target | undefined>(undefined);

	readonly #player: Watch.Player;

	/** The game's broadcast. */
	readonly broadcast: Watch.Broadcast;
	/** The clock that keeps video and audio in step. */
	readonly sync: Watch.Sync;
	/** Picks the video rendition to fetch. */
	readonly videoSource: Watch.Video.Source;
	/** Decodes the video rendition. */
	readonly videoDecoder: Watch.Video.Decoder;
	/** Draws decoded frames into {@link canvas}. */
	readonly videoRenderer: Watch.Video.Renderer;
	/** Picks the audio rendition to fetch. */
	readonly audioSource: Watch.Audio.Source;
	/** Decodes the audio rendition. */
	readonly audioDecoder: Watch.Audio.Decoder;
	/** Plays decoded audio. */
	readonly audioEmitter: Watch.Audio.Emitter;

	/** The console buttons currently held down. */
	readonly heldButtons = new Set<string>();
	/** Snapshot of heldButtons at the last send, for immediate local feedback. */
	readonly localButtons = new Moq.Signals.Signal<readonly string[]>([]);
	/** The input source currently holding each button. */
	readonly #holds = new Map<string, string>();

	// The newest command, which the command broadcast publishes once it is open.
	#command = new Moq.Signals.Signal<Command | undefined>(undefined);
	readonly #connection: BorrowedConnection;
	readonly #publisher: ControlPublisher<Record<string, unknown>>;

	constructor(config: GameConfig) {
		const { sessionId, connection, expanded, gamePrefix } = config;
		this.sessionId = sessionId;
		this.expanded = expanded;
		this.#connection = connection;
		this.#publisher = new ControlPublisher({
			origin: new Moq.Signals.Signal(config.origin),
			viewerPrefix: new Moq.Signals.Signal(Moq.Path.from(config.viewerPrefix, sessionId)),
			track: "command",
			timescale: Moq.Time.Timescale.MILLI,
			deltas: true,
			idle: FEEDBACK_IDLE,
			snapshot: (stamp) => {
				const command = this.#command.peek();
				return {
					...(command?.cmd ?? { type: "buttons", buttons: [] }),
					timestamps: command?.timestamps ?? [],
					seq: stamp.sequence,
					...(command?.cmd.type === "buttons" ? { sent_ms: stamp.sentMs } : {}),
				};
			},
			onStop: () => {
				this.controlMs.set(undefined);
				this.#command.set(undefined);
			},
		});
		this.#signals.cleanup(() => this.#publisher.close());
		this.#signals.run((effect) => this.viewerId.set(effect.get(this.#publisher.viewer)));

		// Derive active state from expanded + hovered, starting from their current values.
		this.active.set(this.#isActive());
		this.#signals.run(this.#runActive.bind(this));

		// Filter equal policies so expanding a visible tile never restarts its IntersectionObserver.
		const visible = new Moq.Signals.Signal<Watch.Video.Visible>("20%");
		this.#signals.run((effect) => {
			const id = effect.get(expanded);
			visible.set(id === undefined || id === sessionId ? "20%" : "never");
		});
		const audioMuted = new Moq.Signals.Derived([this.userMuted, this.active], (muted, active) => muted || !active);
		const player = new Watch.Player({
			origin: config.origin,
			name: Moq.Path.from(gamePrefix, sessionId),
			delay: this.delay,
			video: { target: this.#target, canvas: this.canvas, visible },
			audio: { volume: this.volume, muted: audioMuted },
			viewer: { viewers: connection.viewers },
		});
		this.#player = player;
		this.#signals.cleanup(() => player.close());

		// Keep the headless Game API while Player owns the pipeline.
		this.broadcast = player.broadcast;
		this.sync = player.sync;
		this.videoSource = player.video.source;
		this.videoDecoder = player.video;
		this.videoRenderer = player.renderer;
		this.audioSource = player.audio.source;
		this.audioDecoder = player.audio;
		this.audioEmitter = player.emitter;

		this.#signals.run((effect) => this.dimensions.set(nativeDimensions(effect.get(this.videoSource.out.catalog))));
		this.#signals.run(this.#runPixelBudget.bind(this));

		// Player unlocks only enabled decoders. A gesture on one tile should also unlock the
		// others for later hover, without downloading audio. https://github.com/moq-dev/moq/issues/14935
		this.#signals.run((effect) => {
			const context = effect.get(player.audio.out.context);
			if (!context || !effect.get(player.audio.source.out.config) || effect.get(player.audio.in.enabled)) return;

			const unlock = () => {
				if (context.state === "suspended") void context.resume().catch(() => {});
			};
			for (const event of ["pointerdown", "pointerup", "keydown", "click"]) {
				effect.event(document, event, unlock);
			}
		});

		// Subscribe to status track.
		this.#signals.run(this.#runStatus.bind(this));
		this.#signals.run(this.#runControllers.bind(this));

		// The command broadcast, published while this viewer gives input.
		this.#signals.run(this.#runCommands.bind(this, connection));
	}

	/** Send a button state update. */
	sendButtons() {
		if (!this.#canSend()) {
			this.#clearButtons();
			return;
		}
		const buttons = [...this.heldButtons];
		this.localButtons.set(buttons);
		// Named only where there is a choice, so a single-controller game's commands stay as they always were.
		const controller = this.controllers.peek() > 1 ? { controller: this.controller.peek() } : {};
		this.sendCommand({ type: "buttons", buttons, ...controller });
	}

	/** Hold a button for one input source. A source replaces its previous button. */
	hold(source: string, button: string): void {
		const previous = this.#holds.get(source);
		if (previous === button) return;
		if (previous !== undefined) {
			this.#holds.delete(source);
			if (![...this.#holds.values()].includes(previous)) this.heldButtons.delete(previous);
		}
		this.#holds.set(source, button);
		this.heldButtons.add(button);
		this.sendButtons();
	}

	/** Release the button held by one input source, preserving other sources' holds. */
	release(source: string): void {
		const button = this.#holds.get(source);
		if (button === undefined) return;
		this.#holds.delete(source);
		if (![...this.#holds.values()].includes(button)) this.heldButtons.delete(button);
		this.sendButtons();
	}

	/** Play another controller, taking any held buttons along. */
	selectController(controller: number) {
		this.controller.set(controller);
		// Joins right away, so the other players see it before the first press.
		this.sendButtons();
	}

	/** Send a command to the emulator. Dropped while disconnected or inactive, since it would land late and out of context. */
	sendCommand(cmd: Record<string, unknown>) {
		if (!this.#canSend()) return;

		this.#command.set({ cmd, timestamps: this.#timestamps() }, true);
	}

	#isActive(): boolean {
		const exp = this.expanded.peek();
		return exp === undefined ? this.hovered.peek() : exp === this.sessionId;
	}

	#canSend(): boolean {
		return this.#connection.status.peek() === "connected" && this.#isActive();
	}

	#clearButtons() {
		this.#holds.clear();
		this.heldButtons.clear();
		if (this.localButtons.peek().length > 0) this.localButtons.set([]);
	}

	/** Collect media timestamps, in milliseconds, at each pipeline stage for latency measurement. */
	#timestamps(): { label: string; ts: number }[] {
		const entries: { label: string; ts: number }[] = [];
		const received = this.#player.sync.out.timestamp.peek();
		if (received != null) entries.push({ label: "received", ts: received.asMillis() });
		const decoded = this.#player.video.out.timestamp.peek();
		if (decoded != null) entries.push({ label: "decoded", ts: decoded.asMillis() });
		const rendered = this.#player.renderer.out.timestamp.peek();
		if (rendered != null) entries.push({ label: "rendered", ts: rendered.asMillis() });
		return entries;
	}

	/** Stop playback and input for this session. */
	close() {
		this.#clearButtons();
		this.#signals.close();
		this.viewerId.set(undefined);
	}

	// --- Effect callbacks ---

	#runActive(effect: Moq.Signals.Effect) {
		const exp = effect.get(this.expanded);
		this.active.set(exp === undefined ? effect.get(this.hovered) : exp === this.sessionId);
	}

	#runPixelBudget(effect: Moq.Signals.Effect) {
		const exp = effect.get(this.expanded);
		const native = effect.get(this.dimensions);
		if (!native) {
			this.#target.set(undefined);
			return;
		}
		// Native on the grid. When expanded, allow 4x for quality.
		const pixels = native.width * native.height * (exp === this.sessionId ? 4 : 1);
		this.#target.set({ pixels });
	}

	#runControllers(effect: Moq.Signals.Effect) {
		const status = effect.get(this.status);
		if (!status) return;

		const controllers = Math.min(Math.max(Math.trunc(status.controllers ?? 1), 1), MAX_CONTROLLERS);
		this.controllers.set(controllers);
		// The game can come back with fewer controllers than the one picked.
		if (this.controller.peek() >= controllers) this.controller.set(0);
	}

	#runStatus(effect: Moq.Signals.Effect) {
		const active = effect.get(this.broadcast.out.active);
		if (!active) {
			if (this.#statusRead) {
				this.status.set(undefined);
				this.controlMs.set(undefined);
				this.#statusRead = false;
			}
			return;
		}

		// A read can fail or reach clean EOF while the broadcast is still up, from a status that fails
		// the schema or a track that was replaced or closed. Keep the last good status on read errors,
		// clear stale status on clean EOF, and retry until the broadcast goes away.
		let consumer: Json.Snapshot.Consumer<GameStatus> | undefined;
		// Unblocks a pending latest(), which then returns undefined.
		effect.cleanup(() => consumer?.close());
		effect.spawn(async () => {
			for (let backoff = STATUS_RETRY_MS; ; backoff = Math.min(backoff * 2, STATUS_RETRY_MAX_MS)) {
				// Reconstruct each status from snapshots and deltas, validated against the schema.
				consumer = new Json.Snapshot.Consumer({
					track: active.track("status"),
					schema: GameStatusSchema,
					priority: 10,
				});
				try {
					for (;;) {
						const next = await consumer.latest();
						if (effect.abort.aborted) return;
						if (!next) {
							this.status.set(undefined);
							this.controlMs.set(undefined);
							this.#statusRead = false;
							break;
						}
						this.#updateStatus(next.value);
						backoff = STATUS_RETRY_MS;
					}
				} catch (error) {
					if (effect.abort.aborted) return;
					console.warn("boy: status read failed, retrying", error);
				} finally {
					// Release the subscription instead of downloading what nothing reads.
					consumer.close();
				}
				try {
					await sleep(Duration.millis(backoff), { signal: effect.abort });
				} catch {
					return;
				}
			}
		});
	}

	#updateStatus(status: GameStatus) {
		const viewer = this.#publisher.viewer.peek();
		const echo = viewer && status.echoes?.[viewer];
		if (viewer && echo) {
			const ms = this.#publisher.echo(viewer, echo.seq, echo.sent_ms);
			if (ms !== undefined) this.controlMs.set(ms);
		} else {
			this.controlMs.set(undefined);
		}
		this.#statusRead = true;
		this.status.set(status);
	}

	#runCommands(connection: BorrowedConnection, effect: Moq.Signals.Effect) {
		// Publishing goes through the origin, but gate on a live connection anyway: a command broadcast
		// for a game nobody is connected to is feedback into the void. Losing it or deactivating drops
		// pending input and clears local button state, which would otherwise linger or replay later.
		if (effect.get(connection.status) !== "connected" || !effect.get(this.active)) {
			this.#publisher.stop();
			this.#command.set(undefined);
			this.#clearButtons();
			return;
		}

		if (!effect.get(this.#command)) return;
		if (this.#publisher.viewer.peek() === undefined) {
			this.#publisher.start({ held: this.heldButtons.size > 0 });
		} else {
			this.#publisher.send({ held: this.heldButtons.size > 0 });
		}
	}
}
