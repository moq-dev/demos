import { afterEach, expect, test } from "bun:test";
import * as Clock from "@moq/clock";
import { Manual } from "@moq/clock/test";
import * as Moq from "@moq/net";
import { Signal } from "@moq/signals";
import { type Grant, Join, redial } from "./join";
import { Unavailable } from "./relay";

let installed: Clock.Installed | undefined;
let abort: AbortController | undefined;
afterEach(() => {
	abort?.abort();
	installed?.close();
	installed = undefined;
});

// A join over a stand-in connection whose status the test sets, recording every retry with the tokens it would present.
function harness() {
	const retries: (readonly string[])[] = [];
	const connection = {
		url: new Signal<URL | undefined>(undefined),
		status: new Signal<Moq.Connection.Status>("disconnected"),
		error: new Signal<Error | undefined>(undefined),
		retry: () => void retries.push(tokens.peek()),
	};
	const tokens = new Signal<readonly string[]>([]);
	const identity = new Signal<Moq.Path.Valid | undefined>(undefined);
	const wake = new Signal(0);
	const join = new Join({ connection, tokens, identity, wake });
	const urls: (string | undefined)[] = [];
	connection.url.subscribe((url) => urls.push(url?.href));
	return { connection, tokens, identity, wake, join, urls, retries };
}

// A single grant (no `lifetime`, so no renewals) for `room`, as the given identity.
const grant = (room: string, path = "alice"): Grant => ({
	path,
	relay: `https://relay.test/${room}`,
	token: `${room}-token`,
});

// A sign the test settles, standing in for `/room/:room/join`.
function pending() {
	const { promise, resolve, reject } = Promise.withResolvers<Grant>();
	return { sign: () => promise, resolve, reject };
}

// Let the join loop take what the settled sign returned, and the state recompute.
const settle = Clock.yieldNow;

test("a failed join reports its error and never points the connection anywhere", async () => {
	const { connection, join } = harness();
	const room = pending();
	join.start(room.sign, new AbortController().signal);
	await settle();
	expect(join.state.peek()).toEqual({ kind: "pending" });

	room.reject(new Error("Not Found"));
	await settle();
	expect(join.state.peek()).toEqual({ kind: "failed", error: new Error("Not Found") });
	expect(connection.url.peek()).toBeUndefined();
});

test("switching rooms leaves the previous one before the new grant arrives, even if it never does", async () => {
	const { connection, tokens, identity, join } = harness();
	const first = new AbortController();
	join.start(async () => grant("a"), first.signal);
	await settle();
	expect(join.state.peek()).toEqual({ kind: "granted" });
	expect(connection.url.peek()?.href).toBe("https://relay.test/a");
	expect(tokens.peek()).toEqual(["a-token"]);
	expect(identity.peek()).toBe(Moq.Path.from("alice"));

	first.abort();
	const next = pending();
	join.start(next.sign, new AbortController().signal);
	// Synchronously, so nothing more is published to the old room as us.
	expect(connection.url.peek()).toBeUndefined();
	expect(tokens.peek()).toEqual([]);
	expect(identity.peek()).toBeUndefined();
	await settle();
	expect(join.state.peek()).toEqual({ kind: "pending" });

	next.reject(new Error("Forbidden"));
	await settle();
	expect(join.state.peek()).toEqual({ kind: "failed", error: new Error("Forbidden") });
	expect(connection.url.peek()).toBeUndefined();
});

test("an abandoned attempt's late answer changes nothing", async () => {
	const { connection, join } = harness();
	const stale = pending();
	const first = new AbortController();
	join.start(stale.sign, first.signal);
	first.abort();
	join.start(async () => grant("b"), new AbortController().signal);
	await settle();

	stale.reject(new Error("aborted"));
	await settle();
	expect(join.state.peek()).toEqual({ kind: "granted" });
	expect(connection.url.peek()?.href).toBe("https://relay.test/b");
});

test("watching clears the previous identity and stays anonymous on renewal", async () => {
	const clock = new Manual();
	installed = clock.install();
	const { join, tokens, identity } = harness();
	abort = new AbortController();
	join.start(async () => grant("a"));
	await clock.advance(Clock.Duration.ZERO);
	expect(identity.peek()).toBe(Moq.Path.from("alice"));
	let signed = 0;
	join.start(async () => ({ relay: "https://relay.test/a", token: `watch-${++signed}`, lifetime: 10 }), abort.signal);
	await clock.advance(Clock.Duration.ZERO);
	expect(identity.peek()).toBeUndefined();
	await clock.advance(Clock.Duration.secs(5));
	expect(tokens.peek()).toEqual(["watch-2"]);
	expect(identity.peek()).toBeUndefined();
});

