import { renderSVG } from "uqr";
import * as Broadcast from "./broadcast";
import * as Try from "./try";

/**
 * The public watch URL for a private try broadcast, or undefined when moq.watch
 * can't mint its own subscribe token for it.
 *
 * The publisher's params decide only whether there is a link. They hold its
 * publish token, so none of them are ever copied into the URL.
 */
export function url(broadcast: Broadcast.Broadcast, params: URLSearchParams, site: string): URL | undefined {
	if (!Try.isBroadcast(broadcast) || params.has("relay") || params.has("cloudflare")) return undefined;
	return new URL(Broadcast.path(broadcast), site);
}

/** A QR code for a URL as SVG markup: dark on light with the 4-module quiet zone scanners expect. */
export function qr(url: URL): string {
	return renderSVG(url.href, { ecc: "M", border: 4, pixelSize: 1, blackColor: "#06121f", whiteColor: "#fff" });
}
