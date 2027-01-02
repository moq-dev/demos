import { yieldNow } from "@moq/clock";
import * as Moq from "@moq/net";
import { type Getter, Signal } from "@moq/signals";
import type * as Protocol from "./protocol";
import * as Relay from "./relay";

/** The relay grant `/join` or `/watch` returns, with `lifetime` optional for non-renewing grants. */
export type Grant = Omit<Protocol.Grant, "lifetime"> & { lifetime?: number };

/** Where the active join attempt stands: awaiting its grant, holding one, or refused one. */
type State = { kind: "pending" } | { kind: "granted" } | { kind: "failed"; error: Error };

/** What a join drives: the room connection, the tokens it presents, and the identity we publish as. */
interface JoinProps {
	connection: Pick<Moq.Connection, "url" | "status" | "error"> & {
		enabled?: Signal<boolean>;
		closed?: Moq.Connection["closed"];
		retry?: () => void;
	};
	tokens: Signal<readonly string[]>;
	identity: Signal<Moq.Path.Valid | undefined>;
	/** Changes when a renewal may be overdue, see {@link Relay.renew}. */
	wake?: Getter<number>;
}

export function redial(connection: Pick<JoinProps["connection"], "retry" | "enabled" | "closed">): void {
	if (connection.retry) {
		connection.retry();
	} else if (connection.enabled?.peek()) {
		// A failed dial resets only after MoQ sees the handle disabled. In one turn the signal
		// would coalesce the off/on pair and leave the failed URL in place.
		const { enabled } = connection;
		enabled.set(false);
		void yieldNow().then(() => {
			if (connection.closed?.peek() === undefined) enabled.set(true);
		});
	}
}

function isAuthSessionError(error: Error | undefined): boolean {
	return (
		error instanceof Moq.Errors.Session &&
		(error.code === Moq.SessionCode.Expired || error.code === Moq.SessionCode.Unauthorized)
	);
}

/** One room session at a time: each {@link start} retires the previous session before awaiting a new grant. */
export class Join {
	#props: JoinProps;
	#attempt?: AbortController;
	#active?: AbortSignal;
	#sign?: (signal: AbortSignal) => Promise<Grant>;
	#loop?: AbortController;
	#resigning = false;
	// Whether the loop awaits the Worker, rather than its next turn to ask.
	#signing = false;
	#state = new Signal<State>({ kind: "pending" });

	/** The active attempt's state. A grant outlives a dial that gives up, which {@link retry} repeats. */
	readonly state: Getter<State> = this.#state;

	constructor(props: JoinProps) {
		this.#props = props;
	}

	/** Leave the current room, then join with each grant until aborted, closed, or superseded. */
	start(sign: (signal: AbortSignal) => Promise<Grant>, signal?: AbortSignal): void {
		this.close();
		if (signal?.aborted) return;
		this.#attempt = new AbortController();
		const active = signal ? AbortSignal.any([signal, this.#attempt.signal]) : this.#attempt.signal;
		this.#active = active;
		this.#sign = sign;
		active.addEventListener("abort", () => this.#clear(), { once: true });

		this.#launch(false);
	}

	close(): void {
		this.#loop?.abort();
		this.#loop = undefined;
		this.#attempt?.abort();
		this.#attempt = undefined;
		this.#active = undefined;
		this.#sign = undefined;
		this.#clear();
	}

	#clear(): void {
		this.#resigning = false;
		this.#signing = false;
		const { connection, tokens, identity } = this.#props;
		connection.url.set(undefined);
		tokens.set([]);
		identity.set(undefined);
		this.#state.set({ kind: "pending" });
	}

	/** Dial again with the grant already held, re-sign in place after an auth rejection, or call `rejoin` when that can't help. */
	retry(rejoin: () => void): void {
		const { connection } = this.#props;
		const error = connection.error.peek();
		// A relay that left by naming a host we won't follow is one MoQ never redials until the URL is set anew.
		const refused = error instanceof Moq.Errors.RefusedRedirect;
		if (this.#state.peek().kind === "failed" || refused) {
			rejoin();
		} else if (this.#state.peek().kind === "granted" && isAuthSessionError(error)) {
			// Ask now rather than wait out the backoff, unless an answer is already on its way.
			if (!this.#resigning || !this.#signing) this.#launch(true, rejoin);
		} else {
			redial(connection);
		}
	}

	#launch(resign: boolean, onRefused?: () => void): void {
		const active = this.#active;
		const sign = this.#sign;
		if (!active || active.aborted || !sign) return;

		this.#loop?.abort();
		const loop = new AbortController();
		this.#loop = loop;
		const signal = AbortSignal.any([active, loop.signal]);
		let pendingResign = resign;
		if (resign) this.#resigning = true;

		this.#run(
			async () => {
				this.#signing = true;
				try {
					return await sign(signal);
				} finally {
					if (this.#loop === loop) this.#signing = false;
				}
			},
			signal,
			resign,
			() => {
				pendingResign = false;
				if (this.#loop === loop) this.#resigning = false;
			},
		)
			.catch((err: unknown) => {
				if (signal.aborted) return;
				if (pendingResign) {
					if (this.#loop === loop) this.#resigning = false;
					onRefused?.();
					return;
				}
				console.error("Failed to join room", err);
				this.#clear();
				this.#state.set({ kind: "failed", error: err instanceof Error ? err : new Error(String(err)) });
			})
			.finally(() => {
				if (this.#loop === loop) this.#resigning = false;
			});
	}

	async #run(sign: () => Promise<Grant>, signal: AbortSignal, resign: boolean, onApplied: () => void): Promise<void> {
		const { connection, tokens, identity, wake } = this.#props;
		let granted = resign;
		let forced = resign;
		for await (const grant of Relay.renew(sign, signal, wake, resign)) {
			if (signal.aborted) return;
			onApplied();
			// The identity before the URL, so the new room never sees us as the previous one. The token
			// before the URL too, so the dial the URL starts presents it.
			identity.set(grant.path === undefined ? undefined : Moq.Path.from(grant.path));
			tokens.set([grant.token]);
			connection.url.set(new URL(grant.relay));

			// A dial the last token failed, such as by expiring, needn't wait out its backoff.
			if (granted && (forced || connection.status.peek() === "disconnected")) redial(connection);
			forced = false;

			if (!granted) this.#state.set({ kind: "granted" });
			granted = true;
		}
	}
}
