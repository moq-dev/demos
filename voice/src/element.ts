/** Browser entry. Turnstile locates widgets in the document, outside the shadow root. */
import { Net } from "@moq/publish";
import { Derived, Signal } from "@moq/signals";
import { create } from "@moq-demos/ui/dom";
import { EMBED_ATTRIBUTES, EmbedElement } from "@moq-demos/ui/embed";
import { parseSameOriginUrl } from "./lib";
import { VoiceSession } from "./session";
import { mountStage } from "./stage";
import css from "./stage.css?inline";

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

let turnstilePromise: Promise<Turnstile> | undefined;

function loadTurnstile(): Promise<Turnstile> {
	if (window.turnstile) return Promise.resolve(window.turnstile);
	turnstilePromise ??= new Promise((resolve, reject) => {
		const script = document.createElement("script");
		script.src = TURNSTILE_SCRIPT;
		script.async = true;
		script.addEventListener(
			"load",
			() => (window.turnstile ? resolve(window.turnstile) : reject(new Error("Turnstile has no browser API."))),
			{ once: true },
		);
		script.addEventListener(
			"error",
			() => {
				turnstilePromise = undefined;
				script.remove();
				reject(new Error("Turnstile failed to load."));
			},
			{ once: true },
		);
		document.head.append(script);
	});
	return turnstilePromise;
}

async function verify(container: HTMLElement, sitekey: string, signal: AbortSignal): Promise<string> {
	const api = await loadTurnstile();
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
		const remove = () => {
			api.remove(id);
			reject(signal.reason);
		};
		if (signal.aborted) remove();
		else signal.addEventListener("abort", remove, { once: true });
	});
}

/** A compact voice stage by default. Set full to add the packet transcript and legend. */
export default class MoqVoice extends EmbedElement {
	static observedAttributes = [...EMBED_ATTRIBUTES, "site-key", "token-url", "full"];
	readonly #siteKey = new Signal<string | undefined>(undefined);
	readonly #tokenUrl = new Signal<string | undefined>(undefined);

	constructor() {
		super({
			name: "Voice AI",
			css,
			connect: (enabled) => new Net.Connection({ enabled }),
			play: (stage) => {
				const container = create("div", { slot: "challenge" });
				this.append(container);
				const session = new VoiceSession({
					connection: stage.connection,
					tokenUrl: this.#tokenUrl,
					challenge: new Derived([this.#siteKey], (key) =>
						key ? (signal: AbortSignal) => verify(container, key, signal) : undefined,
					),
				});
				const dispose = mountStage(stage, session);
				return () => {
					dispose();
					session.close();
					container.remove();
				};
			},
		});
	}

	override connectedCallback(): void {
		this.compact = !this.hasAttribute("full");
		super.connectedCallback();
	}

	override attributeChangedCallback(name: string, oldValue: string | null, newValue: string | null): void {
		super.attributeChangedCallback(name, oldValue, newValue);
		if (name === "site-key") this.#siteKey.set(newValue ?? undefined);
		else if (name === "token-url") {
			try {
				this.#tokenUrl.set(
					newValue === null
						? undefined
						: window.location.origin === "null" &&
								newValue.startsWith("/") &&
								newValue[1] !== "/" &&
								newValue[1] !== "\\"
							? newValue
							: parseSameOriginUrl(newValue, window.location.origin).href,
				);
			} catch (error) {
				this.refuse(name, true);
				throw error;
			}
			this.refuse(name, false);
		} else if (name === "full") this.compact = newValue === null;
	}
}

customElements.define("moq-voice", MoqVoice);

declare global {
	interface HTMLElementTagNameMap {
		"moq-voice": MoqVoice;
	}
}
