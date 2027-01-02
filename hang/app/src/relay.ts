import * as Clock from "@moq/clock";
import { type Getter, race, Signal } from "@moq/signals";

// The waits between failed renewals: doubling from the first up to the last, which bounds how long a participant
// whose token expired stays out once the Worker answers again. The connection redials about twice as often.
const RETRY_MIN = Clock.Duration.secs(1);
const RETRY_MAX = Clock.Duration.secs(10);

// How often a wait checks whether the host slept, since timers and the monotonic clock may both stop
// while it does. About as long as the relay's QUIC idle timeout takes to drop a session that slept.
const SLEEP_CHECK = Clock.Duration.secs(10);

/** The Worker couldn't answer, such as while we're offline, rather than refusing us. Asking again may work. */
export class Unavailable extends Error {
	override name = "Unavailable";
}

/**
 * Yield each grant `sign` returns until `signal` aborts, asking for the next once half of the latest
 * one's `lifetime` seconds passed; a grant without one ends the renewals. The other half covers a
 * hidden tab, whose timers a browser may hold back by a minute, and a Worker outage. A failed renewal is
 * retried with backoff until one succeeds, even past the token's expiry, as the connection keeps
 * redialing and takes up a new token once there is one. A failed first sign throws, unless we already hold
 * a grant (`held`) and the Worker was only {@link Unavailable}. An invalid lifetime always throws.
 *
 * Each change of `wake`, as when the page returns from a sleep or comes back online, checks at once whether
 * a renewal is due, and ends the wait after a failed one.
 */
export async function* renew<T extends { lifetime?: number }>(
	sign: () => Promise<T>,
	signal: AbortSignal,
	wake: Getter<number> = new Signal(0),
	held = false,
): AsyncGenerator<T, void, undefined> {
	let signed = false;
	let retry = RETRY_MIN;
	while (!signal.aborted) {
		// Counted from before the request, so never later than the Worker's own count.
		const start = { now: Clock.now(), wall: Clock.wall() };
		const woken = wake.peek();
		let grant: T | undefined;
		let wait = retry;
		try {
			grant = await sign();
		} catch (err) {
			if (signal.aborted) return;
			if (!signed && !(held && err instanceof Unavailable)) throw err;
			console.warn("failed to renew the relay token, retrying", err);
			// From the failure, as the request may have taken a while to fail.
			start.now = Clock.now();
			start.wall = Clock.wall();
			retry = retry.mul(2).min(RETRY_MAX);
		}

		if (signal.aborted) return;
		if (grant) {
			const { lifetime } = grant;
			if (lifetime === undefined) {
				yield grant;
				return;
			}
			if (!Number.isFinite(lifetime) || lifetime <= 0) throw new Error("Invalid grant lifetime");
			wait = Clock.Duration.secs(lifetime).div(2);
			if (wait.isZero()) throw new Error("Grant lifetime is too short to renew");
			signed = true;
			retry = RETRY_MIN;
			yield grant;
		}

		try {
			for (;;) {
				// Compared to before the request, so a wake while it was failing counts too.
				if (!grant && wake.peek() !== woken) {
					retry = RETRY_MIN;
					break;
				}
				// The wall clock counts time asleep, and the monotonic one ignores the wall being set back.
				const passed = Clock.now().since(start.now).max(Clock.wall().since(start.wall));
				const left = wait.saturatingSub(passed);
				if (left.isZero()) break;
				await race([Clock.sleep(left.min(SLEEP_CHECK), { signal }), Signal.race(wake)]);
			}
		} catch {
			return;
		}
	}
}
