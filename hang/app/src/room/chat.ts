import * as Clock from "@moq/clock";
import * as DOM from "@moq/demo-ui/dom";
import { Effect, Signal } from "@moq/signals";
import type { Broadcast } from "./broadcast";
import { fallbackName } from "./name";

/** A peer's chat message as a text-only node, so no markup in it ever renders or loads anything. */
export function text(msg: string): HTMLSpanElement {
	const span = document.createElement("span");
	span.textContent = msg;
	return span;
}

// The chat bubble under a tile, showing its latest message.
export class Chat {
	broadcast: Broadcast;

	signals = new Effect();

	constructor(broadcast: Broadcast) {
		this.broadcast = broadcast;

		this.signals.run(this.#render.bind(this));
	}

	#render(effect: Effect) {
		// Position the outer wrapper with translate3d so the inner bubble's scale and opacity
		// transitions keep backdrop-blur active throughout fades without lagging drags.
		const root = DOM.create("div", {
			className: "fixed left-0 top-0 pointer-events-none",
		});
		const bubble = DOM.create("div", {
			className:
				"flex items-center gap-2 px-3 py-2 backdrop-blur-md rounded-lg transition-transform transition-opacity ease-out transform duration-200 shadow-lg bg-black/40 max-w-sm text-xl",
		});
		root.append(bubble);

		const { source, path } = this.broadcast;
		if (source.role === "watch") {
			root.setAttribute("aria-live", "polite");
			root.setAttribute("aria-atomic", "true");
		}

		const icon = document.createElement("div");
		icon.className = "text-link-hue scale-x-[-1]";
		DOM.render(effect, bubble, icon);

		let width = 0;
		let height = 0;
		let lastLeft = Number.NaN;
		let lastTop = Number.NaN;

		// Place the message below the tile, centered on it and kept within the canvas.
		const place = this.broadcast.overlay(effect, root, (tile, area) => {
			const top = Math.round(Math.min(area.bottom - height, tile.bottom));
			const center = tile.x + tile.width / 2;
			const left = Math.round(Math.min(Math.max(area.left, center - width / 2), area.right - width));

			if (left === lastLeft && top === lastTop) return;
			lastLeft = left;
			lastTop = top;
			root.style.transform = `translate3d(${left}px, ${top}px, 0)`;
		});

		const measure = () => {
			const nextW = root.clientWidth;
			const nextH = root.clientHeight;
			if (nextW === width && nextH === height) return;
			width = nextW;
			height = nextH;
			place();
		};

		if (typeof ResizeObserver !== "undefined") {
			const observer = new ResizeObserver((entries) => {
				for (const entry of entries) {
					const box = entry.borderBoxSize?.[0];
					const nextW = box ? box.inlineSize : entry.contentRect.width;
					const nextH = box ? box.blockSize : entry.contentRect.height;
					if (nextW !== width || nextH !== height) {
						width = nextW;
						height = nextH;
						place();
					}
				}
			});
			observer.observe(root);
			effect.cleanup(() => observer.disconnect());
		}

		// Save the previous message so we can fade-out.
		const message = new Signal<Node | undefined>(undefined);
		effect.run((effect) => {
			const current = effect.get(this.broadcast.message)?.cloneNode(true);
			if (current) {
				// Insert both at once. A later rename must not announce the message again.
				if (source.role === "watch") {
					const sender = text(`${source.user.name.peek() || fallbackName(path)}: `);
					sender.className = "sr-only";
					current.insertBefore(sender, current.firstChild);
				}
				message.set(current);

				// Scale up for 200ms right after a (new) message appears, letting CSS animate it.
				effect.timer(
					effect.run((effect) => DOM.setClass(effect, bubble, "scale-110")),
					Clock.Duration.millis(200),
				);

				// Pulse for 2 seconds, a full loop by default.
				effect.timer(
					effect.run((effect) => DOM.setClass(effect, icon, "animate-pulse")),
					Clock.Duration.millis(2000),
				);
			} else if (message.peek()) {
				// Clear the message after a short delay; a new message reruns this and cancels it.
				effect.timer(() => message.set(undefined), Clock.Duration.millis(200));
			}
		});

		effect.run((effect) => {
			// We're not using DOM.render here so we can immediately adjust the position when inserted.
			const msg = effect.get(message);
			if (!msg) return;

			bubble.appendChild(msg);
			effect.cleanup(() => bubble.removeChild(msg));

			// Its width changed, so measure once and center it again.
			measure();
		});

		effect.run((effect) => {
			const message = effect.get(this.broadcast.message);
			const typing = effect.get(this.broadcast.source.chat.typing.active);
			if (!message && !typing) {
				DOM.setClass(effect, bubble, "opacity-0", "pointer-events-none");
			} else {
				DOM.setClass(effect, bubble, "opacity-100", "pointer-events-auto");
			}
		});

		effect.run((effect) => {
			const typing = effect.get(this.broadcast.source.chat.typing.active);
			DOM.setClass(effect, icon, typing ? "icon-[mdi--chat-typing]" : "icon-[mdi--chat]");
		});

		DOM.render(effect, document.body, root);
	}

	close() {
		this.signals.close();
	}
}
