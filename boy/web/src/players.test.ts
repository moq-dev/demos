import { expect, test } from "bun:test";
import { players } from "./players.ts";
import { GameStatusSchema } from "./schemas.ts";

test("count idle players but show only remote holds, including simultaneous presses", () => {
	const status = GameStatusSchema.parse({
		buttons: ["left", "a", "b", "start"],
		latency: { self: [], one: [], two: [], idle: [] },
		inputs: { self: ["a", "b"], one: ["left", "a"], two: ["a", "start"] },
	});
	const view = players(status, "self", ["a", "select"]);
	expect(view.total).toBe(4);
	expect(view.others).toBe(3);
	const [one, two] = view.remote;
	expect(view.remote.map((p) => p.id)).toEqual(["one", "two"]);
	expect(one.buttons).toEqual(["left", "a"]);
	expect(one.color).not.toBe(two.color);
	expect(view.button("a")).toMatchObject({ selfPressed: true, otherPlayers: [one, two] });
	expect(view.button("left")).toMatchObject({ selfPressed: false, otherPlayers: [one] });
	expect(view.button("select").selfPressed).toBe(true);
	// The server still echoes our B after local release.
	expect(view.button("b")).toEqual({ selfPressed: false, otherPlayers: [], combined: false });

	const spectator = players({ ...status, inputs: { two: ["left"] } }, undefined, []);
	expect(spectator.others).toBe(4);
	expect(spectator.remote).toEqual([{ ...two, buttons: ["left"] }]);
});

test("legacy union is never attributed to a remote player, even on a delayed release", () => {
	const status = GameStatusSchema.parse({ buttons: ["a"], latency: { self: [] } });
	const solo = players(status, "self", []);
	expect(solo.others).toBe(0);
	expect(solo.remote).toEqual([]);
	expect(solo.button("a")).toEqual({ selfPressed: false, otherPlayers: [], combined: false });

	const shared = players({ ...status, latency: { self: [], one: [] } }, "self", ["b"]);
	expect(shared.others).toBe(1);
	expect(shared.button("a")).toEqual({ selfPressed: false, otherPlayers: [], combined: true });
	expect(shared.button("b").selfPressed).toBe(true);
});

test("local presses are immediate before status or viewer registration", () => {
	const local = players(undefined, undefined, ["up"]);
	expect(local.total).toBe(0);
	expect(local.others).toBe(0);
	expect(local.button("up").selfPressed).toBe(true);
	expect(players({ buttons: [], latency: { one: [] }, inputs: {} }, "pending", []).others).toBe(1);
});

test("reactivation keeps visible holds from retired local routes out of remote controls", () => {
	const stale = { buttons: ["a"], latency: { first: [] }, inputs: { first: ["a"] } };
	const first = players(stale, "first", ["a"]);
	const resumed = players(stale, "second", [], first.localIds);
	expect(resumed.others).toBe(0);
	expect(resumed.remote).toEqual([]);

	const overlap = {
		buttons: ["a", "b"],
		latency: { first: [], second: [], friend: [] },
		inputs: { first: ["a"], second: ["b"], friend: ["a"] },
	};
	const shared = players(overlap, "third", ["a"], resumed.localIds);
	expect(shared.total).toBe(2);
	expect(shared.others).toBe(1);
	expect(shared.button("a").otherPlayers.map((p) => p.id)).toEqual(["friend"]);
	expect(shared.button("b").otherPlayers).toEqual([]);

	const cleared = players({ buttons: [], latency: {} }, "third", [], shared.localIds);
	expect(players(stale, "third", [], cleared.localIds).others).toBe(1);
});

test("each controller has its own players, and only its holds mark this viewer's buttons", () => {
	const status = GameStatusSchema.parse({
		buttons: ["left", "a"],
		inputs: { self: ["a"], one: ["a"], two: ["left"] },
		controllers: 2,
		slots: { "0": { self: ["a"], one: ["a"] }, "1": { two: ["left"], idle: [] } },
		latency: { self: [], one: [], two: [], idle: [] },
	});
	const first = players(status, "self", ["a"], undefined, 0);
	expect([first.count(0), first.count(1), first.count(2)]).toEqual([2, 2, 0]);
	expect(first.remote.map(({ id, controller }) => [id, controller])).toEqual([
		["one", 0],
		["two", 1],
	]);
	expect(first.button("a").otherPlayers.map((p) => p.id)).toEqual(["one"]);
	expect(first.button("left").otherPlayers).toEqual([]);

	// Switching counts at once, before the server moves us.
	const second = players(status, "self", ["a"], undefined, 1);
	expect([second.count(0), second.count(1)]).toEqual([1, 3]);
	expect(second.button("a").otherPlayers).toEqual([]);
	expect(second.button("left").otherPlayers.map((p) => p.id)).toEqual(["two"]);

	// Once the server drops this viewer for idling, it is nobody's player.
	const idle = players({ ...status, slots: { "0": {}, "1": {} }, latency: {} }, "self", [], new Set(["self"]), 0);
	expect(idle.count(0)).toBe(0);

	// A spectator is on no controller.
	const spectator = players({ ...status, latency: { one: [], two: [], idle: [] } }, undefined, []);
	expect(spectator.count(1)).toBe(2);
	expect(players({ buttons: [], latency: {} }, undefined, []).count(0)).toBe(0);
});

test("a status from before controllers still parses", () => {
	const status = GameStatusSchema.parse({ buttons: ["a"], latency: { one: [] }, inputs: { one: ["a"] } });
	expect(status.controllers).toBeUndefined();
	expect(status.slots).toBeUndefined();
	expect(players(status, "self", []).button("a").otherPlayers).toHaveLength(1);
});
