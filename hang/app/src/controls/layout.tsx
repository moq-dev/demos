import { layout } from "../room/layout";
import Settings from "../settings";
import { solid } from "../util/solid";
import { chatKey } from "./keys";

export function LayoutPicker() {
	const mode = solid(Settings.layout);
	// A mouse selection should give typing back to chat. Keyboard users can keep navigating the list.
	let pointer = false;
	return (
		<label class="relative flex items-center gap-1.5 rounded-full border border-white/25 bg-black/75 px-3 py-2 text-sm font-medium text-white pointer-events-auto focus-within:outline-2 focus-within:outline-cyan-300">
			<span
				class={
					mode() === "spatial"
						? "icon-[mdi--orbit]"
						: mode() === "grid"
							? "icon-[mdi--view-grid-outline]"
							: "icon-[mdi--view-dashboard-outline]"
				}
			/>
			{mode() === "spatial" ? "Spatial" : mode() === "grid" ? "Grid" : "Speaker"}
			<span class="icon-[mdi--chevron-down]" />
			<select
				class="absolute inset-0 size-full cursor-pointer opacity-0"
				aria-label="Layout"
				value={mode()}
				onPointerDown={() => {
					pointer = true;
				}}
				onBlur={() => {
					pointer = false;
				}}
				onKeyDown={(event) => {
					// Dismissing the menu or picking the same option fires no change.
					if (!pointer || event.key === "Shift") return;
					if (event.key === "Escape" || chatKey(event)) event.currentTarget.blur();
					pointer = false;
				}}
				onChange={({ currentTarget }) => {
					Settings.layout.set(layout(currentTarget.value));
					if (pointer) currentTarget.blur();
				}}
			>
				<option value="spatial">Spatial</option>
				<option value="grid">Grid</option>
				<option value="speaker">Speaker / Screen</option>
			</select>
		</label>
	);
}
