import { expect, test } from "bun:test";
import { Signal } from "@moq/signals";
import type { Position } from "./metadata";
import * as Peers from "./peers";

const at = (x: number, y: number) => ({ x, y, s: 1 });

const idOf = (moves: Signal<Peers.Moves>, handle: string) => {
	const id = moves.peek()?.[handle]?.id;
	if (id === undefined) throw new Error(`no move asked of ${handle}`);
	return id;
};

test("settling one peer keeps the moves asked of others", () => {
	const moves = new Signal<Peers.Moves>(undefined);
	Peers.request(moves, "a", at(0.1, 0.1));
	Peers.request(moves, "b", at(0.2, 0.2));
	expect(moves.peek()).toMatchObject({ a: at(0.1, 0.1), b: at(0.2, 0.2) });
	const a = idOf(moves, "a");
	const b = idOf(moves, "b");
	expect(a).not.toBe(b);

	Peers.settle(moves, "a", [b]);
	expect(idOf(moves, "a")).toBe(a);
	Peers.settle(moves, "a", [b, a]);
	expect(moves.peek()).toEqual({ b: { ...at(0.2, 0.2), id: b } });
	Peers.settle(moves, "b", [b]);
	expect(moves.peek()).toBeUndefined();
});

test("a later drag replaces the move and only its own echo settles it", () => {
	const moves = new Signal<Peers.Moves>(undefined);
	const position = at(0.1, 0.1);
	Peers.request(moves, "a", position);
	const first = idOf(moves, "a");

	// The caller keeps mutating its position while dragging.
	position.x = 0.4;
	expect(moves.peek()?.a.x).toBe(0.1);
	Peers.request(moves, "a", position);
	const second = idOf(moves, "a");

	Peers.settle(moves, "a", undefined);
	Peers.settle(moves, "a", []);
	Peers.settle(moves, "a", [first]);
	expect(moves.peek()?.a).toEqual({ ...position, id: second });
	Peers.settle(moves, "a", [second]);
	expect(moves.peek()).toBeUndefined();
});

test("dropping a peer reports whether a move was still pending, so a lock can undo it", () => {
	const moves = new Signal<Peers.Moves>(undefined);
	Peers.request(moves, "a", at(0.1, 0.1));
	Peers.settle(moves, "a", [idOf(moves, "a")]);
	expect(Peers.drop(moves, "a")).toBe(false);

	Peers.request(moves, "a", at(0.2, 0.2));
	expect(Peers.drop(moves, "a")).toBe(true);
	expect(Peers.drop(moves, "a")).toBe(false);
	expect(moves.peek()).toBeUndefined();
});

test("the inbox applies each move once and echoes it until the request goes away", () => {
	const window = {
		position: new Signal<Position | undefined>({ x: 0, y: 0, s: 1 }),
		applied: new Signal<string[] | undefined>(["another-peer"]),
	};
	const inbox = new Peers.Inbox(window);

	inbox.receive({ x: 0.5, y: 0.5, s: 4, id: "m1" });
	expect(window.position.peek()).toEqual({ x: 0.5, y: 0.5, s: 1 });
	expect(window.applied.peek()).toEqual(["another-peer", "m1"]);

	// The requester republishing for another peer must not replay a move we since overrode.
	window.position.set({ x: 0.9, y: 0.9, s: 1 });
	inbox.receive({ x: 0.5, y: 0.5, s: 4, id: "m1" });
	expect(window.position.peek()).toEqual({ x: 0.9, y: 0.9, s: 1 });

	// A newer move replaces the echo.
	inbox.receive({ x: 0.2, y: 0.2, id: "m2" });
	expect(window.position.peek()).toMatchObject({ x: 0.2, y: 0.2 });
	expect(window.applied.peek()).toEqual(["another-peer", "m2"]);

	inbox.receive(undefined);
	expect(window.applied.peek()).toEqual(["another-peer"]);

	inbox.receive({ x: 0.3, y: 0.3, id: "m3" });
	inbox.close();
	inbox.close();
	expect(window.applied.peek()).toEqual(["another-peer"]);
});

test("a prototype name is only pending while it has its own request", () => {
	const moves = new Signal<Peers.Moves>({ peer: { id: "keep" } });
	for (const key of ["constructor", "toString", "__proto__"]) {
		expect(Peers.pending(moves.peek(), key)).toBeUndefined();
		expect(Peers.drop(moves, key)).toBe(false);
		Peers.request(moves, key, { x: 0.2 });
		const request = Peers.pending(moves.peek(), key);
		expect(request?.x).toBe(0.2);
		Peers.settle(moves, key, [idOf(moves, key)]);
		expect(moves.peek()).toEqual({ peer: { id: "keep" } });
	}
});
