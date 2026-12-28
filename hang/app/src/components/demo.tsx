import type { JSX } from "@solidjs/web";
import { Show } from "solid-js";
import type { Demo } from "../room/demo";
import { solid } from "../util/solid";

const PILL =
	"flex items-center gap-2 rounded-full border border-white/30 bg-black/80 px-4 py-2 text-sm font-semibold text-white shadow-lg backdrop-blur-sm cursor-pointer hover:bg-gray-800";

/** Lets someone alone in a room add a live demo tile, and remove it, which it offers once someone joins. */
export function DemoStream(props: { demo: Demo }): JSX.Element {
	const enabled = solid(props.demo.enabled);
	const alone = solid(props.demo.alone);
	const crowded = solid(props.demo.crowded);
	const problem = solid(props.demo.problem);
	const notice = () => (crowded() ? "Someone joined. Remove the demo stream?" : problem());

	return (
		<div class="relative z-[890] flex max-w-full flex-wrap items-center justify-center gap-2 self-center">
			{/* Mounted even while empty, since a screen reader only announces changes to a region it already knows. */}
			<span role="status" class={notice() ? "rounded-full bg-black/80 px-4 py-2 text-sm text-white" : "sr-only"}>
				{notice() ?? ""}
			</span>
			<Show when={!enabled() && alone()}>
				<button
					type="button"
					class={PILL}
					title="Play a public MoQ stream in a tile only you see"
					onClick={() => props.demo.enabled.set(true)}
				>
					<span class="icon-[mdi--movie-open-plus] text-lg text-link-hue" />
					Add demo stream
				</button>
			</Show>
			<Show when={enabled()}>
				<button
					type="button"
					class={PILL}
					title="Only you see this tile. In Spatial, drag to pan its sound or scroll to zoom."
					onClick={() => props.demo.enabled.set(false)}
				>
					<span class="icon-[mdi--close] text-lg text-link-hue" />
					Remove demo stream
				</button>
			</Show>
			<Show when={crowded()}>
				<button type="button" class={PILL} onClick={() => props.demo.crowded.set(false)}>
					Keep it
				</button>
			</Show>
		</div>
	);
}
