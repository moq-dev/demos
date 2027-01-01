import * as Moq from "@moq/net";
import type { BorrowedConnection } from "../ui/src/embed.ts";

/** A page's connection to lend an element: connected, with `origin` standing in for the relay. */
export function lend(): { connection: Moq.Connection; origin: Moq.Origin.Producer } {
	const origin = new Moq.Origin.Producer();
	const forbidden = () => {
		throw new Error("The player tried to control the page's connection");
	};
	const url = new Moq.Signals.Signal<URL | undefined>(new URL("https://relay.example.com/kit"));
	const connection: BorrowedConnection & Pick<Moq.Connection, "url" | "enabled" | "close"> = {
		origin: new Moq.Signals.Signal<Moq.Origin.Table | undefined>(origin),
		status: new Moq.Signals.Signal<Moq.Connection.Status>("connected"),
		error: new Moq.Signals.Signal<Error | undefined>(undefined),
		transport: new Moq.Signals.Signal<Moq.Connection.Transport | undefined>("webtransport"),
		liveness: new Moq.Signals.Signal(undefined),
		sample: new Moq.Signals.Signal(undefined),
		stats: async () => undefined,
		probe: new Moq.Signals.Signal(undefined),
		viewers: new Moq.Signals.Signal(undefined),
		allocator: new Moq.Signals.Signal(undefined),
		url: Object.assign(url, { set: forbidden }),
		enabled: Object.assign(new Moq.Signals.Signal(true), { set: forbidden }),
		close: forbidden,
		announced: (prefix, options) => origin.announced(prefix, options),
	};
	return { connection: connection as Moq.Connection, origin };
}
