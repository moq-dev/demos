/**
 * The `<moq-voice>` custom element: the voice demo on a stage another page can embed.
 *
 * Side-effectful: importing this registers the element. It is Solid JSX, so the page's bundler
 * needs a Solid 1 transform for this package.
 *
 * @module
 */

import { Net } from "@moq/publish";
import { EMBED_ATTRIBUTES, EmbedElement } from "@moq-demos/ui/embed";
import { type Accessor, createSignal, type Setter } from "solid-js";
import { render } from "solid-js/web";
import { parseSameOriginUrl } from "./lib";
import css from "./stage.css?inline";
import VoiceDemo from "./voice-demo";

/** The attributes the element observes. */
const OBSERVED = [...EMBED_ATTRIBUTES, "site-key", "token-url"] as const;

/**
 * `<moq-voice>` web component: talk to the voice agent.
 *
 * It has no full layout, so it always sets `compact` on itself. Nothing asks for the microphone
 * until the viewer clicks Start, and leaving the screen hangs up.
 *
 * Attributes, beside `url` and `paused` of {@link EmbedElement}:
 *   - `site-key` - the page's Turnstile site key
 *   - `token-url` - where the page serves `@moq/demo-voice/worker` (default: "/voice/token")
 *
 * The connection, its own at `url` or one the page lends, is to the voice relay project and only
 * reads whether the agent is free. Each call dials its own with the token it is given.
 */
export default class MoqVoice extends EmbedElement {
	/** The attributes the browser reports changes to. */
	static observedAttributes: typeof OBSERVED = OBSERVED;

	readonly #siteKey: [Accessor<string | undefined>, Setter<string | undefined>] = createSignal();
	readonly #tokenUrl: [Accessor<string | undefined>, Setter<string | undefined>] = createSignal();

	constructor() {
		super({
			name: "Voice AI",
			css,
			connect: (enabled) => new Net.Connection({ enabled }),
			play: ({ root, connection }) => {
				const challenge = document.createElement("div");
				challenge.slot = "challenge";
				this.append(challenge);
				const [siteKey] = this.#siteKey;
				const [tokenUrl] = this.#tokenUrl;
				let hangup: (() => void) | undefined;
				const container = document.createElement("div");
				root.append(container);
				const dispose = render(
					() => (
						<VoiceDemo
							connection={connection}
							siteKey={siteKey()}
							tokenUrl={tokenUrl()}
							compact={{
								challenge,
								hangup: (stop) => {
									hangup = stop;
								},
							}}
						/>
					),
					container,
				);
				return () => {
					hangup?.();
					dispose();
					challenge.remove();
				};
			},
		});
	}

	/** Called by the browser when the element joins a document. */
	override connectedCallback(): void {
		this.compact = true;
		super.connectedCallback();
	}

	/** Called by the browser when an observed attribute changes. */
	override attributeChangedCallback(name: string, oldValue: string | null, newValue: string | null): void {
		super.attributeChangedCallback(name, oldValue, newValue);
		if (name === "site-key") this.#siteKey[1](newValue ?? undefined);
		else if (name === "token-url") {
			try {
				this.#tokenUrl[1](newValue === null ? undefined : parseSameOriginUrl(newValue, window.location.origin).href);
			} catch (error) {
				this.refuse(name, true);
				throw error;
			}
			this.refuse(name, false);
		}
	}
}

customElements.define("moq-voice", MoqVoice);

declare global {
	interface HTMLElementTagNameMap {
		"moq-voice": MoqVoice;
	}
}
