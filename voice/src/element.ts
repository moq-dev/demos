/** Browser entry. Turnstile locates widgets in the document, outside the shadow root. */

import { create } from "@moq/demo-ui/dom";
import { Attr, EMBED_ATTRIBUTES, EmbedElement } from "@moq/demo-ui/embed";
import { Net } from "@moq/publish";
import { Derived, Effect } from "@moq/signals";
import { parseSameOriginUrl } from "./lib.ts";
import { VoiceSession } from "./session.ts";
import css from "./stage.css?inline";
import { mountStage } from "./stage.ts";

type Turnstile = {
	render: (
		container: HTMLElement,
		options: {
			sitekey: string;
			theme: "dark";
			size: "flexible";
			callback: (token: string) => void;
			"error-callback": () => void;
			"expired-callback": () => void;
		},
	) => string;
	remove: (widgetId: string) => void;
};

declare global {
	interface Window {
		turnstile?: Turnstile;
	}
}

const TURNSTILE_SCRIPT = "https://challenges.cloudflare.com/turnstile/v0/api.js?render=explicit";

// Share one script across embeds, but let each caller cancel independently.
let loading: HTMLScriptElement | undefined;
let waiting = 0;

async function loadTurnstile(signal: AbortSignal): Promise<Turnstile> {
	signal.throwIfAborted();
	if (window.turnstile) return window.turnstile;
	loading ??= document.createElement("script");
	const script = loading;
	waiting++;
	const listeners = new AbortController();
	try {
		return await new Promise<Turnstile>((resolve, reject) => {
			const options = { signal: listeners.signal };
			signal.addEventListener("abort", () => reject(signal.reason), options);
			script.addEventListener(
				"load",
				() => {
					if (window.turnstile) resolve(window.turnstile);
					else reject(new Error("Turnstile has no browser API."));
				},
				options,
			);
			script.addEventListener("error", () => reject(new Error("Turnstile failed to load.")), options);
			if (!script.isConnected) {
				script.src = TURNSTILE_SCRIPT;
				script.async = true;
				document.head.append(script);
			}
		});
	} finally {
		listeners.abort();
		if (--waiting === 0) {
			loading = undefined;
			if (!window.turnstile) script.remove();
		}
	}
}

async function verify(container: HTMLElement, sitekey: string, signal: AbortSignal): Promise<string> {
	const api = await loadTurnstile(signal);
	signal.throwIfAborted();
	return new Promise((resolve, reject) => {
		const id = api.render(container, {
			sitekey,
			theme: "dark",
			size: "flexible",
			callback: resolve,
			"error-callback": () => reject(new Error("Turnstile failed")),
			"expired-callback": () => reject(new Error("Turnstile expired")),
		});
		if (!id) return reject(new Error("Turnstile did not render a widget."));
		const remove = () => {
			reject(signal.reason);
			try {
				api.remove(id);
			} catch {
				// A widget removed by Turnstile may already be gone.
			}
		};
		if (signal.aborted) remove();
		else signal.addEventListener("abort", remove, { once: true });
	});
}

const attributes = {
	"site-key": Attr.string(),
	"token-url": (value: string | null) =>
		value === null ? undefined : parseSameOriginUrl(value, window.location.origin).href,
};

/** A compact voice stage by default. Set full to add the packet transcript and legend. */
export default class MoqVoice extends EmbedElement<typeof attributes> {
	static observedAttributes = [...EMBED_ATTRIBUTES, ...Object.keys(attributes)];

	constructor() {
		super({
			name: "Voice AI",
			css,
			attributes,
			layout: "compact-default",
			backgroundAudio: true,
			connect: (enabled) => new Net.Connection({ enabled }),
			play: (stage) => {
				const container = create("div", { slot: "challenge" });
				const effects = new Effect();
				try {
					this.append(container);
					effects.cleanup(() => container.remove());
					const session = new VoiceSession({
						connection: stage.connection,
						tokenUrl: this.values["token-url"],
						challenge: new Derived([this.values["site-key"]], (key) =>
							key ? (signal: AbortSignal) => verify(container, key, signal) : undefined,
						),
					});
					effects.cleanup(() => session.close());
					mountStage(effects, stage, session);
					return () => effects.close();
				} catch (error) {
					effects.close();
					throw error;
				}
			},
		});
	}

	get siteKey(): string | undefined {
		return this.values["site-key"].peek();
	}

	set siteKey(value: string | undefined) {
		this.setValue("site-key", value);
	}

	get tokenUrl(): string | undefined {
		return this.values["token-url"].peek();
	}

	set tokenUrl(value: string | undefined) {
		this.setValue("token-url", value);
	}
}

customElements.define("moq-voice", MoqVoice);

declare global {
	interface HTMLElementTagNameMap {
		"moq-voice": MoqVoice;
	}
}
