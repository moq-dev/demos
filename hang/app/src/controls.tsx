import type { JSX } from "@solidjs/web";
import { StreamButton } from "./components/stream";
import { Advanced, Fullscreen, Inspect, Volume } from "./controls/actions";
import { Camera, Microphone, Screen } from "./controls/capture";
import { Chat } from "./controls/chat";
import { LayoutPicker } from "./controls/layout";
import type { Room } from "./room";
import type { Canvas } from "./room/canvas";

export { Fullscreen } from "./controls/actions";
export { Camera, failure, Microphone, Screen } from "./controls/capture";

// The room's toolbar for publishing, chat, and settings, which wraps onto rows on a narrow screen.
export function Controls(props: {
	name: string;
	room: Room;
	canvas: Canvas;
	toolbar?: (element: HTMLDivElement) => void;
}): JSX.Element {
	const local = props.room.local;
	return (
		// Above what floats over the tiles (`Broadcast.overlay`), which would cover an open menu.
		<div
			ref={props.toolbar}
			class={[
				"room-toolbar fixed bottom-0 inset-x-0 z-[901] p-2 pl-[calc(0.5rem+env(safe-area-inset-left))] pr-[calc(0.5rem+env(safe-area-inset-right))] sm:p-4 sm:pl-[calc(1rem+env(safe-area-inset-left))] sm:pr-[calc(1rem+env(safe-area-inset-right))] flex flex-wrap items-end gap-1 md:gap-4 text-shadow-lg text-xl leading-none pointer-events-none",
				local ? "justify-between md:grid md:grid-cols-[1fr_auto_1fr]" : "justify-center",
			]}
		>
			{local && (
				<div class="flex flex-wrap items-end sm:gap-1 md:gap-2 lg:gap-4">
					<Microphone local={local} />
					<Camera local={local} />
					<Screen local={local} />
				</div>
			)}

			<div
				class={[
					"flex min-w-0 items-center justify-center gap-2",
					local && "order-first basis-full sm:order-none sm:basis-auto",
				]}
			>
				<LayoutPicker />
				{local && <Chat local={local} />}
			</div>

			<div class={["flex flex-wrap items-end justify-end sm:gap-1 md:gap-2 lg:gap-4", local && "ml-auto"]}>
				<Inspect canvas={props.canvas} />
				<Volume room={props.room} />
				{local && <StreamButton name={props.name} room={props.room} />}
				<Advanced watching={!local} />
				<Fullscreen canvas={props.canvas} />
			</div>
		</div>
	);
}
