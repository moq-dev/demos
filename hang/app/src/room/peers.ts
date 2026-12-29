import type { Signal } from "@moq/signals";
import type { Position, Request } from "./metadata";

/** The window moves a local broadcast asks remote peers to make, keyed by each peer's handle. */
export type Moves = Record<string, Request> | undefined;

/** Ask the peer at `handle` to move `to`, keeping the moves asked of other peers. */
export function request(moves: Signal<Moves>, handle: string, to: Position) {
	// Random, since a peer echoes the moves of every requester in one list.
	const id = Math.random().toString(36).substring(2, 15);
	// Copy, since the caller may keep mutating its position while dragging.
	moves.update((prev) => ({ ...prev, [handle]: { ...to, id } }));
}

/** Only the current move's ID confirms it, even if the peer is already where we asked. */
export function settle(moves: Signal<Moves>, handle: string, applied: readonly string[] | undefined) {
	const asked = moves.peek()?.[handle];
	if (asked && applied?.includes(asked.id)) drop(moves, handle);
}

/** Stop asking the peer with `handle` to move, such as when it leaves, returning whether a move was pending. */
export function drop(moves: Signal<Moves>, handle: string): boolean {
	const prev = moves.peek();
	if (!prev || !(handle in prev)) return false;
	const { [handle]: _, ...rest } = prev;
	moves.set(Object.keys(rest).length > 0 ? rest : undefined);
	return true;
}

/** Applies the moves one remote peer asks of one local window, echoing the ID of the one it applied. */
export class Inbox {
	#window: { position: Signal<Position | undefined>; applied: Signal<string[] | undefined> };
	#echoed: string | undefined;

	constructor(window: { position: Signal<Position | undefined>; applied: Signal<string[] | undefined> }) {
		this.#window = window;
	}

	/** Apply the peer's current request unless it was already applied, or stop echoing once it's gone. */
	receive(request: Request | undefined) {
		if (request && request.id !== this.#echoed) {
			const { id: _, ...to } = request;
			this.#window.position.update((prev) => ({ ...prev, ...to }));
		}
		this.#echo(request?.id);
	}

	close() {
		this.#echo(undefined);
	}

	#echo(id: string | undefined) {
		const prev = this.#echoed;
		if (id === prev) return;
		this.#echoed = id;

		this.#window.applied.update((applied) => {
			const next = [...(applied ?? [])];
			const index = prev === undefined ? -1 : next.indexOf(prev);
			if (index >= 0) next.splice(index, 1);
			if (id !== undefined) next.push(id);
			return next;
		});
	}
}
