/**
 * The non-UI game session backend.
 *
 * Lives in its own module (not the package entry) so UI components can import
 * `Game`/`KEY_MAP` without pulling in `index.ts`, which re-exports the element.
 *
 * @module
 */
import { Duration } from "@moq/clock";
import * as Json from "@moq/json";
import * as Moq from "@moq/net";
import * as Watch from "@moq/watch";
import type { BorrowedConnection } from "@moq-demos/ui/embed";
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
	// Counts the commands sent, so a repeated one, such as a second reset while the video is
	// stalled, is a new value the snapshot producer publishes rather than skips as unchanged.
	seq: number;
}

// Stop publishing commands after 60s of no input.
const FEEDBACK_IDLE = Duration.secs(60);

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
	readonly #viewerPrefix: string;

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
	/** How many controllers viewers can pick between. */
	readonly controllers = new Moq.Signals.Signal(1);
	/** The controller this viewer plays, counted from 0. */
	readonly controller = new Moq.Signals.Signal(0);
	/** The native resolution of the video, or undefined before the catalog arrives. */
	readonly dimensions = new Moq.Signals.Signal<Dimensions | undefined>(undefined);
	/** The identifier of this viewer's command broadcast while it publishes. */
	readonly viewerId = new Moq.Signals.Signal<string | undefined>(undefined);

	/** The canvas the video renders into, set by the UI once it is mounted. */
	readonly canvas = new Moq.Signals.Signal<HTMLCanvasElement | undefined>(undefined);

	// The video rendition target, owned here and wired into the video source as an input.
	readonly #target = new Moq.Signals.Signal<Watch.Video.Target | undefined>(undefined);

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

	// The newest command, which the command broadcast publishes once it is open.
	#command = new Moq.Signals.Signal<Command | undefined>(undefined);
	#seq = 0;
	readonly #connection: BorrowedConnection;
	#feedbackActive = new Moq.Signals.Signal(false);

	constructor(config: GameConfig) {
		const { sessionId, connection, expanded, gamePrefix } = config;
		this.sessionId = sessionId;
		this.expanded = expanded;
		this.#viewerPrefix = config.viewerPrefix;
		this.#connection = connection;

		// Derive active state from expanded + hovered.
		this.#signals.run(this.#runActive.bind(this));

		// Video pipeline.
		this.broadcast = new Watch.Broadcast({
			origin: config.origin,
			name: Moq.Path.from(gamePrefix, sessionId),
			enabled: true,
		});
		this.#signals.cleanup(() => this.broadcast.close());

		this.videoSource = new Watch.Video.Source({
			broadcast: this.broadcast,
			target: this.#target,
			rate: new Moq.Signals.Derived([connection.probe], (probe) => probe?.estimatedRecvRate),
		});
		this.#signals.cleanup(() => this.videoSource.close());

		this.audioSource = new Watch.Audio.Source({
			broadcast: this.broadcast,
		});
		this.#signals.cleanup(() => this.audioSource.close());

		this.sync = new Watch.Sync({ delay: this.delay });
		this.#signals.cleanup(() => this.sync.close());

		this.#signals.run((effect) => this.dimensions.set(nativeDimensions(effect.get(this.videoSource.out.catalog))));
		this.#signals.run(this.#runPixelBudget.bind(this));

		const videoEnabled = new Moq.Signals.Signal(true);
		this.videoDecoder = new Watch.Video.Decoder({
			source: this.videoSource,
			sync: this.sync,
			enabled: videoEnabled,
		});
		this.#signals.cleanup(() => this.videoDecoder.close());

		// Renderer needs a canvas created by the UI layer, set via `canvas`.
		this.videoRenderer = new Watch.Video.Renderer({ decoder: this.videoDecoder, canvas: this.canvas });
		this.#signals.cleanup(() => this.videoRenderer.close());

		// Download on the grid or when expanded, but only while the tile is on-screen.
		// Reads the renderer's visibility, so it must run after the renderer exists.
		this.#signals.run(this.#runVideoEnabled.bind(this, videoEnabled));

		// Audio pipeline. The emitter stops the download when muted or paused.
		const audioEnabled = new Moq.Signals.Signal(false);
		this.audioDecoder = new Watch.Audio.Decoder({
			source: this.audioSource,
			sync: this.sync,
			enabled: audioEnabled,
		});
		this.#signals.cleanup(() => this.audioDecoder.close());

		const audioPaused = new Moq.Signals.Signal(true);
		this.#signals.run(this.#runAudioPaused.bind(this, audioPaused));

		this.audioEmitter = new Watch.Audio.Emitter({
			decoder: this.audioDecoder,
			volume: this.volume,
			muted: this.userMuted,
			paused: audioPaused,
		});
		this.#signals.cleanup(() => this.audioEmitter.close());
		this.#signals.proxy(audioEnabled, this.audioEmitter.out.enabled);

		// Resume AudioContext on first user interaction (browser autoplay policy).
		for (const event of ["click", "touchstart", "touchend", "mousedown", "keydown"]) {
			this.#signals.event(document, event, () => {
				const ctx = this.audioDecoder.out.context.peek();
				if (ctx?.state === "suspended") ctx.resume();
			});
		}

		// Subscribe to status track.
		this.#signals.run(this.#runStatus.bind(this));
		this.#signals.run(this.#runControllers.bind(this));

		// The command broadcast, published while this viewer gives input.
		this.#signals.run(this.#runCommands.bind(this, connection, config.origin));
		this.#signals.run(this.#runFeedbackIdle.bind(this));
	}

	/** Send a button state update. */
	sendButtons() {
		const buttons = [...this.heldButtons];
		this.localButtons.set(buttons);
		// Named only where there is a choice, so a single-controller game's commands stay as they always were.
		const controller = this.controllers.peek() > 1 ? { controller: this.controller.peek() } : {};
		this.sendCommand({ type: "buttons", buttons, ...controller });
	}

	/** Play another controller, taking any held buttons along. */
	selectController(controller: number) {
		this.controller.set(controller);
		// Joins right away, so the other players see it before the first press.
		this.sendButtons();
	}

	/** Send a command to the emulator. Dropped while disconnected, since it would land late and out of context. */
	sendCommand(cmd: Record<string, unknown>) {
		if (this.#connection.status.peek() !== "connected") return;

		// Publish commands on input, with idle timeout.
		this.#feedbackActive.set(true);

		this.#command.set({ cmd, timestamps: this.#timestamps(), seq: ++this.#seq }, true);
	}

	/** Collect media timestamps, in milliseconds, at each pipeline stage for latency measurement. */
	#timestamps(): { label: string; ts: number }[] {
		const entries: { label: string; ts: number }[] = [];
		const received = this.sync.out.timestamp.peek();
		if (received != null) entries.push({ label: "received", ts: received.asMillis() });
		const decoded = this.videoDecoder.out.timestamp.peek();
		if (decoded != null) entries.push({ label: "decoded", ts: decoded.asMillis() });
		const rendered = this.videoRenderer.out.timestamp.peek();
		if (rendered != null) entries.push({ label: "rendered", ts: rendered.asMillis() });
		return entries;
	}

	/** Stop playback and input for this session. */
	close() {
		this.#signals.close();
	}

	// --- Effect callbacks ---

	#runActive(effect: Moq.Signals.Effect) {
		const exp = effect.get(this.expanded);
		const hover = effect.get(this.hovered);
		this.active.set(exp === this.sessionId || hover);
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

	#runVideoEnabled(videoEnabled: Moq.Signals.Signal<boolean>, effect: Moq.Signals.Effect) {
		const exp = effect.get(this.expanded);
		const visible = effect.get(this.videoRenderer.out.visible);
		// On the grid or when expanded, but never download an off-screen tile.
		videoEnabled.set((exp === undefined || exp === this.sessionId) && visible);
	}

	#runAudioPaused(audioPaused: Moq.Signals.Signal<boolean>, effect: Moq.Signals.Effect) {
		const active = effect.get(this.active);
		audioPaused.set(!active);
	}

	#runStatus(effect: Moq.Signals.Effect) {
		const active = effect.get(this.broadcast.out.active);
		if (!active) return;

		// Reconstruct each status from snapshots and deltas, validated against the schema.
		const consumer = new Json.Snapshot.Consumer({
			track: active.track("status"),
			schema: GameStatusSchema,
			priority: 10,
		});
		effect.cleanup(() => consumer.close());

		// Closing the consumer on cleanup unblocks a pending latest() (it returns undefined), so the loop
		// ends without racing the teardown. A rejection, whether a status that fails the schema or a
		// track closed with an error, ends the loop.
		effect.spawn(async () => {
			// A failed read ends the loop, so release the subscription instead of downloading what nothing reads.
			try {
				for (;;) {
					const status = (await consumer.latest())?.value;
					if (!status) break;

					this.status.set(status);
				}
			} finally {
				consumer.close();
			}
		});
	}

	#runFeedbackIdle(effect: Moq.Signals.Effect) {
		if (!effect.get(this.#feedbackActive)) return;
		// Every command restarts the idle timer.
		effect.get(this.#command);
		effect.timer(() => this.#feedbackActive.set(false), FEEDBACK_IDLE);
	}

	#runCommands(connection: BorrowedConnection, origin: Moq.Origin.Table, effect: Moq.Signals.Effect) {
		// Publishing goes through the origin, but gate on a live connection anyway: a command broadcast
		// for a game nobody is connected to is feedback into the void. Losing it or deactivating drops
		// pending input, which would otherwise replay on the next broadcast.
		if (effect.get(connection.status) !== "connected" || !effect.get(this.active)) {
			this.#feedbackActive.set(false);
			this.#command.set(undefined);
			return;
		}

		if (!effect.get(this.#feedbackActive)) return;

		// A new id per activation: the emulator keys this viewer's buttons and latency by it.
		const viewerId = randomId();
		this.viewerId.set(viewerId);

		const route = origin.route(Moq.Path.from(this.#viewerPrefix, this.sessionId, viewerId));
		effect.cleanup(() => {
			route.close();
			this.viewerId.set(undefined);
		});

		const track = route.broadcast.createTrack("command", { timescale: Moq.Time.Timescale.MILLI });
		if (!track) throw new Error("the track already exists");
		const producer = new Json.Snapshot.Producer<Record<string, unknown>>({ track });
		effect.cleanup(() => producer.finish());
		effect.run(this.#runCommandTrack.bind(this, track, producer));
	}

	#runCommandTrack(
		track: Moq.Track.Producer,
		producer: Json.Snapshot.Producer<Record<string, unknown>>,
		effect: Moq.Signals.Effect,
	) {
		if (effect.get(track.closed) !== undefined) return;

		const command = effect.get(this.#command);
		if (!command) return;

		producer.update({ ...command.cmd, timestamps: command.timestamps, seq: command.seq }, Moq.Time.Timestamp.now());
	}
}

// Six random base-36 characters: unique enough among one game's viewers.
function randomId(): string {
	const bytes = crypto.getRandomValues(new Uint8Array(6));
	return Array.from(bytes, (byte) => (byte % 36).toString(36)).join("");
}
