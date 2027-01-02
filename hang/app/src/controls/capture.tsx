import * as Clock from "@moq/clock";
import type { Source } from "@moq/publish";
import { Computed, Effect, Signal } from "@moq/signals";
import type { JSX } from "@solidjs/web";
import {
	type Accessor,
	createEffect,
	createMemo,
	createSignal,
	createUniqueId,
	Match,
	onCleanup,
	Show,
	Switch,
} from "solid-js";
import type { Local } from "../room/local";
import Settings from "../settings";
import { onClickOutside, solid } from "../util/solid";
import { popoverKeys } from "./keys";

type Kind = "Microphone" | "Camera";

// Briefly announces a device being plugged in or removed, returning the message or an empty string.
function deviceToast(available: () => MediaDeviceInfo[] | undefined, kind: Kind): Accessor<string> {
	const [message, setMessage] = createSignal("");
	let pending: Effect | undefined;
	onCleanup(() => pending?.close());

	createEffect(
		() => available()?.length,
		(count, previous) => {
			// Permission discovery supplies the first list. A known empty list can gain a device.
			if (count === undefined || previous === undefined || count === previous) return;
			setMessage(count > previous ? `New ${kind.toLowerCase()} detected` : `${kind} disconnected`);
			pending?.close();
			pending = new Effect();
			pending.timer(() => setMessage(""), Clock.Duration.secs(5));
		},
	);

	return message;
}

// The browser's refusal carries no error of its own once the source classifies it.
const REFUSED = new Error("Permission was refused.");

// Shown while a live capture is muted from outside the page, which only the person can undo.
const MUTED: Record<Kind, string> = {
	Microphone: "Mic muted by device or OS",
	Camera: "Camera blocked by shutter or OS",
};

/** Why a capture failed, a refused permission included, or undefined while it has not. */
export function failure(state: Source.State): Error | undefined {
	if (state.kind !== "ended") return undefined;
	switch (state.reason) {
		case "error":
			return state.error;
		case "dismissed":
			return REFUSED;
		case "stopped":
			return undefined;
	}
}

// Allow the toolbar to wrap whole controls, keeping each notice above its own buttons.
const CAPTURE = "grid grid-cols-[auto_1fr] items-start justify-items-start pointer-events-auto sm:relative";
const NOTICE = "mb-1 w-24 sm:w-32 break-words rounded border border-white/30 bg-black/90 p-2 shadow-lg";

function CaptureStatus(props: {
	kind: Kind | "Screen share";
	pending?: boolean;
	problem?: string;
	retry?: () => void;
	toast?: string;
	children?: JSX.Element;
}): JSX.Element {
	const status = createUniqueId();
	const retry = () => (props.problem ? props.retry : undefined);
	return (
		<div class="col-span-2 flex flex-col items-start text-xs leading-snug text-white">
			<span role="status" class={props.toast ? NOTICE : undefined}>
				{props.toast}
			</span>
			<span id={status} role="status" class={props.problem ? NOTICE : "sr-only"}>
				{props.problem ?? (props.pending ? `Starting ${props.kind.toLowerCase()}…` : "")}
			</span>
			<Show when={retry()}>
				{(retry) => (
					<button
						type="button"
						onClick={() => retry()()}
						class="mb-1 rounded bg-black/90 px-2 py-1 text-red-300 underline cursor-pointer"
						aria-label={`Retry ${props.kind.toLowerCase()}`}
						aria-describedby={status}
					>
						Retry
					</button>
				)}
			</Show>
			{props.children}
		</div>
	);
}

// Why a capture failed and what the person can do next.
function explain(kind: Kind, error: Error): string {
	if (error === REFUSED) return `${kind} permission was refused. Allow it in your browser's site settings.`;
	switch (error.name) {
		case "NotReadableError":
		case "AbortError":
			return `${kind} is busy or was disconnected. Close other apps using it.`;
		case "NotFoundError":
		case "OverconstrainedError":
			return `${kind} not found. Check that it is connected.`;
		default:
			return `${kind} could not start. ${error.message}`;
	}
}

// Fallback settle window while `@moq/publish` withholds `audio.root` before the first running `AudioContext`.
const SETTLE = Clock.Duration.secs(1);

