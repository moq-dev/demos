import * as Clock from "@moq/clock";
import type * as Moq from "@moq/net";
import { useLocation } from "@solidjs/router";
import type { JSX } from "@solidjs/web";
import { createSignal, onCleanup } from "solid-js";
import { Logo } from "./logo";
import { StatusBanner, StatusPill } from "./status";

// The layout inside a room, under its header.
export default function App(props: {
	watching: boolean;
	children: JSX.Element;
	connection: Moq.Connection;
	retry: () => void;
}) {
	return (
		<div class="px-4 pt-4 mx-auto w-full flex flex-col min-h-dvh">
			<Header watching={props.watching} connection={props.connection} />
			<StatusBanner connection={props.connection} retry={props.retry} />
			{props.children}
		</div>
	);
}

function Header(props: { watching: boolean; connection: Moq.Connection }) {
	return (
		<header class="relative z-[890] pointer-events-none [&_a]:pointer-events-auto [&_button]:pointer-events-auto flex flex-wrap items-center justify-between leading-none text-xl">
			<Logo connection={props.connection} />
			<StatusPill connection={props.connection} compact={props.watching} />
			<RoomNav watching={props.watching} />
		</header>
	);
}

/** Links and sharing controls for the current room. */
export function RoomNav(props: { watching?: boolean }) {
	const location = useLocation();
	const [notice, setNotice] = createSignal("");
	let timer: AbortController | undefined;
	onCleanup(() => timer?.abort());

	const share = async (watch: boolean) => {
		timer?.abort();
		timer = new AbortController();
		const { signal } = timer;
		const link = watch ? new URL(`${location.pathname}?watch`, window.location.origin).href : window.location.href;
		try {
			await navigator.clipboard.writeText(link);
			if (signal.aborted) return;
			setNotice(watch ? "Watch link copied. Viewers won’t appear in the call." : "Copied to clipboard");
		} catch (err) {
			if (signal.aborted) return;
			console.error("Failed to copy link", err);
			setNotice(watch ? "Couldn’t copy. Add ?watch to the room URL." : "Couldn't copy, copy the address bar instead");
		}
		await Clock.sleep(Clock.Duration.secs(3), { signal }).catch(() => {});
		if (!signal.aborted) setNotice("");
	};

	return (
		<nav class="relative ml-auto flex items-center gap-1 md:gap-3 md:p-3">
			{props.watching ? (
				<>
					<span
						role="status"
						aria-label="Watching without appearing in the call"
						class="flex items-center gap-1.5 rounded-full border border-link-hue bg-black/80 px-3 py-2 text-sm font-semibold text-link-hue"
					>
						<span class="icon-[mdi--eye-outline] text-lg" />
						Watching
					</span>
					<a
						href={location.pathname}
						class="rounded-full bg-white px-4 py-2.5 text-sm font-semibold text-black! text-shadow-none hover:bg-green-200"
					>
						Join call
					</a>
				</>
			) : (
				<a
					href={location.pathname}
					target="_blank"
					rel="noopener"
					title="Join again from a new tab, as another peer"
					class="flex items-center gap-2 p-2 text-white hover:text-link-hue hover:bg-gray-700 backdrop-blur-sm rounded-lg transition-all cursor-pointer text-base"
				>
					<span class="icon-[mdi--tab-plus] text-xl" />
					<span class="sr-only md:not-sr-only">Open 2nd tab</span>
				</a>
			)}
			<a
				href="/"
				aria-label="Leave room"
				title="Leave"
				class="p-2 text-white hover:text-red-500 hover:bg-gray-700 backdrop-blur-sm rounded-lg transition-all cursor-pointer"
			>
				<span class="icon-[mdi--exit-run]" />
			</a>
			{!props.watching && (
				<>
					<button
						type="button"
						onClick={() => share(false)}
						aria-label="Copy room link"
						title="Copy link"
						class="p-2 text-white hover:text-blue-400 hover:bg-gray-700 backdrop-blur-sm rounded-lg transition-all cursor-pointer"
					>
						<span class="icon-[mdi--share-variant]" />
					</button>
					<button
						type="button"
						aria-label="Copy watch link"
						title="Copy watch link — anyone with the link can watch without appearing in the call or choose to join"
						class="flex items-center gap-2 p-2 text-white hover:text-link-hue hover:bg-gray-700 backdrop-blur-sm rounded-lg transition-all cursor-pointer text-base"
						onClick={() => share(true)}
					>
						<span class="icon-[mdi--eye-outline] text-xl" />
						<span class="sr-only lg:not-sr-only">Copy watch link</span>
					</button>
				</>
			)}
			{/* Mounted even while empty, since a screen reader only announces changes to a region it already knows. */}
			<span
				role="status"
				class={
					notice()
						? "absolute top-full right-0 w-max max-w-[calc(100vw-2rem)] rounded-lg bg-black/90 text-sm leading-snug text-right px-3 py-2"
						: "sr-only"
				}
			>
				{notice()}
			</span>
		</nav>
	);
}
