import { ticket, type VoiceEnv } from "./voice.ts";

export interface Env extends VoiceEnv {
	ASSETS?: { fetch: (request: Request) => Promise<Response> };
}

export default {
	async fetch(request: Request, env: Env): Promise<Response> {
		const url = new URL(request.url);
		if (url.pathname === "/voice/token") return ticket(request, env);
		if (env.ASSETS) return env.ASSETS.fetch(request);
		return new Response("Not Found", { status: 404 });
	},
};

export { address, ticket, type VoiceEnv } from "./voice.ts";
