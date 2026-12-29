/** Browser entry. Turnstile locates widgets in the document, outside the shadow root. */
import { Net } from "@moq/publish";
import { Derived } from "@moq/signals";
import { create } from "@moq-demos/ui/dom";
import { Attr, EMBED_ATTRIBUTES, EmbedElement } from "@moq-demos/ui/embed";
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

const tokenUrlAttribute = Attr.string((value) => {
	if (window.location.origin === "null" && value.startsWith("/") && value[1] !== "/" && value[1] !== "\\") return;
	parseSameOriginUrl(value, window.location.origin);
});

const attributes = {
	"site-key": Attr.string(),
	"token-url": (value: string | null) => {
		const raw = tokenUrlAttribute(value);
		if (raw === undefined || (window.location.origin === "null" && raw.startsWith("/"))) return raw;
		return parseSameOriginUrl(raw, window.location.origin).href;
	},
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
			connect: (enabled) => new Net.Connection({ enabled }),
			play: (stage) => {
				const container = create("div", { slot: "challenge" });
				this.append(container);
				const session = new VoiceSession({
					connection: stage.connection,
					tokenUrl: this.values["token-url"],
					challenge: new Derived([this.values["site-key"]], (key) =>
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
