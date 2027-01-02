// moq.watch — play the broadcast named by the path, e.g. /demo/bbb.hang.
//
// Everything that isn't part of the broadcast's identity stays in the query:
//   ?relay=<url>          Relay server URL (default: the relay this site was built for)
//   ?jwt=<token>          Appended to the relay URL as ?jwt=<token>
import { Duration, sleep, type Wall } from "@moq/clock";
import { assets } from "@moq/watch";
import "@moq/watch/element";
import "@moq/watch/ui";

import * as Broadcast from "../../lib/broadcast";
import * as Message from "../../lib/message";
import * as Try from "../../lib/try";

const DEFAULT_RELAY = import.meta.env.PUBLIC_RELAY_URL ?? "https://cdn.kixel.ai";

// Load the worklets the build emits to /assets/ rather than blob: URLs.
assets("/assets/");

const broadcast = Broadcast.parse(location.pathname);
if (broadcast) {
	void mount(broadcast).catch((error) => {
		Message.failure(
			"Couldn’t load the broadcast",
			error,
			["Watch Big Buck Bunny", "/demo/bbb.hang"],
			["Publish on moq.pub", "https://moq.pub/"],
		);
	});
} else {
	usage();
}

async function mount(broadcast: Broadcast.Broadcast) {
	Message.loading("Loading broadcast…");
	const baseParams = new URLSearchParams(location.search);
	const api = import.meta.env.PUBLIC_API_URL;
	const controller = new AbortController();
	const cancel = () => controller.abort();
	window.addEventListener("pagehide", cancel, { once: true });

	const params = new URLSearchParams(baseParams);
	let minted: Try.TryWatch | undefined;
	try {
		if (Try.needsWatchToken(broadcast, baseParams)) {
			minted = await Try.retry(() => Try.watchToken(api, broadcast, controller.signal), {
				signal: controller.signal,
			});
			params.set("jwt", minted.watchToken);
		}
	} catch (error) {
		window.removeEventListener("pagehide", cancel);
		throw error;
	}

	const relay = Broadcast.relay(broadcast, params, DEFAULT_RELAY);
	if (!relay) {
		window.removeEventListener("pagehide", cancel);
		throw new Error("Invalid relay configuration.");
	}

	const watch = document.createElement("moq-watch");
	watch.setAttribute("url", relay.toString());
	watch.setAttribute("name", broadcast.name);
	watch.appendChild(document.createElement("canvas"));

	const ui = document.createElement("moq-watch-ui");
	ui.appendChild(watch);

	document.body.replaceChildren(ui);

	if (minted) {
		void renewLoop(watch, api, broadcast, baseParams, minted.expiresAt, controller.signal);
	} else {
		window.removeEventListener("pagehide", cancel);
	}
}

async function renewLoop(
	watch: HTMLElement,
	api: string,
	broadcast: Broadcast.Broadcast,
	baseParams: URLSearchParams,
	expiresAt: Wall,
	signal: AbortSignal,
): Promise<void> {
	let nextExpiry = expiresAt;
	while (!signal.aborted && watch.isConnected) {
		try {
			await sleep(Try.renewalDelay(nextExpiry), { signal, ref: false });
		} catch {
			return;
		}
		if (signal.aborted || !watch.isConnected) return;
		try {
			const fresh = await Try.retry(() => Try.watchToken(api, broadcast, signal), { signal });
			if (signal.aborted || !watch.isConnected) return;
			const nextParams = new URLSearchParams(baseParams);
			nextParams.set("jwt", fresh.watchToken);
			const nextRelay = Broadcast.relay(broadcast, nextParams, DEFAULT_RELAY);
			if (nextRelay) watch.setAttribute("url", nextRelay.toString());
			nextExpiry = fresh.expiresAt;
		} catch (error) {
			if (signal.aborted || !watch.isConnected) return;
			if (!Try.isRetryable(error)) {
				console.error("Failed to renew watch token:", error);
				return;
			}
			try {
				await sleep(Duration.secs(5), { signal, ref: false });
			} catch {
				return;
			}
		}
	}
}

// Nothing in the path to watch, so say what one looks like.
function usage() {
	document.body.innerHTML = `
		<div class="message">
			<div class="brand">
				<img class="logo" src="/logo.svg" alt="moq" />
				<img class="wordmark" src="/wordmark.svg" alt="watch" />
			</div>
			<p>Watch a <a href="https://moq.dev/">Media over QUIC</a> broadcast.</p>
			<p>Put the project and broadcast in the path:<br />
			<a href="/demo/bbb.hang"><code>/demo/bbb.hang</code></a></p>
			<p>Publish your own at <a href="https://moq.pub/">moq.pub</a>, then watch
			it back at the same path here.</p>
			<p>Optional:<br />
			<code>?relay=https://cdn.kixel.ai</code> &nbsp;
			<code>?jwt=&lt;token&gt;</code></p>
		</div>`;
}
