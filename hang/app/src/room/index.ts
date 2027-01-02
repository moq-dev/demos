import type * as Moq from "@moq/net";
import { Member, Room as MoqRoom, Paths, type Remote } from "@moq/room";
import { type Dispose, Effect, Signal } from "@moq/signals";
import type { Canvas } from "./canvas";
import * as Demo from "./demo";
import type { Local } from "./local";
import { Locator } from "./locator";
import { fallbackName } from "./name";
import * as Peers from "./peers";
import { Space } from "./space";
import { PeerVolumes } from "./volume";
import { WakeLock } from "./wakelock";
import { WatchBroadcast } from "./watch";

// What a room needs: the relay connection, canvas, and our own broadcasts.
interface RoomProps {
	connection: Moq.Connection;
	canvas: Canvas;
	local?: Local;
	/** Dials the demo stream's relay, the public one by default. */
	dialDemo?: () => Moq.Connection;
}

// A joined room, which watches every peer and lays them out beside our own tiles.
export class Room {
	connection: Moq.Connection;
	readonly local?: Local;
	space: Space;
	/** One name per participant, even while they share a screen. */
	readonly names = new Signal(new Map<Moq.Path.Valid, string>());
	/** Watched audio contexts waiting for a visitor gesture. Each player owns its own context. */
	readonly suspended = new Signal(new Set<AudioContext>());
	/** The demo stream a visitor alone in the room may add. */
	readonly demo: Demo.Demo;

	// Whom the visitor muted or turned down, for as long as they stay in this room.
	#volumes = new PeerVolumes();

	#signals = new Effect();

