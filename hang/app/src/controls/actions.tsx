import type { JSX } from "@solidjs/web";
import { createSignal, onSettled, Show } from "solid-js";
import type { Room } from "../room";
import type { Canvas } from "../room/canvas";
import Settings, { Modal } from "../settings";
import * as Speaker from "../speaker";
import { onClickOutside, solid } from "../util/solid";
import { popoverKeys } from "./keys";

export function Volume(props: { room?: Room }): JSX.Element {
	const toggle = () => {
		const next = !Settings.audio.enabled.peek();
		Settings.audio.enabled.set(next);
		if (next) props.room?.resumeAudio();
	};

	const enabled = solid(Settings.audio.enabled);
	const volume = solid(Settings.audio.volume);

	return (
		<fieldset class="group flex justify-center pointer-events-auto sm:relative" aria-label="Volume controls">
			<button
				type="button"
				onClick={toggle}
				role="switch"
				aria-checked={`${enabled()}`}
				aria-label="Toggle mute"
				title={enabled() ? "Disable audio" : "Enable audio"}
				class={[
					"hover:bg-gray-700 transition-all cursor-pointer p-2 bg-black/60 rounded",
					{ "text-red-500": !enabled() },
				]}
			>
				<span class={!enabled() ? "icon-[mdi--volume-mute]" : "icon-[mdi--volume-high]"} />
			</button>
			{/* Use :hover even for touch browsers that emulate it on tap without focusing the button.
			Reveal immediately on focus so Tab can reach the slider before the next frame.
			On a narrow screen it hangs off the whole toolbar like the menus, clear of the chat in between. */}
			<input
				type="range"
				min={Speaker.VOLUME_RANGE.min}
				step={Speaker.VOLUME_RANGE.step}
				max={Speaker.VOLUME_RANGE.max}
				value={enabled() ? volume() : 0}
				onInput={(e) => {
					const value = Number(e.currentTarget.value);
					Settings.audio.setVolume(value);
					if (value > Speaker.VOLUME_RANGE.min) props.room?.resumeAudio();
				}}
				class="absolute bottom-full z-50 cursor-pointer bg-black/75 rounded py-1 px-2 outline-offset-2 focus-visible:outline-2 focus-visible:outline-white invisible opacity-0 transition-[opacity,visibility] duration-300 group-[:hover]:visible group-[:hover]:opacity-100 group-focus-within:visible group-focus-within:opacity-100 group-focus-within:transition-none"
				aria-label="Output Volume"
				style={{
					"writing-mode": "vertical-rl",
					direction: "rtl",
				}}
			/>
		</fieldset>
	);
}

// Toggles the MoQ telemetry overlay: live tracks, renditions, simulcast switches, and the connection's PROBE.
export function Inspect(props: { canvas: Canvas }): JSX.Element {
	const enabled = solid(Settings.debug.tracks);
	const viewport = solid(props.canvas.viewport);
	return (
		<button
			type="button"
			role="switch"
			aria-checked={`${enabled()}`}
			aria-label="Inspect MoQ"
			title={enabled() ? "Hide MoQ telemetry" : "Show live MoQ tracks and simulcast switches"}
			onClick={() => Settings.debug.tracks.update((prev) => !prev)}
			class={[
				"flex items-center gap-2 border hover:bg-gray-700 transition-all cursor-pointer p-2 pointer-events-auto bg-black/60 rounded text-base",
				{
					"border-link-hue text-link-hue": enabled(),
					"border-white/30": !enabled(),
				},
			]}
		>
			<span class="icon-[mdi--magnify-scan] text-xl" />
			{/* Apply the mobile breakpoint to the width between the safe-area insets. */}
			<span class={viewport().x < 1024 ? "sr-only" : undefined}>Inspect MoQ</span>
		</button>
	);
}

export function Advanced(props: { watching?: boolean }): JSX.Element {
	const [showSettings, setShowSettings] = createSignal(false);
	const [button, setButton] = createSignal<HTMLButtonElement | undefined>(undefined);
	const [modal, setModal] = createSignal<HTMLDivElement | undefined>(undefined);
	const keydown = popoverKeys(showSettings, setShowSettings, button);

	// Reposition on show
	const toggle = () => {
		setShowSettings((prev) => !prev);
	};

	// Hide if clicked outside
	onClickOutside(
		() => [button(), modal()],
		() => setShowSettings(false),
	);

	return (
		<>
			<button
				type="button"
				onClick={toggle}
				onKeyDown={keydown}
				ref={setButton}
				aria-label="Settings"
				title="Settings"
				aria-expanded={`${showSettings()}`}
				aria-haspopup="dialog"
				class="hover:bg-gray-700 transition-all cursor-pointer p-2 pointer-events-auto bg-black/60 rounded"
			>
				<span class="icon-[mdi--cog]" />
			</button>

			<Show when={showSettings()}>
				<div
					ref={setModal}
					class="fixed z-[999] right-[calc(1rem+env(safe-area-inset-right))] bottom-[calc(4rem+env(safe-area-inset-bottom))] max-h-[calc(100dvh-4rem-env(safe-area-inset-top)-env(safe-area-inset-bottom))] overflow-y-auto pointer-events-auto"
				>
					<div
						role="dialog"
						aria-label="Advanced settings"
						onKeyDown={keydown}
						class="bg-black/90 backdrop-blur-xl rounded-xl border border-white/20 shadow-2xl p-5"
					>
						<Modal watching={props.watching} />
					</div>
				</div>
			</Show>
		</>
	);
}

/** Toggle fullscreen on browsers that can show the whole room, including controls. */
export function Fullscreen(props: { canvas: Canvas }): JSX.Element {
	if (!props.canvas.fullscreenEnabled) return null;
	const toggle = () => props.canvas.toggleFullscreen();

	const [isFullscreen, setIsFullscreen] = createSignal(false);

	onSettled(() => {
		const checkFullscreen = () => {
			setIsFullscreen(!!document.fullscreenElement);
		};
		checkFullscreen();
		document.addEventListener("fullscreenchange", checkFullscreen);
		return () => document.removeEventListener("fullscreenchange", checkFullscreen);
	});

	return (
		<button
			type="button"
			onClick={toggle}
			aria-label="Toggle fullscreen"
			title={isFullscreen() ? "Exit fullscreen" : "Enter fullscreen"}
			class="hover:bg-gray-700 transition-all cursor-pointer p-2 pointer-events-auto bg-black/60 rounded"
		>
			<span class="icon-[mdi--fullscreen]" />
		</button>
	);
}
