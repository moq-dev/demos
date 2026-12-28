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
import { Bounds } from "./room/geometry";
import { Local } from "./room/local";
import { solid } from "./util/solid";
import { wakes } from "./util/wake";

import "@moq/watch/support/element";
import "@moq/publish/support/element";
import Settings from "./settings";

// One set of local devices per room, shared by its private preview and the call.
export function Sup(props: { canvas: Canvas; room: string }): JSX.Element {
	if (!props.canvas.supported) return <WebGLUnsupported />;

	// Renewed tokens reach the live session over AUTH on moq-lite 07, and otherwise the next dial.
	const tokens = new Signal<readonly string[]>([]);
	const connection = new Moq.Connection({ enabled: true, tokens });
	onCleanup(() => connection.close());

	const local = new Local({ connection });
	onCleanup(() => local.close());

	// A room switch, failed grant or refused redirect releases the devices. A normal redial keeps them.
	const stopCapture = () => {
		local.core.camera.enabled.set(false);
		local.core.microphone.enabled.set(false);
		local.core.screen.enabled.set(false);
	};
	onCleanup(stopCapture);

	const join = new Join({ connection, tokens, identity: local.identity, wake: wakes() });
	const [attempt, setAttempt] = createSignal(0);

	// A retry abandons any request still in flight.
	createEffect(
		() => ({ room: props.room, attempt: attempt() }),
		({ room, attempt }) => {
			if (!attempt) return;
			const abort = new AbortController();
			// Every renewal names the same identity, as this tab's secret derives it.
			join.start(() => Api.join(room, abort.signal), abort.signal);
			return () => abort.abort();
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
	local: Local;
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
	onSettled(() => {
		const observer = new ResizeObserver(() => {
			const rect = stage.getBoundingClientRect();
			const top = props.canvas.relative(rect.left, rect.top);
			const bottom = props.canvas.relative(rect.right, toolbar.getBoundingClientRect().top);
			room.space.area.set(new Bounds(top, bottom.sub(top)));
		});
		observer.observe(stage);
		observer.observe(toolbar);
		return () => observer.disconnect();
	});

	const names = solid(room.names);

	const audioEnabled = solid(Settings.audio.enabled);
	const suspended = solid(room.suspended);
	const resume = () => {
		// Start every context in the same user gesture, even if one resume stays pending.
		for (const context of suspended()) {
			void context.resume().catch((error) => console.warn("Could not resume remote audio", error));
		}
	};

	return (
		<AppLayout connection={room.connection} retry={props.retry}>
			<moq-watch-support class="relative z-[890] self-center rounded-xl bg-black/90" prop:show="error" />
			<moq-publish-support class="relative z-[890] self-center rounded-xl bg-black/90" prop:show="error" />
			<Show when={audioEnabled() && suspended().size > 0}>
				<button
					type="button"
					class="relative z-[890] flex items-center gap-2 self-center rounded-full border border-white/30 bg-black/80 px-4 py-2 text-sm font-semibold text-white shadow-lg backdrop-blur-sm cursor-pointer hover:bg-gray-800"
					onClick={resume}
				>
					<span class="icon-[mdi--volume-high] text-lg text-link-hue" />
					Tap to enable sound
				</button>
			</Show>
			{/* The canvas draws the peers, so list them for screen readers. WebKit drops a list's role without a marker. */}
			<ul class="sr-only list-disc" aria-label="Others in this hang">
				{/* Keyed by identity, so a rename updates its entry in place. */}
				<For each={[...names().keys()]}>{(identity) => <li>{names().get(identity)}</li>}</For>
			</ul>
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
				local={props.local}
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