	constructor(props: RoomProps) {
		this.connection = props.connection;
		this.local = props.local;
		this.space = new Space(props.canvas, { canDrag: !!props.local });
		if (props.local) this.#publish(props.local);

		// The connection URL already carries the room, so the whole origin is the room.
		const room = new MoqRoom({
			origin: this.connection.origin,
			// Keep filtering our own announcements until the publisher has withdrawn them.
			identity: props.local?.core.in.identity,
			enabled: props.local?.core.enabled,
			viewers: this.connection.viewers,
		});
		this.#signals.cleanup(() => room.close());

		// Keep existing tiles and their placement when someone else joins or leaves.
		const mounted = new Map<Remote, Dispose>();
		this.#signals.run((effect) => {
			const remotes = effect.get(room.out.remotes);
			for (const [remote, dispose] of mounted) {
				if (remotes.get(remote.identity) === remote) continue;
				dispose();
				mounted.delete(remote);
			}
			for (const remote of remotes.values()) {
				if (mounted.has(remote)) continue;
				mounted.set(
					remote,
					this.#signals.run((effect) => this.#remote(effect, remote)),
				);
			}
		});

		// The demo is watched like any peer, but over its own connection and without joining the roster.
		this.demo = new Demo.Demo(this.#signals, this.connection, this.names);
		const dialDemo = props.dialDemo ?? Demo.dial;
		this.#signals.run((effect) => {
			if (!effect.get(this.demo.enabled)) return;
			const connection = dialDemo();
			effect.cleanup(() => connection.close());
			const { origin, viewers } = connection;
			const member = new Member({ kind: "camera", path: Demo.PATH, origin, viewers });
			this.demo.watch(effect, connection, this.#addRemote(effect, member, connection, Demo.NAME));
		});

		// Keep one lock across changes of device, participant, or tile order while the call stays active.
		const active = this.#signals.computed((effect) => {
			if (!effect.get(this.space.canvas.visible)) return false;
			return (
				effect.get(this.names).size > 0 ||
				(!!props.local &&
					(!!effect.get(props.local.webcam.out.source) ||
						!!effect.get(props.local.microphone.out.source) ||
						!!effect.get(props.local.screen.out.source)))
			);
		});
		const wakeLock = new WakeLock(active);
		this.#signals.cleanup(() => wakeLock.close());
	}

	#publish(local: Local) {
		this.#signals.cleanup(local.publish());

		// Our camera's tile is up for as long as we're in the room, and our screen's while we share it.
		for (const [source, shown] of [
			[local.camera, () => true],
			[local.share, (effect: Effect) => !!effect.get(local.screen.out.source)],
		] as const) {
			this.#signals.run((effect) => {
				if (!shown(effect)) return;

				const identity = effect.get(local.identity);
				if (identity === undefined) return;
				const path = effect.get(source.name);
				if (path !== Paths.broadcastPath(identity, source === local.share ? "screen" : "camera")) return;
				const broadcast = this.space.add(path, source, source === local.share);
				effect.cleanup(() => void this.space.remove(path));

				// Point out the new tile, briefly; Locator closes itself once its fade finishes.
				const locator = new Locator(broadcast);
				effect.cleanup(() => locator.close());
			});
		}
	}

	#remote(effect: Effect, remote: Remote) {
		const { identity, out } = remote;
		this.names.mutate((names) => names.set(identity, fallbackName(identity)));
		effect.cleanup(() => this.names.mutate((names) => names.delete(identity)));
		for (const slot of [out.camera, out.screen]) {
			effect.run((effect) => {
				const member = effect.get(slot);
				if (!member) return;
				const watch = this.#addRemote(effect, member, this.connection);
				// A screen has its own tile label. Keep the last camera name across reconnects.
				if (member.kind === "camera") {
					effect.watch(watch.user.name, (name) => {
						if (name) this.names.mutate((names) => names.set(identity, name));
					});
				}
			});
		}
	}

	// Watch `member` over `connection` in a new tile, called `fallback` while its broadcast names no user.
	#addRemote(effect: Effect, member: Member, connection: Moq.Connection, fallback?: string) {
		const watch = new WatchBroadcast({
			member,
			connection,
			fallback,
			visible: this.space.canvas.visible,
			...this.#volumes.use(effect, member.path),
		});
		this.space.add(member.path, watch, member.kind === "screen");
		effect.cleanup(() => {
			// The room closes the original member on departure. Stop a retry's replacement just as soon.
			watch.member.close();
			void this.space.remove(member.path).then(() => watch.close());
		});

		effect.run((effect) => {
			// An idle or muted player must not ask the visitor to unlock its suspended graph.
			if (effect.get(member.muted) || !effect.get(watch.audio.active)) return;
			const context = effect.get(watch.audio.root)?.context ?? effect.get(watch.audio.context);
			if (!(context instanceof AudioContext)) return;

			const remove = () => this.suspended.mutate((contexts) => contexts.delete(context));
			const update = () => {
				// Safari can also interrupt an active context, for example during a call.
				if (context.state === "running" || context.state === "closed") remove();
				else this.suspended.mutate((contexts) => contexts.add(context));
			};
			effect.event(context, "statechange", update);
			effect.cleanup(remove);
			update();
		});

		if (!this.local) return watch;
		// Follow the moves this peer asks of each local window, while Remote Control allows it.
		for (const local of [this.local.camera, this.local.share]) {
			const target = local.location.window;
			const inbox = new Peers.Inbox(target);
			effect.cleanup(() => inbox.close());

			effect.run((effect) => {
				const handle = effect.get(target.handle);
				const movable = effect.get(target.movable);
				const request =
					handle && movable ? Peers.pending(effect.get(watch.location.peers.positions), handle) : undefined;
				inbox.receive(request);
			});
		}
		return watch;
	}

	/** Start every suspended remote AudioContext in the same user gesture, even if one stays pending. */
	resumeAudio() {
		const contexts = new Set(this.suspended.peek());
		for (const broadcast of this.space.lookup.values()) {
			if (broadcast.source.role !== "watch") continue;
			const context = broadcast.source.audio.root.peek()?.context ?? broadcast.source.audio.context.peek();
			if (context instanceof AudioContext && context.state !== "running" && context.state !== "closed") {
				contexts.add(context);
			}
		}
		for (const context of contexts) {
			void context.resume().catch((error) => console.warn("Could not resume remote audio", error));
		}
	}

	close() {
		this.#signals.close();
		this.space.close();
		this.suspended.set(new Set());
	}
}
