// The moq.dev/voice page's demo. Its build emits the worklets to /assets/, so load those rather
// than blob: URLs. An embedding page makes the same choice for itself.
import { type Net, assets as publishAssets } from "@moq/publish";
import { assets as watchAssets } from "@moq/watch";

import MoqVoice from "./element.ts";

publishAssets("/assets/");
watchAssets("/assets/");

export interface VoiceProps {
	connection?: Net.Connection;
	url?: string | URL;
	siteKey?: string;
	tokenUrl?: string;
}

/** moq.dev's client-only page entry. A DOM node is also a valid client component result. */
export default function VoiceDemo(props: VoiceProps = {}): MoqVoice {
	const voice = new MoqVoice();
	voice.setAttribute("full", "");
	if (props.connection) voice.connection = props.connection;
	else if (props.url !== undefined) voice.url = props.url;
	else {
		const project = import.meta.env.PUBLIC_VOICE_PROJECT;
		const relay = import.meta.env.PUBLIC_VOICE_RELAY_URL;
		if (project && relay) voice.url = new URL(`/${project}`, relay);
	}
	const key = props.siteKey ?? import.meta.env.PUBLIC_TURNSTILE_SITE_KEY;
	if (key) voice.setAttribute("site-key", key);
	if (props.tokenUrl) voice.setAttribute("token-url", props.tokenUrl);
	return voice;
}
