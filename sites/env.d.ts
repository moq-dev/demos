/// <reference types="vite/client" />

interface ImportMetaEnv {
	readonly PUBLIC_RELAY_URL: string;
	readonly PUBLIC_API_URL: string;
	readonly PUBLIC_TRY_API: "v1" | "legacy";
	readonly PUBLIC_PUBLISH_URL: string;
	readonly PUBLIC_WATCH_URL: string;
	readonly PUBLIC_VOICE_RELAY_URL?: string;
	readonly PUBLIC_VOICE_PROJECT?: string;
	readonly PUBLIC_TURNSTILE_SITE_KEY?: string;
}

interface ImportMeta {
	readonly env: ImportMetaEnv;
}
