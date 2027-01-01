import * as Moq from "@moq/net";

/** The part of a connection a player can use, whoever owns it. */
export interface BorrowedConnection
	extends Pick<
		Moq.Connection,
		| "status"
		| "error"
		| "origin"
		| "transport"
		| "liveness"
		| "sample"
		| "stats"
		| "probe"
		| "viewers"
		| "allocator"
		| "announced"
	> {
	readonly url: Moq.Signals.Getter<URL | undefined>;
}

/** Create the same read-only view for a connection owned by a session. */
export function borrow(connection: Moq.Connection): BorrowedConnection {
	// A Getter may be a writable Signal at runtime. Derived exposes only reads, and each URL
	// is a copy so even editing its pathname or searchParams cannot retarget the page.
	const read = <T>(source: Moq.Signals.Getter<T>) => new Moq.Signals.Derived([source], (value) => value);
	return Object.freeze({
		url: new Moq.Signals.Derived([connection.url], (url) => url && new URL(url)),
		status: read(connection.status),
		error: read(connection.error),
		origin: read(connection.origin),
		probe: read(connection.probe),
		transport: read(connection.transport),
		liveness: read(connection.liveness),
		sample: read(connection.sample),
		stats: connection.stats.bind(connection),
		viewers: read(connection.viewers),
		allocator: read(connection.allocator),
		announced: connection.announced.bind(connection),
	});
}
