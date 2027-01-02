import * as Moq from "@moq/net";
import { Signal } from "@moq/signals";
import type { JSX } from "@solidjs/web";
import { createEffect, createSignal, For, onCleanup, onSettled, Show } from "solid-js";
import * as Api from "./api";
import { DemoStream } from "./components/demo";
import { Controls } from "./controls";
import { Join } from "./join";
import AppLayout from "./layout/app";
import { Banner } from "./layout/banner";
import WebLayout from "./layout/web";
import { Prejoin } from "./prejoin";
import { Room } from "./room";
import type { Canvas } from "./room/canvas";
import { NetworkDebug } from "./room/debug";
import { Local } from "./room/local";
import { solid } from "./util/solid";
import { wakes } from "./util/wake";

import "@moq/watch/support/element";
import "@moq/publish/support/element";
import Settings from "./settings";

// One set of local devices per room, shared by its private preview and the call.
export function Sup(props: { canvas: Canvas; room: string; watch?: boolean }): JSX.Element {
	if (!props.canvas.supported) return <WebGLUnsupported />;

	// Renewed tokens reach the live session over AUTH on moq-lite 07, and otherwise the next dial.
	const tokens = new Signal<readonly string[]>([]);
	const connection = new Moq.Connection({ enabled: true, tokens });
	onCleanup(() => connection.close());

	const identity = new Signal<Moq.Path.Valid | undefined>(undefined);
	const local = props.watch ? undefined : new Local({ connection, identity });
	onCleanup(() => local?.close());

	// A room switch, failed grant or refused redirect releases the devices. A normal redial keeps them.
	const stopCapture = () => {
		if (!local) return;
		local.core.camera.enabled.set(false);
		local.core.microphone.enabled.set(false);
		local.core.screen.enabled.set(false);
	};
	onCleanup(stopCapture);

	const join = new Join({ connection, tokens, identity, wake: wakes() });
	const [attempt, setAttempt] = createSignal(local ? 0 : 1);

	// A retry abandons any request still in flight.
	createEffect(
		() => ({ room: props.room, attempt: attempt() }),
		({ room, attempt }) => {
			if (!attempt) return;
			const sign = local ? Api.join : Api.watch;
			join.start((signal) => sign(room, signal));
			return () => join.close();
		},
	);
	const rejoin = () => {
		stopCapture();
		setAttempt((n) => n + 1);
	};

	const state = solid(join.state);
	createEffect(state, ({ kind }) => {
		if (kind === "failed") stopCapture();
	});
	const error = () => {
		const current = state();
		return current.kind === "failed" ? current.error.message || "the connection failed" : undefined;
	};

	return (
		<Show
			when={state().kind === "granted"}
			fallback={
				local ? (
					<Prejoin
						room={props.room}
						local={local}
						error={error()}
						pending={attempt() > 0 && state().kind === "pending"}
						join={(muted) => {
							if (muted) stopCapture();
							setAttempt((n) => n + 1);
						}}
					/>
				) : (
					<WebLayout>
						<Show when={error()} fallback={<p>Connecting…</p>}>
							{(reason) => (
								<div class="flex flex-col items-center gap-4">
									<Banner action="Retry" onAction={rejoin}>
										Can't watch <span class="wrap-anywhere">@{props.room}</span>. {reason()}
									</Banner>
									<a
										href={`/@${encodeURIComponent(props.room)}`}
										class="rounded-full bg-white px-4 py-2.5 text-sm font-semibold text-black! no-underline hover:bg-green-200"
									>
										Join call
									</a>
								</div>
							)}
						</Show>
					</WebLayout>
				)
			}
		>
			<App
				connection={connection}
				retry={() => join.retry(rejoin)}
				canvas={props.canvas}
				room={props.room}
				local={local}
			/>
		</Show>
	);
}

function WebGLUnsupported(): JSX.Element {
	return (
		<WebLayout>
			<h1 class="text-2xl font-bold mb-4">WebGL2 is required</h1>
			<p class="mb-4">This room needs WebGL2 to render video, but it is unavailable in your browser.</p>
			<p>Use a browser with WebGL2 enabled and reload the page.</p>
		</WebLayout>
	);
}

