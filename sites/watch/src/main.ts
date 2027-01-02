// moq.watch — play the broadcast named by the path, e.g. /demo/bbb.hang.
//
// Everything that isn't part of the broadcast's identity stays in the query:
//   ?relay=<url>          Relay server URL (default: the relay this site was built for)
//   ?jwt=<token>          Appended to the relay URL as ?jwt=<token>
import { Duration, sleep, type Wall } from "@moq/clock";
import * as Watch from "@moq/watch";
import "@moq/watch/element";
import "@moq/watch/ui";

import * as Broadcast from "../../lib/broadcast";
import * as Message from "../../lib/message";
import * as Try from "../../lib/try";

const DEFAULT_RELAY = import.meta.env.PUBLIC_RELAY_URL ?? "https://cdn.kixel.ai";

// Load the worklets the build emits to /assets/ rather than blob: URLs.
Watch.assets("/assets/");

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
	const relay = Broadcast.relay(broadcast, baseParams, DEFAULT_RELAY);
	if (!relay) throw new Error("Invalid relay configuration.");

	const api = import.meta.env.PUBLIC_API_URL;
	const needsTry = Try.needsWatchToken(broadcast, baseParams);
	let minted: Try.TryWatch | undefined;
	if (needsTry) {
		minted = await Try.withPageLifecycle((signal) => Try.watchToken(api, broadcast, signal));
		if (!minted) return;
	}

	const watch = document.createElement("moq-watch") as HTMLElement & { connection?: Watch.Net.Connection };
	watch.setAttribute("name", broadcast.name);
	watch.appendChild(document.createElement("canvas"));

	let connection: Watch.Net.Connection | undefined;
	let tokens: Watch.Signals.Signal<readonly string[]> | undefined;
	if (minted) {
		// Lend a Connection with a JWT-free URL and reactive tokens so renewal happens in band
		// without changing the connection key or dropping a healthy session.
		tokens = new Watch.Signals.Signal<readonly string[]>([minted.watchToken]);
		connection = new Watch.Net.Connection({ url: relay, tokens });
		watch.connection = connection;
	} else {
		watch.setAttribute("url", relay.toString());
	}

	const ui = document.createElement("moq-watch-ui");
	ui.appendChild(watch);

	document.body.replaceChildren(ui);

	if (minted && connection && tokens) {
		startRenewal(watch, connection, tokens, api, broadcast, minted.expiresAt);
	}
}

function startRenewal(
	watch: HTMLElement,
	connection: Watch.Net.Connection,
	tokens: Watch.Signals.Signal<readonly string[]>,
	api: string,
	broadcast: Broadcast.Broadcast,
	initialExpiry: Wall,
): void {
	let nextExpiry = initialExpiry;
	let active: AbortController | undefined;
	let stopped = false;

	const run = async (signal: AbortSignal): Promise<void> => {
		while (!signal.aborted && !stopped && watch.isConnected) {
			try {
				await sleep(Try.renewalDelay(nextExpiry), { signal, ref: false });
			} catch {
				return;
			}
			if (signal.aborted || stopped || !watch.isConnected) return;
			try {
				const fresh = await Try.retry(() => Try.watchToken(api, broadcast, signal), { signal });
				if (signal.aborted || stopped || !watch.isConnected) return;
				tokens.set([fresh.watchToken]);
				nextExpiry = fresh.expiresAt;
			} catch (error) {
				if (signal.aborted || stopped || !watch.isConnected) return;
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
	};

	const launch = () => {
		if (stopped || !watch.isConnected) return;
		active?.abort();
		active = new AbortController();
		void run(active.signal);
	};

	const onPageShow = (event: Event) => {
		if ("persisted" in event && (event as PageTransitionEvent).persisted) launch();
	};
	const onPageHide = (event: Event) => {
		active?.abort();
		active = undefined;
		if (!("persisted" in event && (event as PageTransitionEvent).persisted)) {
			stopped = true;
			connection.close();
			window.removeEventListener("pagehide", onPageHide);
			window.removeEventListener("pageshow", onPageShow);
		}
	};

	window.addEventListener("pagehide", onPageHide);
	window.addEventListener("pageshow", onPageShow);
	launch();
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
