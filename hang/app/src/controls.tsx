import type { JSX } from "@solidjs/web";
import { StreamButton } from "./components/stream";
import { Advanced, Fullscreen, Inspect, Volume } from "./controls/actions";
import { Camera, Microphone, Screen } from "./controls/capture";
import { Chat } from "./controls/chat";
import { LayoutPicker } from "./controls/layout";
import type { Room } from "./room";
import type { Canvas } from "./room/canvas";
import type { Local } from "./room/local";

export { Fullscreen } from "./controls/actions";
export { Camera, failure, Microphone, Screen } from "./controls/capture";

// The room's toolbar for publishing, chat, and settings, which wraps onto rows on a narrow screen.
export function Controls(props: {
	name: string;
	room: Room;
	local: Local;
	canvas: Canvas;
	toolbar?: (element: HTMLDivElement) => void;
}): JSX.Element {
	return (
		// Above what floats over the tiles (`Broadcast.overlay`), which would cover an open menu.
		<div
			ref={props.toolbar}
			class="room-toolbar fixed bottom-0 inset-x-0 z-[901] p-2 pl-[calc(0.5rem+env(safe-area-inset-left))] pr-[calc(0.5rem+env(safe-area-inset-right))] sm:p-4 sm:pl-[calc(1rem+env(safe-area-inset-left))] sm:pr-[calc(1rem+env(safe-area-inset-right))] flex flex-wrap items-end justify-between gap-1 md:grid md:grid-cols-[1fr_auto_1fr] md:gap-4 text-shadow-lg text-xl leading-none pointer-events-none"
		>
			<div class="flex flex-wrap items-end sm:gap-1 md:gap-2 lg:gap-4">
				<Microphone local={props.local} />
				<Camera local={props.local} />
				<Screen local={props.local} />
			</div>

			<div class="order-first basis-full flex min-w-0 items-center justify-center gap-2 sm:order-none sm:basis-auto">
				<LayoutPicker />
				<Chat broadcast={props.local.camera} room={props.room} />
			</div>

			<div class="ml-auto flex flex-wrap items-end justify-end sm:gap-1 md:gap-2 lg:gap-4">
				<Inspect canvas={props.canvas} />
				<Volume />
				<StreamButton name={props.name} room={props.room} />
				<Advanced />
				<Fullscreen canvas={props.canvas} />
			</div>
		</div>
	);
}