function App(props: {
	connection: Moq.Connection;
	retry: () => void;
	canvas: Canvas;
	room: string;
	local?: Local;
}): JSX.Element {
	const room = new Room({
		canvas: props.canvas,
		local: props.local,
		connection: props.connection,
	});
	onCleanup(() => room.close());

	// Let the header and alerts wrap on narrow screens without covering Retry with the diagnostics panel.
	const diagnostics = (<div class="relative" />) as HTMLDivElement;
	const network = new NetworkDebug(room.connection, diagnostics);
	onCleanup(() => network.close());

	// A swipe or pinch on the room background must not reach the browser, where pull-to-refresh or page zoom
	// would drop or disrupt the call.
	const element = props.canvas.element;
	element.classList.add("touch-none");
	onCleanup(() => element.classList.remove("touch-none"));

	// Measure the space left by the wrapping header, demo prompt and toolbar, including phone safe areas.
	const stage = (<div class="flex-1 pointer-events-none" />) as HTMLElement;
	let toolbar: HTMLDivElement;
	onSettled(() => room.space.measure(stage, toolbar));

	const names = solid(room.names);
	const alone = solid(room.demo.alone);
	const demo = solid(room.demo.enabled);

	const audioEnabled = solid(Settings.audio.enabled);
	const suspended = solid(room.suspended);
	const blocked = () => audioEnabled() && suspended().size > 0;

	return (
		<AppLayout watching={!props.local} connection={room.connection} retry={props.retry}>
			<moq-watch-support class="relative z-[890] self-center rounded-xl bg-black/90" prop:show="error" />
			{props.local && (
				<moq-publish-support class="relative z-[890] self-center rounded-xl bg-black/90" prop:show="error" />
			)}
			{/* Mounted even while empty, since a screen reader only announces changes to a region it already knows. */}
			<div role="status" class={blocked() ? "relative z-[890] self-center" : "sr-only"}>
				<Show when={blocked()}>
					<button
						type="button"
						class="flex items-center gap-2 rounded-full border border-white/30 bg-black/80 px-4 py-2 text-sm font-semibold text-white shadow-lg cursor-pointer hover:bg-gray-800"
						onClick={() => room.resumeAudio()}
					>
						<span class="icon-[mdi--volume-high] text-lg text-link-hue" />
						Tap to enable sound
					</button>
				</Show>
			</div>
			{/* The canvas draws the peers, so list them for screen readers. WebKit drops a list's role without a marker. */}
			<ul class="sr-only list-disc" aria-label="Others in this hang">
				{/* Keyed by identity, so a rename updates its entry in place. */}
				<For each={[...names().keys()]}>{(identity) => <li>{names().get(identity)}</li>}</For>
			</ul>
			<Show when={!props.local && alone() && !demo()}>
				<div class="relative my-4 self-center rounded-xl bg-black/80 px-5 py-3 text-center">
					<p class="font-semibold text-white">Waiting for someone to join</p>
					<p class="text-sm text-gray-300">You won’t appear in the call while watching.</p>
				</div>
			</Show>
			<DemoStream demo={room.demo} />
			<CanvasBanner outage={props.canvas.outage} />
			{diagnostics}
			{stage}
			<Controls
				toolbar={(element) => {
					toolbar = element;
				}}
				name={props.room}
				room={room}
				canvas={props.canvas}
			/>
		</AppLayout>
	);
}

// Explains a blank room while the browser has the canvas's WebGL2 context lost, which it may never give back.
function CanvasBanner(props: { outage: Canvas["outage"] }): JSX.Element {
	const outage = solid(props.outage);
	return (
		<Show when={outage()}>
			{(outage) => (
				<Banner action="Reload" onAction={() => location.reload()}>
					{outage() === "lost" ? "Graphics context lost — restoring…" : "Couldn't restore the graphics context"}
				</Banner>
			)}
		</Show>
	);
}