/** Whether a captured microphone sends silence until the page receives a user activation. */
function suspended(local: Local): Accessor<boolean> {
	const silent = new Signal(false);
	const signals = new Effect();
	signals.run((effect) => {
		if (!effect.get(local.microphone.out.source)) return;
		let started = false;
		// Retain the observed AudioContext across root withdrawal for the lifetime of this capture source:
		// `@moq/publish` clears `audio.root` as soon as the context leaves `"running"`, so keeping the
		// context here lets `"statechange"` report suspension immediately without waiting on SETTLE.
		const context = new Signal<AudioContext | undefined>(undefined);
		effect.cleanup(() => silent.set(false));

		effect.run((effect) => {
			const root = effect.get(local.camera.audio.root);
			if (root) {
				started = true;
				if (typeof AudioContext !== "undefined" && root.context instanceof AudioContext) {
					context.set(root.context);
				}
				return;
			}
			if (effect.get(context)) return;
			effect.timer(() => {
				if (started || !navigator.userActivation?.hasBeenActive) silent.set(true);
			}, SETTLE);
			effect.cleanup(() => silent.set(false));
		});

		effect.run((effect) => {
			const ctx = effect.get(context);
			if (!ctx) return;
			const update = () => {
				if (ctx.state === "closed") {
					context.set(undefined);
					silent.set(false);
					return;
				}
				silent.set(ctx.state !== "running");
			};
			effect.event(ctx, "statechange", update);
			effect.cleanup(() => silent.set(false));
			update();
		});
	});
	onCleanup(() => signals.close());
	return solid(silent);
}

