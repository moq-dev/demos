import { afterEach, expect, onTestFinished, test } from "bun:test";
import { focusWindow, type Pad, restingPad, stubFrames, stubPads } from "../../test/gamepad.ts";
import { hideTab } from "../../test/test-dom.ts";

const { Effect } = await import("@moq/signals");
const { connectedGamepads, pollGamepads } = await import("./gamepad.ts");

afterEach(() => {
	hideTab(false);
	document.body.replaceChildren();
});

/** A player holding whatever the pads last reported, polled only while `input` has focus if `scoped`. */
function player(scoped = false) {
	document.body.innerHTML = "<div><input><input></div><input>";
	const [input, sibling, outside] = document.querySelectorAll("input");
	const effect = new Effect();
	onTestFinished(() => effect.close());
	const held = new Set<number>();
	pollGamepads(effect, {
		within: scoped ? (input.parentElement ?? undefined) : undefined,
		onPoll: (pads) => {
			held.clear();
			for (const pad of pads) if (pad.buttons[0].pressed) held.add(pad.index);
		},
		onStop: () => held.clear(),
	});
	return { input, sibling, outside, effect, held };
}

function pressed(index = 0): Pad {
	const pad = restingPad(index);
	pad.buttons[0].pressed = true;
	return pad;
}

test("only connected pads are listed, and none where the page may not read them", () => {
	const pads = stubPads(restingPad(2), { ...restingPad(1), connected: false });
	const first = connectedGamepads();
	const second = connectedGamepads();
	expect(first.map((pad) => pad.index)).toEqual([2]);
	expect(first).not.toBe(second);
	pads.denied = true;
	expect(connectedGamepads()).toEqual([]);
	Reflect.deleteProperty(navigator, "getGamepads");
	expect(connectedGamepads()).toEqual([]);
});

test("pollGamepads reuses its pad array buffer across animation frames", () => {
	const frames = stubFrames();
	stubPads(restingPad(0));
	const effect = new Effect();
	onTestFinished(() => effect.close());
	const seen: (readonly Gamepad[])[] = [];
	pollGamepads(effect, {
		onPoll: (pads) => seen.push(pads),
		onStop: () => {},
	});
	frames.run();
	frames.run();
	expect(seen).toHaveLength(3);
	expect(seen[1]).toBe(seen[0]);
	expect(seen[2]).toBe(seen[0]);
});

test("one pad leaving lets go of only its own input", () => {
	const frames = stubFrames();
	const first = pressed(0);
	const pads = stubPads(first, pressed(1));
	const { held } = player();
	expect([...held]).toEqual([0, 1]);
	pads.unplug(first);
	expect([...held]).toEqual([1]);
	expect(frames.pending).toBe(1);
});

test("focus moving within the player keeps what is held, and leaving it lets go", () => {
	const frames = stubFrames();
	stubPads(pressed());
	const { input, sibling, outside, held } = player(true);
	expect(frames.pending).toBe(0);
	input.focus();
	expect(held.size).toBe(1);
	input.dispatchEvent(new FocusEvent("focusout", { bubbles: true, relatedTarget: sibling }));
	expect(held.size).toBe(1);
	outside.focus();
	expect(held.size).toBe(0);
	expect(frames.pending).toBe(0);
});

test("a child frame taking the focus takes the pads too, until the page has it back", () => {
	const frames = stubFrames();
	const pads = stubPads(pressed());
	const { held } = player();
	expect(held.size).toBe(1);
	// The page still counts as focused, though its window does not.
	let active = document.createElement("iframe") as Element;
	Object.defineProperty(document, "activeElement", { get: () => active, configurable: true });
	onTestFinished(() => void Reflect.deleteProperty(document, "activeElement"));
	window.dispatchEvent(new Event("blur"));
	expect(held.size).toBe(0);
	pads.plug(pressed(1));
	expect({ frames: frames.pending, held: held.size }).toEqual({ frames: 0, held: 0 });
	active = document.body;
	window.dispatchEvent(new Event("focus"));
	expect({ frames: frames.pending, held: held.size }).toEqual({ frames: 1, held: 2 });
});

