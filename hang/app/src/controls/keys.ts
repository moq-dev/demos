import type { Accessor } from "solid-js";

// A printable key can start a chat message unless a control needs it for keyboard navigation.
export function chatKey(event: KeyboardEvent) {
	return !event.ctrlKey && !event.altKey && !event.metaKey && event.key.length === 1 && event.key !== " ";
}

// While the popover is open, keep keys on its trigger and controls out of the room's chat shortcut.
export function popoverKeys(
	open: Accessor<boolean>,
	setOpen: (open: boolean) => void,
	trigger: Accessor<HTMLButtonElement | undefined>,
) {
	return (event: KeyboardEvent) => {
		if (!open()) return;
		event.stopPropagation();
		if (event.key === "Escape") {
			setOpen(false);
			trigger()?.focus();
		}
	};
}