test("a renewed token wakes a connection waiting to redial, and only that", async () => {
	const clock = new Manual();
	installed = clock.install();
	const { connection, join, retries } = harness();
	let signed = 0;
	const lifetime = 10;
	const renewal = () => clock.advance(Clock.Duration.secs(lifetime / 2));
	abort = new AbortController();
	join.start(async () => ({ ...grant("a"), token: `token-${++signed}`, lifetime }), abort.signal);
	await clock.advance(Clock.Duration.ZERO);
	expect(join.state.peek()).toEqual({ kind: "granted" });
	// The URL dials by itself.
	expect(retries).toEqual([]);

	for (const status of ["connected", "connecting"] as const) {
		connection.status.set(status);
		await renewal();
	}
	expect(signed).toBe(3);
	expect(retries).toEqual([]);

	connection.status.set("disconnected");
	await renewal();
	// With the new token already in place for the dial to present.
	expect(retries).toEqual([["token-4"]]);
	expect(join.state.peek()).toEqual({ kind: "granted" });
});

test("a retry redials with the grant held, and joins afresh only when that can't help", async () => {
	const { connection, join, retries } = harness();
	let rejoins = 0;
	const rejoin = () => void rejoins++;
	join.start(async () => grant("a"), new AbortController().signal);
	await settle();

	connection.error.set(new Error("connection closed"));
	await settle();
	expect(join.state.peek()).toEqual({ kind: "granted" });
	join.retry(rejoin);
	expect({ retries, rejoins }).toEqual({ retries: [["a-token"]], rejoins: 0 });

	// MoQ's own retry does nothing after this one.
	connection.error.set(new Moq.Errors.RefusedRedirect("the GOAWAY redirect leaves the current host"));
	join.retry(rejoin);
	expect({ retries: retries.length, rejoins }).toEqual({ retries: 1, rejoins: 1 });

	connection.error.set(undefined);
	const refused = pending();
	join.start(refused.sign, new AbortController().signal);
	refused.reject(new Error("Forbidden"));
	await settle();
	join.retry(rejoin);
	expect({ retries: retries.length, rejoins }).toEqual({ retries: 1, rejoins: 2 });
});

test("retrying after an expired or unauthorized session re-signs in place, falling back to rejoin only if refused", async () => {
	const clock = new Manual();
	installed = clock.install();
	for (const code of [Moq.SessionCode.Expired, Moq.SessionCode.Unauthorized]) {
		const { connection, tokens, identity, join, retries, urls } = harness();
		let rejoins = 0;
		const rejoin = () => void rejoins++;
		let signed = 0;
		let next: ReturnType<typeof pending> | undefined;
		abort = new AbortController();
		join.start((signal) => {
			signed++;
			if (signed === 1) return Promise.resolve({ ...grant("a"), token: "token-1", lifetime: 600 });
			const deferred = pending();
			next = deferred;
			signal.addEventListener("abort", () => deferred.reject(new Error("aborted")), { once: true });
			return deferred.sign();
		}, abort.signal);
		await clock.advance(Clock.Duration.secs(5));
		expect(join.state.peek()).toEqual({ kind: "granted" });
		expect(tokens.peek()).toEqual(["token-1"]);

		// Token is far younger than half-lifetime (5s < 300s), yet retry forces a re-sign in place.
		connection.status.set("disconnected");
		connection.error.set(new Moq.Errors.Session(code));
		join.retry(rejoin);
		// Duplicate click while re-sign is in flight does not start a second sign.
		join.retry(rejoin);
		expect(signed).toBe(2);
		expect(rejoins).toBe(0);
		// Live room state and credentials stay intact while re-signing.
		expect(join.state.peek()).toEqual({ kind: "granted" });
		expect(connection.url.peek()?.href).toBe("https://relay.test/a");
		expect(identity.peek()).toBe(Moq.Path.from("alice"));
		expect(retries).toEqual([]);

		next?.resolve({ ...grant("a"), token: "token-2", lifetime: 600 });
		await clock.advance(Clock.Duration.ZERO);
		expect(tokens.peek()).toEqual(["token-2"]);
		expect(retries).toEqual([["token-2"]]);
		expect(rejoins).toBe(0);
		expect(new Set(urls)).toEqual(new Set(["https://relay.test/a"]));

		// A non-auth session error redials without re-signing.
		connection.error.set(new Moq.Errors.Session(Moq.SessionCode.Timeout));
		join.retry(rejoin);
		expect(signed).toBe(2);
		expect(retries).toEqual([["token-2"], ["token-2"]]);

		// If a forced re-sign itself is refused, fall back to rejoin().
		connection.error.set(new Moq.Errors.Session(code));
		join.retry(rejoin);
		expect(signed).toBe(3);
		next?.reject(new Error("Forbidden"));
		await clock.advance(Clock.Duration.ZERO);
		expect(rejoins).toBe(1);
		abort.abort();
	}
});

