import * as Clock from "@moq/clock";
import * as DOM from "@moq/demo-ui/dom";
import { Effect, Signal } from "@moq/signals";
import type { Broadcast } from "./broadcast";
import type { HangLocalSource } from "./local";

// How long the locator stays visible before fading out, and how long the fade takes (matching `duration-1000`).
const HOLD = Clock.Duration.secs(7);
const FADE = Clock.Duration.secs(1);

// An arrow over our own tile for its first seconds, so we can find ourselves.
export class Locator {
	broadcast: Broadcast<HangLocalSource>;
	signals = new Effect();

	#visible = new Signal(true);

	constructor(broadcast: Broadcast<HangLocalSource>) {
		this.broadcast = broadcast;

		this.signals.run(this.#render.bind(this));

		// Fade out after HOLD, then close once the CSS opacity transition finishes.
		this.signals.timer(() => {
			this.#visible.set(false);
			this.signals.timer(() => this.close(), FADE);
		}, HOLD);
	}

	#render(effect: Effect) {
		// Position the outer wrapper with translate3d so animate-throb's transform keyframes never override it.
		const root = DOM.create("div", {
			className: "fixed left-0 top-0 pointer-events-none transition-opacity duration-1000",
		});
		const inner = DOM.create("div");
		root.appendChild(inner);

		// Arrow pointing down
		const arrow = DOM.create("div", {
			className: "absolute left-1/2 -translate-x-1/2",
		});

		// Triangle SVG for the arrow
		const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
		svg.setAttribute("width", "32");
		svg.setAttribute("height", "32");
		svg.setAttribute("viewBox", "0 0 32 32");

		const path = document.createElementNS("http://www.w3.org/2000/svg", "path");
		path.setAttribute("d", "M16 28 L8 16 L24 16 Z");
		path.setAttribute("fill", "#FFD700");
		path.setAttribute("stroke", "#000");
		path.setAttribute("stroke-width", "2");

		svg.appendChild(path);
		arrow.appendChild(svg);
		inner.appendChild(arrow);

		// "YOU" text above the arrow
		const text = DOM.create("div", {
			className:
				"absolute left-1/2 -translate-x-1/2 -top-8 font-bold text-2xl text-[#FFD700] [text-shadow:_0_0_8px_rgb(0_0_0_/_80%),_2px_2px_4px_rgb(0_0_0)]",
			textContent: "YOU",
		});
		inner.appendChild(text);

		// Point at the middle of the tile's top edge from a little above it, kept within the canvas.
		let lastX = Number.NaN;
		let lastY = Number.NaN;
		this.broadcast.overlay(effect, root, (tile, _area, canvas) => {
			const gap = 60;
			const x = Math.round(Math.min(Math.max(canvas.left, tile.x + tile.width / 2), canvas.right));
			const y = Math.round(Math.max(canvas.top, tile.y - gap));
			if (x !== lastX || y !== lastY) {
				lastX = x;
				lastY = y;
				root.style.transform = `translate3d(${x}px, ${y}px, 0)`;
			}
		});

		// Control opacity and animation based on visible signal so hidden locators don't animate.
		effect.run((effect) => {
			const visible = effect.get(this.#visible) && !effect.get(this.broadcast.slot);
			root.style.opacity = visible ? "1" : "0";
			inner.classList.toggle("animate-throb", visible);
		});

		DOM.render(effect, document.body, root);
	}

	close() {
		this.signals.close();
	}
}
