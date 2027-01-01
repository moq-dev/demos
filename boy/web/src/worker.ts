// Cloudflare Worker for rom.moq.dev - serves Game Boy and NES ROMs from R2.

// Only the read side of the binding. Failed get preconditions return metadata alone.
interface Metadata {
	size: number;
	httpEtag: string;
	// biome-ignore lint/style/noRestrictedGlobals: R2 supplies this HTTP timestamp, no clock read.
	uploaded: Date;
	body?: ReadableStream<Uint8Array>;
}

interface Env {
	ROM: {
		head(key: string): Promise<Metadata | null>;
		get(key: string, options: { onlyIf: Headers }): Promise<Metadata | null>;
	};
}

function romKey(url: string): string | undefined {
	// Inspect the supplied path before URL parsing can collapse dot segments.
	const raw = /^https?:\/\/[^/?#\\]+\/([^/?#]+)(?:[?#]|$)/.exec(url)?.[1];
	if (!raw) return;
	try {
		const key = decodeURIComponent(raw);
		if (/[/\\%]/.test(key) || Array.from(key).some((c) => c < " " || c === "\x7f")) return;
		if (/^.+\.(gbc?|nes)$/i.test(key)) return key;
	} catch {
		// Malformed escape or UTF-8.
	}
}

function httpDate(value: string) {
	// biome-ignore lint/style/noRestrictedGlobals: parse an HTTP date without reading the clock.
	return Date.parse(value);
}

// HEAD has no R2 onlyIf option. Use the same validators for it and
// distinguish a failed precondition (412) from a cache hit (304) on GET.
function conditionalStatus(headers: Headers, object: Metadata): number {
	const match = headers.get("If-Match");
	const unmodified = headers.get("If-Unmodified-Since");
	const modifiedAt = Math.floor(object.uploaded.getTime() / 1000) * 1000;
	if (match !== null) {
		if (match !== "*" && !match.split(",").some((tag) => tag.trim() === object.httpEtag)) return 412;
	} else if (unmodified && modifiedAt > httpDate(unmodified)) {
		return 412;
	}

	const none = headers.get("If-None-Match");
	if (none !== null) {
		if (none === "*" || none.split(",").some((tag) => tag.trim().replace(/^W\//, "") === object.httpEtag)) return 304;
	} else {
		const modified = headers.get("If-Modified-Since");
		if (modified && modifiedAt <= httpDate(modified)) return 304;
	}
	return 200;
}

export default {
	async fetch(request: Request, env: Env): Promise<Response> {
		const headers = new Headers({ "X-Content-Type-Options": "nosniff" });
		const head = request.method === "HEAD";
		if (!head && request.method !== "GET") {
			headers.set("Allow", "GET, HEAD");
			return new Response(null, { status: 405, headers });
		}

		const key = romKey(request.url);
		if (!key) return new Response(null, { status: 404, headers });

		const object = head ? await env.ROM.head(key) : await env.ROM.get(key, { onlyIf: request.headers });
		if (!object) return new Response(null, { status: 404, headers });

		headers.set("ETag", object.httpEtag);
		headers.set("Last-Modified", object.uploaded.toUTCString());
		const status = conditionalStatus(request.headers, object);
		const { body } = object;
		if (status !== 200) await body?.cancel();
		if (status === 412) return new Response(null, { status, headers });

		headers.set("Cache-Control", "public, max-age=2592000");
		if (status === 304 || (!head && !body)) return new Response(null, { status: 304, headers });
		headers.set(
			"Content-Type",
			key.toLowerCase().endsWith(".nes") ? "application/x-nes-rom" : "application/octet-stream",
		);
		headers.set("Content-Length", object.size.toString());
		return new Response(body, { headers });
	},
};