// Any order of events, against a model: nothing is held or scheduled unless a pad could be read here.
for (const scoped of [false, true]) {
	test(`${scoped ? "a scoped" : "an unscoped"} player never holds input or a frame it should not`, () => {
		let seed = 1;
		const random = (below: number) => {
			seed = (Math.imul(seed, 1103515245) + 12345) >>> 0;
			return (seed >>> 16) % below;
		};
		const frames = stubFrames();
		const pads = stubPads();
		const { input, outside, effect, held } = player(scoped);
		const plugged = new Map<number, Pad>();
		let polled = 0;
		const model = { focused: true, hidden: false, inside: false };
		const actions = [
			() => {
				const index = random(3);
				if (plugged.has(index)) return;
				const pad = random(2) ? pressed(index) : restingPad(index);
				plugged.set(index, pad);
				pads.plug(pad);
			},
			() => {
				const pad = plugged.get(random(3));
				if (!pad) return;
				plugged.delete(pad.index);
				pads.unplug(pad);
			},
			() => {
				const pad = plugged.get(random(3));
				if (pad) pad.buttons[0].pressed = !pad.buttons[0].pressed;
			},
			() => {
				model.focused = !model.focused;
				focusWindow(model.focused);
			},
			() => {
				model.hidden = !model.hidden;
				hideTab(model.hidden);
			},
			() => {
				model.inside = !model.inside;
				(model.inside ? input : outside).focus();
			},
			() => void frames.run(),
			() => {
				pads.denied = !pads.denied;
				window.dispatchEvent(new Event("gamepadconnected"));
			},
		];
		for (let step = 0; step < 5_000; step++) {
			actions[random(actions.length)]();
			const aimed = model.focused && !model.hidden && (!scoped || model.inside);
			const reading = aimed && !pads.denied && plugged.size > 0;
			expect({ step, frames: frames.pending }).toEqual({ step, frames: reading ? 1 : 0 });
			if (!reading) expect({ step, held: [...held] }).toEqual({ step, held: [] });
			else polled++;
			for (const index of held) expect(plugged.has(index)).toBe(true);
			// A frame always brings it up to date.
			if (random(4)) continue;
			frames.run();
			const down = [...plugged.values()].filter((pad) => pad.buttons[0].pressed).map((pad) => pad.index);
			expect({ step, held: [...held].sort() }).toEqual({ step, held: reading ? down.sort() : [] });
		}
		expect(polled).toBeGreaterThan(100);
		effect.close();
		expect({ frames: frames.pending, held: held.size }).toEqual({ frames: 0, held: 0 });
	});
}

test("idle focus and visibility events do not call onPoll when no gamepad is connected", () => {
	const frames = stubFrames();
	const pads = stubPads();
	document.body.innerHTML = "<div><input></div>";
	const input = document.querySelector("input");
	if (!input) throw new Error("missing input");
	const effect = new Effect();
	onTestFinished(() => effect.close());
	const calls: number[] = [];
	pollGamepads(effect, {
		within: input.parentElement ?? undefined,
		onPoll: (connected) => calls.push(connected.length),
		onStop: () => {},
	});
	input.focus();
	window.dispatchEvent(new Event("focus"));
	hideTab(true);
	hideTab(false);
	expect(calls).toEqual([]);
	expect(frames.pending).toBe(0);

	// Connecting a pad polls, and disconnecting the last one notifies onPoll([]) exactly once.
	const pad = pressed(0);
	pads.plug(pad);
	expect(calls).toEqual([1]);
	pads.unplug(pad);
	expect(calls).toEqual([1, 0]);
	window.dispatchEvent(new Event("focus"));
	hideTab(true);
	hideTab(false);
	expect(calls).toEqual([1, 0]);
});

test("scoped polling tracks focus inside a ShadowRoot and ignores detached containers", () => {
	const frames = stubFrames();
	stubPads(pressed(0));
	const host = document.createElement("div");
	const shadow = host.attachShadow({ mode: "open" });
	const scope = document.createElement("div");
	const inner = document.createElement("button");
	const outsideShadow = document.createElement("button");
	scope.append(inner);
	shadow.append(scope, outsideShadow);
	document.body.append(host);

	const effect = new Effect();
	onTestFinished(() => effect.close());
	const held = new Set<number>();
	pollGamepads(effect, {
		within: scope,
		onPoll: (pads) => {
			held.clear();
			for (const pad of pads) if (pad.buttons[0].pressed) held.add(pad.index);
		},
		onStop: () => held.clear(),
	});

	expect({ frames: frames.pending, held: held.size }).toEqual({ frames: 0, held: 0 });
	inner.focus();
	expect({ frames: frames.pending, held: held.size }).toEqual({ frames: 1, held: 1 });
	outsideShadow.focus();
	expect({ frames: frames.pending, held: held.size }).toEqual({ frames: 0, held: 0 });
	inner.focus();
	expect({ frames: frames.pending, held: held.size }).toEqual({ frames: 1, held: 1 });

	// Detaching the host stops polling even if focus events fire afterwards.
	host.remove();
	window.dispatchEvent(new Event("focus"));
	expect({ frames: frames.pending, held: held.size }).toEqual({ frames: 0, held: 0 });
});
