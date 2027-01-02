// Publish an explicit broadcast, or mint a private try broadcast on a bare URL.
import { Duration, sleep } from "@moq/clock";
import { assets } from "@moq/publish";
import "@moq/publish/element";
import "@moq/publish/ui";

import * as Broadcast from "../../lib/broadcast";
import * as Message from "../../lib/message";
import * as Share from "../../lib/share";
import * as Try from "../../lib/try";

const DEFAULT_RELAY = import.meta.env.PUBLIC_RELAY_URL ?? "https://cdn.kixel.ai";

// Load the worklets the build emits to /assets/ rather than blob: URLs.
assets("/assets/");

void start().catch((error) => {
	Message.failure("Couldn’t start the broadcast", error, ["Start a new broadcast", "/"]);
});

async function start() {
	const params = new URLSearchParams(location.search);
	const broadcast = Broadcast.parse(location.pathname);
	if (broadcast) return mount(broadcast, params);
	if (location.pathname !== "/" || [...params.keys()].some((key) => key !== "source")) {
		throw new Error("Specify /<project>/<broadcast>, or start a private broadcast.");
	}
	Message.loading("Creating a private broadcast…");
	const controller = new AbortController();
	const cancel = () => controller.abort();
	window.addEventListener("pagehide", cancel, { once: true });
	let token: Try.TryToken;
	try {
		token = await Try.retry(() => Try.publish(import.meta.env.PUBLIC_API_URL, controller.signal), {
			signal: controller.signal,
		});
	} finally {
		window.removeEventListener("pagehide", cancel);
	}
	const created = { project: token.project, name: token.broadcast };
	params.set("jwt", token.publishToken);
	// Reloads retain the credential, while sharing only the path grants watch access.
	history.replaceState(null, "", `${Broadcast.path(created)}?${params}`);
	mount(created, params);
}

function mount(broadcast: Broadcast.Broadcast, params: URLSearchParams) {
	const relay = Broadcast.relay(broadcast, params, DEFAULT_RELAY);
	if (!relay) throw new Error("Invalid relay configuration.");

	const publish = document.createElement("moq-publish");
	publish.setAttribute("url", relay.toString());
	publish.setAttribute("name", broadcast.name);

	// Optional: preselect a source (camera/screen/file). Otherwise the UI lets
	// the user pick one before anything is published.
	const source = params.get("source");
	if (source) publish.setAttribute("source", source);

	const video = document.createElement("video");
	video.muted = true;
	video.autoplay = true;
	video.setAttribute("playsinline", "");
	publish.appendChild(video);

	const ui = document.createElement("moq-publish-ui");
	ui.appendChild(publish);

	const main = document.createElement("main");
	main.appendChild(ui);
	document.body.replaceChildren(main);

	// Only here does moq.watch mint its own subscribe token. Share the bare path:
	// this page's ?jwt= is a publish token, and would let anyone publish.
	const share = Share.url(broadcast, params, import.meta.env.PUBLIC_WATCH_URL);
	if (share) {
		const link = document.createElement("a");
		link.href = share.href;
		link.referrerPolicy = "no-referrer";
		link.textContent = "Watch link (share this)";
		link.target = "_blank";
		link.rel = "noopener noreferrer";

		const copy = document.createElement("button");
		copy.type = "button";
		copy.textContent = "Copy link";
		copy.setAttribute("aria-live", "polite");
		let reset = new AbortController();
		copy.addEventListener("click", async () => {
			reset.abort();
			reset = new AbortController();
			const { signal } = reset;
			try {
				await navigator.clipboard.writeText(link.href);
				copy.textContent = "Copied";
			} catch {
				copy.textContent = "Copy failed";
			}
			sleep(Duration.secs(2), { signal }).then(
				() => {
					copy.textContent = "Copy link";
				},
				() => {},
			);
		});

		const qr = document.createElement("div");
		qr.id = "share-qr";
		qr.className = "qr";
		qr.setAttribute("role", "img");
		qr.setAttribute("aria-label", "QR code for the watch link");
		qr.innerHTML = Share.qr(share);
		// Start open only where there is room to spare beside the video, never on a phone or in an embed.
		qr.hidden = window !== window.top || !window.matchMedia("(min-width: 56rem) and (min-height: 40rem)").matches;

		const toggle = document.createElement("button");
		toggle.type = "button";
		toggle.textContent = "QR code";
		toggle.setAttribute("aria-controls", qr.id);
		toggle.setAttribute("aria-expanded", String(!qr.hidden));
		toggle.addEventListener("click", () => {
			qr.hidden = !qr.hidden;
			toggle.setAttribute("aria-expanded", String(!qr.hidden));
		});

		const shareMessage = document.createElement("div");
		shareMessage.className = "share";
		shareMessage.append(link, copy, toggle);
		if (window === window.top) shareMessage.append("Share the watch link. Keep the address bar private.");
		shareMessage.append(qr);
		document.body.prepend(shareMessage);
	}
}
