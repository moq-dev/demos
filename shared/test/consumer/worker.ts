import { STATUS } from "@moq/demo-voice/lib";
import { ticket, type VoiceEnv } from "@moq/demo-voice/worker";

// A transitive reference to the DOM library would otherwise make invalid Worker declarations pass.
type BrowserGlobals = Extract<"window" | "document" | "HTMLElement", keyof typeof globalThis>;
export const workerOnly: BrowserGlobals extends never ? true : false = true;

export default {
	fetch(request: Request, env: VoiceEnv): Promise<Response> {
		return ticket(request, env);
	},
};
export const status: string = STATUS;
