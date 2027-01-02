import * as Clock from "@moq/clock";
import { Effect, Signal } from "@moq/signals";
import type { JSX } from "@solidjs/web";
import { createEffect, createSignal, onCleanup, Show } from "solid-js";
import { Camera, Microphone } from "./controls";
import { Audio } from "./room/audio";
import type { Local } from "./room/local";
import Settings from "./settings";
import { solid } from "./util/solid";

// While silent on prejoin, probe at low frequency instead of spinning rAF every display refresh.
const IDLE_POLL = Clock.Duration.millis(150);

/** No grant or room until the visitor joins. The preview borrows the tracks owned by Local. */
export function Prejoin(props: {
	room: string;
	local: Local;
	error?: string;
	pending: boolean;
	join: (muted: boolean) => void;
}): JSX.Element {
	const { local } = props;
	const [name, setName] = createSignal(Settings.account.name.peek() ?? "");
	const camera = solid(local.core.camera.enabled);
	const mic = solid(local.core.microphone.enabled);
	const live = solid(local.webcam.out.source);
	const level = solid(local.camera.audio.level);
	const video = (<video muted autoplay playsinline aria-label="Camera preview" />) as HTMLVideoElement;
	createEffect(live, (media) => {
		const source = media?.video;
		if (!source || "frames" in source) return;
		video.srcObject = new MediaStream(["track" in source ? source.track : source]);
		return () => {
			video.srcObject = null;
		};
	});

	// Before WebGL takes over, drive the same microphone meter the room uses, without playing it back.
	// Park off rAF during silence (probing intermittently to wake on speech) and stop when hidden or OS-muted.
	const meter = new Effect((effect) => {
		const visible = new Signal(document.visibilityState !== "hidden");
		effect.event(document, "visibilitychange", () => visible.set(document.visibilityState !== "hidden"));

		effect.run((effect) => {
			if (!effect.get(visible) || effect.get(local.microphoneMuted) || !effect.get(local.camera.audio.root)) {
				local.camera.audio.level.set(0);
				return;
			}
			const audio = new Audio(local.camera);
			effect.cleanup(() => audio.close());
			const tick = () => {
				audio.tick();
				if (local.camera.audio.level.peek() > 0) effect.animate(tick);
				else effect.timer(tick, IDLE_POLL);
			};
			effect.animate(tick);
		});
	});
	onCleanup(() => meter.close());

	const join = (muted: boolean) => {
		if (props.pending) return;
		Settings.account.name.set(name().trim() || "Guest");
		props.join(muted);
	};

	return (
		<main class="prejoin">
			<header>
				<a href="/" aria-label="Home" class="inline-flex items-center gap-2">
					<img src="/image/hang/0.svg" alt="hang" class="w-24" />
					<img src="/image/live/0.svg" alt="live" class="w-10" />
				</a>
			</header>
			<div class="mx-auto my-auto grid w-full max-w-5xl items-center gap-7 py-6 md:grid-cols-[1.6fr_1fr] md:gap-12">
				<section aria-label="Device preview" class="relative min-w-0">
					<div class="preview-picture">
						<Show when={live()} fallback={<img src={Settings.account.avatar.peek()} alt="Your avatar" />}>
							{video}
						</Show>
						<span class="absolute left-3 top-3 flex items-center gap-1 rounded-full bg-black/60 px-3 py-1 text-xs">
							<span class="icon-[mdi--lock-outline]" /> Only you
						</span>
					</div>
					<fieldset class="preview-devices" disabled={props.pending}>
						<Microphone local={local} preview />
						<Camera local={local} preview />
					</fieldset>
					<Show when={mic()}>
						<meter class="absolute left-1/4 mt-2 w-1/2" aria-label="Microphone level" min="0" max="1" value={level()} />
					</Show>
				</section>
				<form
					class="flex min-w-0 flex-col gap-5"
					onSubmit={(event) => {
						event.preventDefault();
						join(false);
					}}
				>
					<h1 class="text-3xl font-semibold tracking-tight md:text-4xl">
						Join <span class="wrap-anywhere">@{props.room}</span>
					</h1>
					<label class="flex flex-col gap-2 text-sm font-medium">
						Display name
						<input
							type="text"
							disabled={props.pending}
							autocomplete="nickname"
							placeholder="Guest"
							value={name()}
							onInput={(e) => setName(e.currentTarget.value)}
							class="rounded-xl border px-4 py-3 text-base"
						/>
					</label>
					<Show when={props.error}>
						<span role="alert" class="wrap-anywhere text-red-300">
							Couldn't join this hang. {props.error}
						</span>
					</Show>
					<div class="flex flex-col gap-2">
						<button type="submit" disabled={props.pending} class="join-button">
							{props.pending ? "Connecting…" : props.error ? "Retry" : camera() || mic() ? "Join room" : "Join muted"}
							<span class="icon-[mdi--arrow-right]" />
						</button>
						<Show when={!props.pending && (camera() || mic())}>
							<button type="button" class="cursor-pointer rounded-xl py-2 hover:bg-white/10" onClick={() => join(true)}>
								Join muted
							</button>
						</Show>
					</div>
					<span class="text-xs text-white/60">
						Anyone with this room link can join or watch without appearing in the call.
					</span>
				</form>
			</div>
		</main>
	);
}
