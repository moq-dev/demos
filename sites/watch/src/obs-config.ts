import * as Broadcast from "../../lib/broadcast";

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
	if (hasRelayOverride && !Broadcast.relayBase(params))
		throw new ObsConfigError("Use one valid HTTP(S) relay without credentials, query, or fragment.");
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
	const base = Broadcast.relay(config.broadcast, config.params, fallback);
	if (!base || base.search) throw new ObsConfigError("The configured relay URL is invalid.");
	if (tokenSupplied && base.protocol === "http:" && !loopback(base.hostname))
		throw new ObsConfigError("A token may use HTTP only with localhost, 127.0.0.1, or [::1].");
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
