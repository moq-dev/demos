/**
 * The URL scheme shared by moq.pub and moq.watch: a broadcast lives at
 * `/<project>/<name>`.
 *
 * The project is the relay tenant (`anon`, `demo`, ...) and the name is
 * everything after it, so names may contain slashes. Anything that isn't part
 * of the broadcast's identity — the relay host, an auth token, the capture
 * source — stays in the query string.
 */

export interface Broadcast {
	/** The relay project: the first path segment. */
	project: string;
	/** The broadcast name: everything after the project. */
	name: string;
}

const CLOUDFLARE_RELAY_DOMAIN = "cloudflare.mediaoverquic.com";
const DNS_LABEL = /^[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?$/;

function validSegment(segment: string): boolean {
	return segment !== "." && segment !== ".." && !segment.includes("/") && !segment.includes("\\");
}

// Check before URL normalization can erase a dot segment. Keep tolerating
// doubled and trailing slashes in shared links.
function segments(path: string): string[] | undefined {
	try {
		const parts = path.split("/").filter(Boolean).map(decodeURIComponent);
		return parts.every(validSegment) ? parts : undefined;
	} catch {
		return undefined; // Malformed percent escape.
	}
}

/** Parse `/<project>/<name>`, or undefined when the path isn't a broadcast. */
export function parse(pathname: string): Broadcast | undefined {
	const parts = segments(pathname);
	if (!parts || parts.length < 2) return undefined;
	const [project, ...name] = parts;
	return { project, name: name.join("/") };
}

/** The inverse of {@link parse}: the path a broadcast lives at. */
export function path({ project, name }: Broadcast): string {
	const parts = [project, ...name.split("/")].filter((part) => part !== "");
	return `/${parts.map(encodeURIComponent).join("/")}`;
}

/** Resolve a single relay selector. Only an absent selector may use the fallback. */
export function relayBase(params: URLSearchParams, fallback?: string): URL | undefined {
	const relays = params.getAll("relay");
	const labels = params.getAll("cloudflare");
	if (relays.length + labels.length > 1) return undefined;
	if (labels.length) {
		if (!DNS_LABEL.test(labels[0])) return undefined;
		return new URL(`https://${labels[0]}.${CLOUDFLARE_RELAY_DOMAIN}`);
	}

	const raw = relays[0] ?? fallback;
	if (!raw || /[?#\\\s\p{Cc}]/u.test(raw)) return undefined;
	// Inspect the original authority and prefix too: URL strips empty
	// credentials and resolves even percent-encoded dot segments.
	const match = /^https?:\/\/[^/@]+(\/.*)?$/i.exec(raw);
	if (!match || !segments(match[1] ?? "")) return undefined;
	try {
		return new URL(raw);
	} catch {
		return undefined;
	}
}

/** Attach credentials only after the selected relay and project are validated. */
export function relay(broadcast: Broadcast, params: URLSearchParams, fallback: string): URL | undefined {
	const url = relayBase(params, fallback);
	if (!url || !broadcast.project || !validSegment(broadcast.project)) return undefined;
	url.pathname = `${url.pathname.replace(/\/+$/, "")}/${encodeURIComponent(broadcast.project)}`;
	const jwt = params.get("jwt");
	if (jwt) url.searchParams.set("jwt", jwt);
	return url;
}