// A toggle for one capture device and a menu to pick which, which retries a failed capture.
function Device(props: {
	preview?: boolean;
	kind: Kind;
	source: Source.Microphone | Source.Camera;
	enabled: Signal<boolean>;
	/** The saved choice of device. */
	setting: Signal<string | undefined>;
	icons: { live: string; off: string; failed: string };
	/** Whether the capture is on its way out, which outlines the toggle; its source being live by default. */
	active?: boolean;
	/** Whether the capture sends nothing, which reddens the toggle. */
	silent?: boolean;
	/** Whether the OS or hardware mutes the capture, which turns the toggle amber and says so while live. */
	muted: boolean;
	/** Whether the microphone is waiting for user activation. */
	suspended?: Accessor<boolean>;
	/** Whether to offer the menu, given the number of devices known. */
	menu: (devices: number) => boolean;
	/** Shown above the toggle while no device is connected. */
	missing: string;
	/** Drawn behind the toggle's icon. */
	meter?: JSX.Element;
	/** Drawn in the menu, above the devices. */
	extra?: JSX.Element;
}): JSX.Element {
	const { kind, source, setting } = props;
	const name = kind.toLowerCase();
	const failed = new Computed((effect) => failure(effect.get(source.out.state)));
	onCleanup(() => failed.close());

	const media = solid<unknown>(source.out.source);
	const enabled = solid(props.enabled);
	const error = solid(failed);
	const available = solid(source.device.out.available);
	// A refusal can empty the device list, so it comes first. Otherwise a known-empty list explains a capture failure
	// better than Retry.
	const state = createMemo(() =>
		!enabled()
			? "off"
			: media()
				? props.suspended?.()
					? "suspended"
					: "live"
				: error() === REFUSED
					? "failed"
					: available()?.length === 0
						? "unavailable"
						: error()
							? "failed"
							: "pending",
	);
	const muted = () => !!media() && enabled() && props.muted;
	const requested = solid(source.device.out.requested);
	const active = solid(source.device.out.active);
	const outlined = () => props.active ?? !!media();
	const toast = deviceToast(available, kind);
	const problem = () => {
		if (state() === "unavailable") return props.missing;
		const failure = state() === "failed" && error();
		return failure ? explain(kind, failure) : undefined;
	};

	const [showMenu, setShowMenu] = createSignal(false);
	// Disabling closes the menu instead of leaving it to reopen on the next enable.
	createEffect(enabled, (enabled) => {
		if (!enabled) setShowMenu(false);
	});

	let menuRef: HTMLDivElement | undefined;
	let buttonRef: HTMLButtonElement | undefined;
	const keydown = popoverKeys(showMenu, setShowMenu, () => buttonRef);
	onClickOutside(
		() => [menuRef, buttonRef],
		() => setShowMenu(false),
	);

	const select = (deviceId: string) => {
		const current = source.device.out.requested.peek() ?? source.device.out.active.peek();
		if (enabled() && deviceId === current) {
			// Selecting the current device again disables even a pending capture.
			props.enabled.set(false);
			setting.set(undefined);
		} else {
			// Prefer the device now, not once the saved setting reaches it, so capture never opens another first.
			setting.set(deviceId);
			source.device.preferred.set(deviceId);
			props.enabled.set(true);
		}
	};

	return (
		// On a narrow screen the popups hang off the whole toolbar, so they fit however far right this sits.
		<div class={CAPTURE}>
			<CaptureStatus
				kind={kind}
				pending={state() === "pending"}
				problem={problem()}
				retry={state() === "failed" ? () => source.retry() : undefined}
				toast={toast()}
			>
				<span role="status" class={muted() ? `${NOTICE} text-amber-400` : undefined}>
					{muted() ? MUTED[kind] : ""}
				</span>
				<span role="status">
					<Show when={state() === "suspended"}>
						{/* Any press on the page resumes capture. */}
						<button type="button" class={`${NOTICE} text-left cursor-pointer`}>
							Tap to activate mic
						</button>
					</Show>
				</span>
			</CaptureStatus>
			<button
				type="button"
				onClick={() => props.enabled.update((prev) => !prev)}
				role="switch"
				aria-checked={`${enabled()}`}
				aria-busy={`${state() === "pending"}`}
				data-state={state()}
				data-muted={muted() ? "true" : undefined}
				aria-label={`Toggle ${name}`}
				title={state() === "unavailable" ? `No ${name} found` : enabled() ? `Disable ${name}` : `Enable ${name}`}
				class={[
					"relative border hover:bg-gray-700 transition-all cursor-pointer p-2 backdrop-blur-sm bg-transparent rounded",
					{
						"border-amber-400 text-amber-400": muted(),
						"border-white": !muted() && outlined(),
						"border-transparent": !muted() && !outlined(),
						"text-red-500": !muted() && props.silent,
					},
				]}
			>
				{props.meter}
				<span
					class={
						state() === "pending"
							? "icon-[mdi--loading] animate-spin"
							: state() === "failed"
								? props.icons.failed
								: state() === "live"
									? props.icons.live
									: props.icons.off
					}
				/>
				<Show when={props.preview}>
					<span class="relative text-sm">
						{kind === "Camera" ? "Camera" : "Mic"} {enabled() ? "on" : "off"}
					</span>
				</Show>
			</button>
			<Show when={props.menu(available()?.length ?? 0)}>
				<button
					ref={buttonRef}
					type="button"
					onClick={() => setShowMenu(!showMenu())}
					onKeyDown={keydown}
					aria-haspopup="dialog"
					class="text-xs hover:bg-white/10 transition-all cursor-pointer p-1 backdrop-blur-sm bg-transparent rounded mt-1"
					aria-label={`${kind} settings`}
					title={`${kind} settings`}
					aria-expanded={`${showMenu()}`}
				>
					<span class={showMenu() ? "icon-[mdi--chevron-up]" : "icon-[mdi--chevron-down]"} />
				</button>
			</Show>
			<Show when={showMenu()}>
				<div
					ref={menuRef}
					role="dialog"
					aria-label={`${kind} settings`}
					onKeyDown={keydown}
					class="absolute bottom-full mb-2 left-4 sm:left-0 w-80 max-w-[calc(100vw-2rem)] bg-black/90 backdrop-blur-xl rounded-xl border border-white/20 shadow-2xl p-5 z-50 flex flex-col gap-4"
				>
					<h3 class="text-white font-semibold mb-1 text-2xl underline decoration-link-hue underline-offset-2">
						{kind} Settings
					</h3>
					{props.extra}
					<div class="flex flex-col gap-1 w-full">
						<Switch>
							<Match when={available() === undefined}>
								<button
									type="button"
									onClick={() => source.device.requestPermission()}
									class="flex items-center justify-center gap-2 text-sm px-3 py-2.5 rounded-md bg-white/10 hover:bg-white/20 transition-colors cursor-pointer"
								>
									<span class="icon-[mdi--shield-check] text-base" />
									<span>Grant {kind} Permission</span>
								</button>
							</Match>
							<Match when={available()?.length === 0}>
								<div class="text-sm text-white/40 px-3 py-2">No devices found</div>
							</Match>
							<Match when={available()}>
								{(devices) => (
									<>
										{devices().map((dev: MediaDeviceInfo) => (
											<button
												type="button"
												onClick={() => select(dev.deviceId)}
												class={[
													"flex items-center gap-2 text-left text-sm px-3 py-2.5 rounded-md hover:bg-white/10 transition-colors cursor-pointer",
													{
														"bg-white/5": dev.deviceId === active(),
													},
												]}
											>
												<span
													class={[
														"text-base",
														{
															"icon-[mdi--check]": dev.deviceId === active(),
															"icon-[mdi--loading] animate-spin":
																state() === "pending" && dev.deviceId === requested() && dev.deviceId !== active(),
														},
													]}
													style={{
														color:
															dev.deviceId === active() || dev.deviceId === requested()
																? "hsl(var(--link-hue) 60% 60%)"
																: "transparent",
													}}
												/>
												<span>{dev.label || `${kind} ${dev.deviceId.slice(0, 8)}`}</span>
											</button>
										))}
									</>
								)}
							</Match>
						</Switch>
					</div>
				</div>
			</Show>
		</div>
	);
}