test("retrying while the Worker is unavailable keeps the grant and re-signs until it answers", async () => {
	const clock = new Manual();
	installed = clock.install();
	const { connection, tokens, join, retries } = harness();
	let rejoins = 0;
	const answers: (Grant | Error)[] = [
		{ ...grant("a"), token: "token-1", lifetime: 600 },
		new Unavailable("offline"),
		new Unavailable("HTTP 503"),
		{ ...grant("a"), token: "token-2", lifetime: 600 },
		new Unavailable("offline"),
		new Error("Forbidden"),
	];
	abort = new AbortController();
	join.start(async () => {
		const next = answers.shift();
		if (!next) throw new Error("unscripted sign");
		if (next instanceof Error) throw next;
		return next;
	}, abort.signal);
	await clock.advance(Clock.Duration.ZERO);

	connection.error.set(new Moq.Errors.Session(Moq.SessionCode.Expired));
	join.retry(() => void rejoins++);
	await clock.advance(Clock.Duration.ZERO);
	expect(answers.length).toBe(4);
	expect(join.state.peek()).toEqual({ kind: "granted" });
	expect(connection.url.peek()?.href).toBe("https://relay.test/a");

	// The backoff is 1 s, then 2 s, which another click cuts short.
	await clock.advance(Clock.Duration.secs(1));
	expect(answers.length).toBe(3);
	join.retry(() => void rejoins++);
	await clock.advance(Clock.Duration.ZERO);
	expect(tokens.peek()).toEqual(["token-2"]);
	expect(retries).toEqual([["token-2"]]);
	expect(rejoins).toBe(0);

	// A refusal still rejoins, even after an outage.
	join.retry(() => void rejoins++);
	await clock.advance(Clock.Duration.secs(1));
	expect(answers.length).toBe(0);
	expect(rejoins).toBe(1);
});

test("a wake after a sleep replaces the expired token without redialing", async () => {
	const clock = new Manual();
	const installed = clock.install();
	try {
		const { tokens, wake, join, urls } = harness();
		let signed = 0;
		const abort = new AbortController();
		join.start(async () => ({ ...grant("a"), token: `token-${++signed}`, lifetime: 600 }), abort.signal);
		await clock.advance(Clock.Duration.secs(5));
		expect(tokens.peek()).toEqual(["token-1"]);

		clock.suspend(Clock.Duration.secs(60 * 60));
		wake.set(1);
		await clock.advance(Clock.Duration.ZERO);
		expect(tokens.peek()).toEqual(["token-2"]);
		// Never cleared, and the connection only redials for a different href.
		expect(new Set(urls)).toEqual(new Set(["https://relay.test/a"]));
		abort.abort();
	} finally {
		installed.close();
	}
});

test("starting again cancels the last signer and ignores a late success", async () => {
	const { join, tokens, identity } = harness();
	const stale = pending();
	let signal: AbortSignal | undefined;
	join.start((active) => {
		signal = active;
		return stale.sign();
	});
	join.start(async () => grant("b", "bob"));
	expect(signal?.aborted).toBe(true);
	stale.resolve(grant("a"));
	await settle();
	expect(tokens.peek()).toEqual(["b-token"]);
	expect(identity.peek()).toBe(Moq.Path.from("bob"));
});

test("replacing or closing a join retires its renewal loop and credentials", async () => {
	const clock = new Manual();
	installed = clock.install();
	const { join, connection, tokens, identity } = harness();
	const calls: string[] = [];
	const sign = (room: string) => async () => {
		calls.push(room);
		return { ...grant(room), lifetime: 10 };
	};
	join.start(sign("a"));
	await clock.advance(Clock.Duration.ZERO);
	join.start(sign("b"));
	await clock.advance(Clock.Duration.secs(5));
	expect(calls).toEqual(["a", "b", "b"]);
	join.close();
	join.close();
	expect(connection.url.peek()).toBeUndefined();
	expect(tokens.peek()).toEqual([]);
	expect(identity.peek()).toBeUndefined();
	expect(join.state.peek().kind).toBe("pending");
	await clock.advance(Clock.Duration.secs(10));
	expect(calls).toEqual(["a", "b", "b"]);
});

test("an external abort clears the grant and an already aborted signal never signs", async () => {
	const { join, tokens, identity } = harness();
	const controller = new AbortController();
	let calls = 0;
	const sign = async () => grant(String(++calls));
	join.start(sign, controller.signal);
	await settle();
	expect(tokens.peek()).toEqual(["1-token"]);
	controller.abort();
	expect(tokens.peek()).toEqual([]);
	expect(identity.peek()).toBeUndefined();
	join.start(sign, controller.signal);
	await settle();
	expect(calls).toBe(1);
});

test("a fallback redial only re-enables an open connection", async () => {
	for (const close of [true, false]) {
		const connection = new Moq.Connection();
		try {
			redial(connection);
			expect(connection.enabled.peek()).toBe(false);
			if (close) connection.close();
			await settle();
			expect(connection.enabled.peek()).toBe(!close);
		} finally {
			connection.close();
		}
	}
});
