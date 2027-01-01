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

/** One room session at a time: each {@link start} retires the previous session before awaiting a new grant. */
export class Join {
	#props: JoinProps;
	#attempt?: AbortController;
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
		active.addEventListener("abort", () => this.#clear(), { once: true });

		this.#run(() => sign(active), active).catch((err: unknown) => {
			if (active.aborted) return;
			console.error("Failed to join room", err);
			this.#clear();
			this.#state.set({ kind: "failed", error: err instanceof Error ? err : new Error(String(err)) });
		});
	}

	close(): void {
		this.#attempt?.abort();
		this.#attempt = undefined;
		this.#clear();
	}

	#clear(): void {
		const { connection, tokens, identity } = this.#props;
		connection.url.set(undefined);
		tokens.set([]);
		identity.set(undefined);
		this.#state.set({ kind: "pending" });
	}

	/** Dial again with the grant already held, or call `rejoin` to {@link start} afresh when that can't help. */
	retry(rejoin: () => void): void {
		const { connection } = this.#props;
		// A relay that left by naming a host we won't follow is one MoQ never redials until the URL is set anew.
		const refused = connection.error.peek() instanceof Moq.Errors.RefusedRedirect;
		if (this.#state.peek().kind === "failed" || refused) rejoin();
		else redial(connection);
	}

	async #run(sign: () => Promise<Grant>, signal: AbortSignal): Promise<void> {
		const { connection, tokens, identity, wake } = this.#props;
		let granted = false;
		for await (const grant of Relay.renew(sign, signal, wake)) {
			if (signal.aborted) return;
			// The identity before the URL, so the new room never sees us as the previous one. The token
			// before the URL too, so the dial the URL starts presents it.
			identity.set(grant.path === undefined ? undefined : Moq.Path.from(grant.path));
			tokens.set([grant.token]);
			connection.url.set(new URL(grant.relay));

			// A dial the last token failed, such as by expiring, needn't wait out its backoff.
			if (granted && connection.status.peek() === "disconnected") redial(connection);

			if (!granted) this.#state.set({ kind: "granted" });
			granted = true;
		}
	}
}
