import { Duration } from "@moq/clock";
import type * as Moq from "@moq/net";
import { type Member, Metadata } from "@moq/room";
import { Derived, Effect, type Getter, Signal } from "@moq/signals";
import * as Watch from "@moq/watch";
import Settings from "../settings";
import { consumeExtras } from "./metadata";
import type { PeerAudio } from "./volume";

interface WatchBroadcastProps extends PeerAudio {
	member: Member;
	connection: Moq.Connection;
	visible: Getter<boolean>;
	/** What to call a broadcast that names no user, instead of its path. */
	fallback?: string;
}

/** A room member's media and metadata adapted for Hang's WebGL tile. */
export class WatchBroadcast {
	readonly role = "watch" as const;
	readonly name;
	readonly connection;
	readonly muted;
	readonly volume;
	readonly grant;
	readonly delay;
	readonly status;
	readonly location;
	readonly located;
	readonly chat;
	readonly user;
	readonly video;
	readonly audio;
	readonly #signals = new Effect();
	readonly #member: Member;
	readonly #visible = new Signal<Watch.Video.Visible>("never");
	readonly #target = new Signal<Watch.Video.Target | undefined>(undefined);
	readonly #pan = new Signal(0);
	readonly #player: Signal<Watch.Player>;
	readonly #preserveMoves;

	constructor({ member, connection, visible, muted, volume, fallback }: WatchBroadcastProps) {
		this.name = member.path;
		this.connection = connection;
		this.#member = member;
		this.muted = muted;
		this.volume = volume;

		// Close the member's default canvas player; Hang drives a headless Watch.Player directly
		// with explicit visibility and simulcast pixel targets for its shared WebGL canvas.
		member.player.close();

		this.#signals.watch(visible, (shown) => this.#visible.set(shown ? "always" : "never"));
		this.#signals.run((effect) => member.muted.set(!effect.get(Settings.audio.enabled) || effect.get(muted)));
		this.#signals.run((effect) => member.volume.set(effect.get(Settings.audio.volume) * effect.get(volume)));

		const makePlayer = () =>
			new Watch.Player({
				origin: member.in.origin,
				name: member.path,
				follow: true,
				video: { visible: this.#visible, target: this.#target },
				audio: { muted: member.muted, volume: member.volume },
				viewer: { viewers: member.in.viewers },
			});

		this.#player = new Signal(makePlayer());
		this.#signals.cleanup(() => this.#player.peek().close());

		this.grant = this.#follow((player) => player.out.grant);
		const delay = this.#follow((player) => player.sync.out.delay);
		this.delay = new Derived([delay], (value) => value ?? Duration.ZERO);
		this.status = this.#follow((player) => player.broadcast.out.status);
		// Member.user follows the canvas player we closed. Read profiles from the active headless
		// player instead, including its replacement after Retry.
		const user = Metadata.userFields();
		this.#signals.run((effect) => {
			const profile = Metadata.consume(effect.get(this.#player).broadcast);
			effect.cleanup(() => profile.close());
			effect.proxy(user.name, profile.user.name);
			effect.proxy(user.avatar, profile.user.avatar);
			effect.proxy(user.color, profile.user.color);
		});
		this.user = {
			name: new Derived([user.name], (name) => name ?? fallback),
			avatar: user.avatar,
			color: user.color,
		};

		const out = {
			catalog: this.#follow((player) => player.broadcast.out.catalog),
			active: this.#follow((player) => player.broadcast.out.active),
		};
		const extras = consumeExtras({ in: member.in, out }, this.status);
		this.#preserveMoves = extras.preserveMoves;
		this.#signals.cleanup(() => extras.close());
		this.location = extras.location;
		this.located = extras.located;
		this.chat = extras.chat;

		const frames = new Signal(this.#player.peek().video.frames);
		this.#signals.run((effect) => {
			const player = effect.get(this.#player);

			// Resubscribe when the decoder drops its picture to release the held frame and show the avatar.
			const { video } = player;
			frames.set(video.frames);
			const showing = effect.computed((effect) => effect.get(video.out.timestamp) !== undefined);
			effect.run((effect) => {
				if (effect.get(showing)) effect.cleanup(() => frames.set(video.frames, true));
			});
		});

		const catalog = this.#follow((player) => player.video.source.out.catalog);
		this.video = {
			frame: Watch.latestFrame(this.#signals, frames),
			display: this.#follow((player) => player.video.out.display),
			catalog,
			available: this.#follow((player) => player.video.source.out.available),
			target: this.#target,
			active: this.#follow((player) => player.video.source.out.track),
			error: this.#follow((player) => player.video.out.error),
			unsupported: this.#follow((player) => player.video.source.out.error),
			stalled: this.#follow((player) => player.video.out.stalled),
			stats: this.#follow((player) => player.video.out.stats),
			flip: new Derived([catalog], (value) => value?.flip ?? false),
		};
		this.audio = {
			pan: this.#pan,
			context: this.#follow((player) => player.audio.out.context),
			root: this.#follow((player) => player.audio.out.root),
			catalog: this.#follow((player) => player.audio.source.out.catalog),
			available: this.#follow((player) => player.audio.source.out.available),
			active: this.#follow((player) => player.audio.source.out.track),
			error: this.#follow((player) => player.audio.out.error),
			unsupported: this.#follow((player) => player.audio.source.out.error),
			stats: this.#follow((player) => player.audio.out.stats),
			jitter: this.#follow((player) => player.audio.out.jitter),
		};

		for (const [kind, error] of [
			["video", this.video.error],
			["audio", this.audio.error],
		] as const) {
			this.#signals.watch(error, (err) => {
				if (err) console.error(`${member.path}: ${kind} playback failed:`, err);
			});
		}
	}

	/** The room member backing this tile. */
	get member() {
		return this.#member;
	}

	/** The active Watch.Player for this tile. */
	get player() {
		return this.#player.peek();
	}

	// Tile consumers keep their subscriptions when the player is replaced on retry.
	#follow<T>(pick: (player: Watch.Player) => Getter<T> | undefined): Getter<T | undefined> {
		return this.#signals.computed((effect) => {
			const current = pick(effect.get(this.#player));
			return current && effect.get(current);
		});
	}

	/** Replace a failed player, keeping the same origin, viewer budget, and tile controls. */
	retry() {
		if (this.#signals.abort.aborted) return;
		this.#preserveMoves();
		const previous = this.#player.peek();
		previous.close();
		this.#player.set(
			new Watch.Player({
				origin: this.#member.in.origin,
				name: this.#member.path,
				follow: true,
				video: { visible: this.#visible, target: this.#target },
				audio: { muted: this.#member.muted, volume: this.#member.volume },
				viewer: { viewers: this.#member.in.viewers },
			}),
		);
	}

	/** What was received and played of each rendition so far, by catalog ID. */
	feedback() {
		return this.#signals.abort.aborted ? {} : this.#player.peek().feedback();
	}

	close() {
		this.#signals.close();
		this.#member.close();
	}
}
