import type { JSX } from "@solidjs/web";
import { createEffect, createSignal, onCleanup, onSettled } from "solid-js";
import type { Room } from "../room";
import type { HangLocalSource } from "../room/local";
import { chatKey } from "./keys";
import { CHAT_MAX_LENGTH, limitChat } from "../room/metadata";

export function Chat(props: { broadcast: HangLocalSource; room: Room }): JSX.Element {
	const [input, setInput] = createSignal<HTMLInputElement | undefined>(undefined);
	const [message, setMessage] = createSignal("");

	// Update typing status while composing
	createEffect(
		() => message().length > 0,
		(typing) => {
			props.room.local.core.typing.set(typing);
			props.broadcast.chat.typing.active.set(typing);
		},
	);

	const keydown = (e: KeyboardEvent) => {
		if (
			!chatKey(e) ||
			document.activeElement instanceof HTMLInputElement ||
			document.activeElement instanceof HTMLTextAreaElement ||
			document.activeElement instanceof HTMLSelectElement ||
			document.activeElement?.getAttribute("contenteditable") !== null
		)
			return;

		if (message().length !== 0) return;
		input()?.focus();

		// NOTE: The event will now be handled by the input field.
	};

	onSettled(() => {
		window.addEventListener("keydown", keydown);
		return () => window.removeEventListener("keydown", keydown);
	});

	// The draft goes with the input, so stop showing it as being typed.
	onCleanup(() => {
		props.room.local.core.typing.set(false);
		props.broadcast.chat.typing.active.set(false);
	});

	const submit = (e: SubmitEvent) => {
		e.preventDefault();

		const m = limitChat(message());
		if (!m) return;

		// Force it, so sending the same message twice replays it and restarts its expiry.
		props.broadcast.chat.message.latest.set(m, true);
		props.room.local.core.chatting.set(true);

		setMessage("");
	};

	return (
		<div class="min-w-0 w-48 pointer-events-auto">
			<form id="chat" onSubmit={submit}>
				<input
					type="text"
					autocomplete="off"
					placeholder="chat"
					maxlength={CHAT_MAX_LENGTH}
					ref={setInput}
					value={message()}
					onInput={(e) => setMessage(e.currentTarget.value)}
					aria-label="Chat message"
					tabindex={0}
					class="w-full pointer-events-auto backdrop-blur-sm bg-transparent rounded py-2 px-2 outline-offset-2 focus-visible:outline-2 focus-visible:outline-white text-center placeholder:text-center"
				/>
			</form>
		</div>
	);
}
