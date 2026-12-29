import * as Broadcast from "../../lib/broadcast";

const CLOUDFLARE_RELAY_DOMAIN = "cloudflare.mediaoverquic.com";
const DNS_LABEL = /^[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?$/;
export interface ObsConfig {
	broadcast: Broadcast.Broadcast;
	params: URLSearchParams;
	jwt?: string;
	hasRelayOverride: boolean;
	needsTryToken: boolean;
}
export class ObsConfigError extends Error {
	constructor(message: string) {
		super(message);
		this.name = "ObsConfigError";
	}
}
export function parse(location: Pick<Location, "pathname" | "search" | "hash">): ObsConfig {
	const params = new URLSearchParams(location.search);
	if (params.has("jwt")) throw new ObsConfigError("OBS authentication must use #jwt=<token>, not ?jwt=.");
	const broadcast = Broadcast.parse(location.pathname);
	if (!broadcast?.project || !broadcast.name) throw new ObsConfigError("OBS URL must contain /<project>/<broadcast>.");
	const fragment = new URLSearchParams(location.hash.startsWith("#") ? location.hash.slice(1) : location.hash);
	const values = fragment.getAll("jwt");
	if (values.some((value) => !value.trim())) throw new ObsConfigError("The #jwt= token is empty.");
	if (values.length > 1 && values.some((value) => value.trim() !== values[0].trim()))
		throw new ObsConfigError("The #jwt= credentials conflict.");
	const jwt = values[0]?.trim();
	const hasRelayOverride = params.has("relay") || params.has("cloudflare");
	if (params.getAll("relay").length > 1 || params.getAll("cloudflare").length > 1)
		throw new ObsConfigError("A relay override may only be supplied once.");
	if (params.has("relay") && params.has("cloudflare"))
		throw new ObsConfigError("Use either ?relay= or ?cloudflare=, not both.");
	if (params.has("cloudflare") && !DNS_LABEL.test(params.get("cloudflare") ?? ""))
		throw new ObsConfigError("The ?cloudflare= relay label is invalid.");
	if (params.has("relay")) {
		let override: URL;
		try {
			override = new URL(params.get("relay") ?? "");
		} catch {
			throw new ObsConfigError("The ?relay= value is not a valid relay URL.");
		}
		if (
			(override.protocol !== "https:" && override.protocol !== "http:") ||
			override.username ||
			override.password ||
			override.search ||
			override.hash
		)
			throw new ObsConfigError("The ?relay= value must be an HTTP(S) URL without credentials, query, or fragment.");
	}
	return {
		broadcast,
		params,
		jwt,
		hasRelayOverride,
		needsTryToken: !jwt && !hasRelayOverride && broadcast.project === "try",
	};
}
function loopback(hostname: string): boolean {
	const host = hostname.toLowerCase().replace(/^\[|\]$/g, "");
	return host === "localhost" || host === "127.0.0.1" || host === "::1";
}
export function relay(config: ObsConfig, fallback: string, tokenSupplied = Boolean(config.jwt)): URL {
	let base: URL;
	if (config.params.has("cloudflare"))
		base = new URL(`https://${config.params.get("cloudflare")}.${CLOUDFLARE_RELAY_DOMAIN}`);
	else if (config.params.has("relay")) base = new URL(config.params.get("relay") as string);
	else {
		try {
			base = new URL(fallback);
		} catch {
			throw new ObsConfigError("The configured relay URL is invalid.");
		}
	}
	if (base.protocol !== "https:" && base.protocol !== "http:")
		throw new ObsConfigError("The relay URL must use HTTP or HTTPS.");
	if (base.username || base.password || base.search || base.hash)
		throw new ObsConfigError("The relay URL must not contain credentials, query, or fragment.");
	if (tokenSupplied && base.protocol === "http:" && !loopback(base.hostname))
		throw new ObsConfigError("A token may use HTTP only with localhost, 127.0.0.1, or [::1].");
	base.pathname = `${base.pathname.replace(/\/+$/, "")}/${encodeURIComponent(config.broadcast.project)}`;
	base.search = "";
	base.hash = "";
	return base;
}
export function sanitize(error: unknown): string {
	const raw = error instanceof Error ? error.name : typeof error === "string" ? error : "Playback error";
	return raw
		.replace(
			/https?:\/\/\S+|[#?][^\s]+|(?:jwt|token)[=:\s]\S+|\beyJ[A-Za-z0-9_-]+\.[A-Za-z0-9_-]+\.[A-Za-z0-9_-]+\b/gi,
			"[redacted]",
		)
		.slice(0, 160);
}
