/**
 * The `<moq-voice>` custom element: the voice demo on a stage another page can embed.
 *
 * Side-effectful: importing this registers the element. It is Solid JSX, so the page's bundler
 * needs a Solid 1 transform for this package.
 *
 * @module
 */

import { Net, type Signals } from "@moq/publish";
import { Attr, EMBED_ATTRIBUTES, EmbedElement } from "@moq-demos/ui/embed";
import { createSignal, onCleanup } from "solid-js";
import { render } from "solid-js/web";
import css from "./stage.css?inline";
import VoiceDemo from "./voice-demo";

const attributes = { "site-key": Attr.string(), "token-url": Attr.string() };

function accessor(source: Signals.Getter<string | undefined>) {
	const [get, set] = createSignal(source.peek());
	onCleanup(source.subscribe(set));
	return get;
}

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
export default class MoqVoice extends EmbedElement<typeof attributes> {
	/** The attributes the browser reports changes to. */
	static observedAttributes = [...EMBED_ATTRIBUTES, ...Object.keys(attributes)];

	constructor() {
		super({
			name: "Voice AI",
			css,
			attributes,
			layout: "compact-only",
			connect: (enabled) => new Net.Connection({ enabled }),
			play: ({ root, connection }) => {
				const challenge = document.createElement("div");
				challenge.slot = "challenge";
				this.append(challenge);
				let hangup: (() => void) | undefined;
				const container = document.createElement("div");
				root.append(container);
				const dispose = render(() => {
					const siteKey = accessor(this.values["site-key"]);
					const tokenUrl = accessor(this.values["token-url"]);
					return (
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
					);
				}, container);
				return () => {
					hangup?.();
					dispose();
					challenge.remove();
				};
			},
		});
	}

	get siteKey() {
		return this.values["site-key"].peek();
	}

	set siteKey(value: string | undefined) {
		this.setValue("site-key", value);
	}

	get tokenUrl() {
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