// The microphone toggle, with its level behind the icon, and a menu with its gain and device.
export function Microphone(props: { local: Local; preview?: boolean }): JSX.Element {
	const root = solid(props.local.camera.audio.root);
	const suspendedMic = suspended(props.local);
	const enabled = solid(props.local.core.microphone.enabled);
	const volume = solid(Settings.microphone.gain);
	const level = solid(props.local.camera.audio.level);
	const muted = solid(props.local.microphoneMuted);

	return (
		<Device
			kind="Microphone"
			preview={props.preview}
			source={props.local.microphone}
			enabled={props.local.core.microphone.enabled}
			setting={Settings.microphone.device}
			icons={{
				live: "icon-[mdi--microphone]",
				off: "icon-[mdi--microphone-off]",
				failed: "icon-[mdi--microphone-message]",
			}}
			active={!!root()}
			silent={!!root() && volume() === 0}
			muted={muted()}
			suspended={suspendedMic}
			menu={() => enabled()}
			missing="No microphone found. Connect one to be heard."
			meter={!props.preview && <Meter level={level()} />}
			extra={
				<>
					<div class="flex items-center gap-2">
						<span class="icon-[mdi--volume-low] text-white/80 text-sm" />
						<input
							type="range"
							min="0"
							step="0.01"
							max="2"
							value={volume()}
							onInput={(e) => Settings.microphone.gain.set(Number(e.currentTarget.value))}
							class="flex-1 min-w-0 cursor-pointer"
							aria-label="Microphone volume"
						/>
						<span class="icon-[mdi--volume-high] text-white/88 text-sm" />
						<span class="text-xs text-white/80 min-w-[2.5rem] text-right">{Math.round(volume() * 100)}%</span>
					</div>
					<div class="h-px bg-white/10" />
				</>
			}
		/>
	);
}

// The camera toggle and a menu with its device.
export function Camera(props: { local: Local; preview?: boolean }): JSX.Element {
	const muted = solid(props.local.cameraMuted);

	return (
		<Device
			kind="Camera"
			preview={props.preview}
			source={props.local.webcam}
			enabled={props.local.core.camera.enabled}
			setting={Settings.camera.device}
			icons={{
				live: "icon-[mdi--camera]",
				off: "icon-[mdi--camera-off]",
				failed: "icon-[mdi--camera-off-outline]",
			}}
			muted={muted()}
			// Offered while off too, so a camera can be picked before capture starts.
			menu={(devices) => devices > 1}
			missing="No camera found. Connect a webcam to turn on video."
		/>
	);
}

/** The screen-share toggle, with visible feedback when capture fails. */
export function Screen(props: { local: Local }): JSX.Element {
	const toggle = () => {
		props.local.core.screen.enabled.update((prev: boolean) => !prev);
	};
	const media = solid(props.local.screen.out.source);
	const share = solid(props.local.screen.out.state);
	const problem = () => {
		const state = share();
		return state.kind === "ended" && state.reason === "error"
			? `Screen share could not start. ${state.error.message}`
			: undefined;
	};

	// Check if getDisplayMedia is supported
	const supportsScreenShare = "mediaDevices" in navigator && "getDisplayMedia" in navigator.mediaDevices;

	return (
		<Show when={supportsScreenShare}>
			<div class={CAPTURE}>
				<CaptureStatus
					kind="Screen share"
					problem={problem()}
					retry={() => props.local.core.screen.enabled.set(true)}
				/>
				<button
					type="button"
					onClick={toggle}
					role="switch"
					aria-checked={`${!!media()}`}
					aria-label="Toggle screen sharing"
					title={media() ? "Disable screen sharing" : "Enable screen sharing"}
					class={[
						"relative border hover:bg-gray-700 transition-all cursor-pointer p-2 backdrop-blur-sm bg-transparent rounded",
						{
							"border-white": !!media(),
							"border-transparent": !media(),
						},
					]}
				>
					<span class={media() ? "icon-[mdi--monitor-screenshot]" : "icon-[mdi--monitor-off]"} />
				</button>
			</div>
		</Show>
	);
}

// Fills the button behind its icon up to `level` (0 to 1) with a static gradient and compositor-only transform/opacity.
function Meter(props: { level: number }): JSX.Element {
	const level = () => Math.min(1, Math.max(0, props.level));
	return (
		<div
			class="pointer-events-none absolute inset-0 origin-bottom rounded bg-[linear-gradient(to_top,hsl(180_80%_40%),hsl(300_80%_40%))]"
			style={{
				transform: `scaleY(${level()})`,
				opacity: level() ? `${0.3 + level() * 0.4}` : "0",
			}}
		/>
	);
}
