import { Instant, now } from "@moq/clock";

/** Milliseconds on the installed clock. The host clock shares its origin with `requestAnimationFrame` timestamps. */
export function nowMs(): number {
	return now().since(Instant.ZERO).asMillis();
}
