import { expect, onTestFinished, test } from "bun:test";
import { Manual } from "@moq/clock/test";
import { borrow } from "@moq/demo-ui";
import * as Moq from "@moq/net";
import { Effect, Signal } from "@moq/signals";
import { stubGlobals } from "../../../../../shared/test/test.ts";

/** The element features the card builds its markup from. */
class FakeNode extends EventTarget {
	readonly tag: string;
	parentNode: FakeNode | null = null;
	children: FakeNode[] = [];
	className = "";
	#data = "";
	dataWrites = 0;
	hidden = false;
	dataset: Record<string, string> = {};
	readonly properties = new Map<string, string>();
	style = { setProperty: (name: string, value: string) => void this.properties.set(name, value) };
	classList = {
		toggle: (name: string, on: boolean) => {
			const names = new Set(this.className.split(" ").filter(Boolean));
			if (on) names.add(name);
			else names.delete(name);
			this.className = [...names].join(" ");
		},
	};

	constructor(tag = "", data = "") {
		super();
		this.tag = tag;
		this.#data = data;
	}

	get data(): string {
		return this.#data;
	}

	set data(value: string) {
		this.dataWrites++;
		this.#data = value;
	}

	get textContent(): string {
		if (this.tag === "") return this.#data;
		return this.children.map((child) => child.textContent).join("");
	}

	set textContent(value: string) {
		if (this.tag === "") {
			this.data = value;
			return;
		}
		// Match real DOM: setting textContent on an element replaces its children with a fresh Text node.
		for (const child of this.children) child.parentNode = null;
		this.children = [];
		if (value !== "") this.appendChild(new FakeNode("", value));
	}

	/** Refuses the canvas a context, so the game renders nothing. */
	getContext() {
		return null;
	}

	readonly attributes = new Map<string, string>();
	setAttribute(name: string, value: string) {
		this.attributes.set(name, value);
	}
	removeAttribute(name: string) {
		this.attributes.delete(name);
	}

	appendChild(node: FakeNode) {
		node.parentNode?.removeChild(node);
		node.parentNode = this;
		this.children.push(node);
	}

	append(...nodes: (FakeNode | string)[]) {
		for (const node of nodes) {
			this.appendChild(typeof node === "string" ? new FakeNode("", node) : node);
		}
	}

	replaceChildren(...nodes: FakeNode[]) {
		for (const child of this.children) child.parentNode = null;
		this.children = [];
		this.append(...nodes);
	}

	removeChild(node: FakeNode) {
		node.parentNode = null;
		this.children = this.children.filter((child) => child !== node);
	}

	/** Every node under this one with the class, in document order. */
	find(className: string): FakeNode[] {
		return this.children.flatMap((child) => [
			...(child.className.split(" ").includes(className) ? [child] : []),
			...child.find(className),
		]);
	}
}

const { Game } = await import("../../game.ts");
const { grid } = await import("./grid.ts");

const settle = async () => {
	for (let i = 0; i < 20; i++) await new Promise<void>((resolve) => queueMicrotask(resolve));
};

/** Install the browser globals a card reaches, returning a way to run the pending animation frames. */
function stubDom(navigator: object = {}) {
	const frames = new Map<number, () => void>();
	let id = 0;
	const dom = stubGlobals({
		Node: FakeNode,
		DocumentFragment: class {},
		IntersectionObserver: class {
			frame = 0;
			constructor(readonly notify: (entries: { isIntersecting: boolean }[]) => void) {}
			observe() {
				this.frame = requestAnimationFrame(() => this.notify([{ isIntersecting: true }]));
			}
			disconnect() {
				cancelAnimationFrame(this.frame);
			}
		},
		window: new EventTarget(),
		navigator,
		requestAnimationFrame: (fn: () => void) => {
			frames.set(++id, fn);
			return id;
		},
		cancelAnimationFrame: (id: number) => frames.delete(id),
		document: Object.assign(new EventTarget(), {
			hasFocus: () => true,
			createElement: (tag: string) => new FakeNode(tag),
			createTextNode: (textContent: string) => new FakeNode("", textContent),
		}),
	});
	const frame = () => {
		const pending = [...frames.values()];
		frames.clear();
		for (const fn of pending) fn();
	};
	return { frame, [Symbol.dispose]: () => dom[Symbol.dispose]() };
}

test("only visible games download video, with four times the pixel budget when expanded", async () => {
	onTestFinished(new Manual().install().close);
	using dom = stubDom();
	const connection = new Moq.Connection({ enabled: false });
	const origin = new Moq.Origin.Producer();
	const expanded = new Signal<string | undefined>(undefined);
	const game = new Game({ sessionId: "gb", connection, origin, expanded, gamePrefix: "game", viewerPrefix: "viewer" });
	try {
		game.canvas.set(document.createElement("canvas"));
		await settle();
		dom.frame();
		game.dimensions.set({ width: 160, height: 144 });
		await settle();
		expect(game.videoDecoder.in.enabled.peek()).toBe(true);
		expect(game.videoSource.in.target.peek()?.pixels).toBe(160 * 144);

		// Expanding and collapsing the same tile must keep video running between frames.
		const transitions: boolean[] = [];
		const stop = game.videoDecoder.in.enabled.subscribe((enabled) => transitions.push(enabled));
		expanded.set(game.sessionId);
		await settle();
		expect(game.videoSource.in.target.peek()?.pixels).toBe(4 * 160 * 144);
		expanded.set(undefined);
		await settle();
		expect(game.videoSource.in.target.peek()?.pixels).toBe(160 * 144);
		stop();
		expect(transitions).toEqual([]);

		expanded.set("other");
		await settle();
		expect(game.videoDecoder.in.enabled.peek()).toBe(false);

		expanded.set(game.sessionId);
		await settle();
		dom.frame();
		await settle();
		expect(game.videoDecoder.in.enabled.peek()).toBe(true);

		Object.assign(document, { hidden: true });
		document.dispatchEvent(new Event("visibilitychange"));
		await settle();
		expect(game.videoDecoder.in.enabled.peek()).toBe(false);
	} finally {
		game.close();
		origin.close();
		connection.close();
	}
});

test("a card keeps its nodes while other games come and go, and releases its buttons on close", async () => {
	const clock = new Manual().install();
	onTestFinished(() => clock.close());
	using _dom = stubDom();

	const connection = new Moq.Connection({ enabled: false });
	const borrowed = { ...borrow(connection), status: new Signal<"connected">("connected") };
	const origin = new Moq.Origin.Producer();
	const expanded = new Signal<string | undefined>(undefined);
	const create = (sessionId: string) =>
		new Game({ sessionId, connection: borrowed, origin, expanded, gamePrefix: "game", viewerPrefix: "viewer" });
	const [a, b, c] = [create("a"), create("b"), create("c")];

	const games = new Signal<ReadonlyMap<string, InstanceType<typeof Game>>>(new Map());
	const effect = new Effect();
	try {
		const element: unknown = grid(effect, {
			games,
			expanded,
			connection: borrowed,
		});
		if (!(element instanceof FakeNode)) throw new Error("not built on the fake document");
		const names = () => element.find("boy__name").map((name) => name.children[0]?.textContent);

		await settle();
		expect(element.find("boy__empty")).toHaveLength(1);

		games.set(new Map(Object.entries({ a, b })));
		await settle();
		expect(element.find("boy__empty")).toHaveLength(0);
		expect(names()).toEqual(["a", "b"]);

		// Expand b, then hold a button on it.
		const card = element.find("boy__card")[1];
		element.find("boy__video")[1].dispatchEvent(new Event("click"));
		await settle();
		expect(element.find("boy__controls")).toHaveLength(1);
		// Keyboard input reaches the expanded card alone and releases on key-up.
		for (const [key, button] of Object.entries({ w: "up", a: "left", s: "down", d: "right" })) {
			for (const alias of [key, key.toUpperCase(), `Arrow${button[0].toUpperCase()}${button.slice(1)}`]) {
				document.dispatchEvent(Object.assign(new Event("keydown"), { key: alias }));
				expect(b.localButtons.peek()).toEqual([button]);
				expect(a.localButtons.peek()).toEqual([]);
				document.dispatchEvent(Object.assign(new Event("keyup"), { key: alias }));
				expect(b.localButtons.peek()).toEqual([]);
			}
		}
		for (const modifier of ["ctrlKey", "metaKey", "altKey"]) {
			const shortcut = Object.assign(new Event("keydown", { cancelable: true }), { key: "s", [modifier]: true });
			expect(document.dispatchEvent(shortcut)).toBe(true);
			expect(b.localButtons.peek()).toEqual([]);
		}
		document.dispatchEvent(Object.assign(new Event("keydown"), { key: "ArrowUp" }));
		document.dispatchEvent(Object.assign(new Event("keydown"), { key: "w" }));
		document.dispatchEvent(Object.assign(new Event("keyup"), { key: "W", ctrlKey: true }));
		expect(b.localButtons.peek()).toEqual(["up"]);
		document.dispatchEvent(Object.assign(new Event("keyup"), { key: "ArrowUp" }));
		expect(b.localButtons.peek()).toEqual([]);

		const press = element.find("boy__ab-btn")[0];
		press.dispatchEvent(Object.assign(new Event("pointerdown"), { pointerId: 1 }));
		await settle();
		expect(b.localButtons.peek()).toEqual(["b"]);
		expect(press.className).toContain("boy__btn--active");
		document.dispatchEvent(Object.assign(new Event("keydown"), { key: "z", code: "KeyZ" }));
		press.dispatchEvent(Object.assign(new Event("pointerup"), { pointerId: 1 }));
		expect(b.localButtons.peek()).toEqual(["b"]);
		document.dispatchEvent(Object.assign(new Event("keyup"), { key: "z", code: "KeyZ" }));
		expect(b.localButtons.peek()).toEqual([]);
		press.dispatchEvent(Object.assign(new Event("pointerdown"), { pointerId: 2, pointerType: "mouse", button: 0 }));
		window.dispatchEvent(new Event("blur"));
		expect(b.localButtons.peek()).toEqual([]);

		games.set(new Map(Object.entries({ b, c })));
		await settle();
		expect(names()).toEqual(["b", "c"]);
		expect(element.find("boy__card")[0]).toBe(card);
		expect(element.find("boy__ab-btn")[0]).toBe(press);

		// The narrow layouts fold the audio and stats behind a button.
		const unfolded = () => [
			element.find("boy__disclosure-btn")[0].attributes.get("aria-expanded"),
			card.className.includes("boy__card--details-open"),
		];
		expect(unfolded()).toEqual(["false", false]);
		element.find("boy__disclosure-btn")[0].dispatchEvent(new Event("click"));
		await settle();
		expect(unfolded()).toEqual(["true", true]);

		// Closing drops the panels and lets go of the button, whose mouse-up will never arrive.
		element.find("boy__back-btn")[0].dispatchEvent(new Event("click"));
		await settle();
		expect(element.find("boy__controls")).toHaveLength(0);
		expect(b.localButtons.peek()).toEqual([]);

		// Expanding it again starts folded.
		expanded.set("b");
		await settle();
		expect(unfolded()).toEqual(["false", false]);

		effect.close();
		expect(element.children).toHaveLength(0);
	} finally {
		effect.close();
		for (const game of [a, b, c]) game.close();
		origin.close();
		connection.close();
	}
});

test("a multiplayer game offers its controllers, and a gamepad plays the active card", async () => {
	const clock = new Manual().install();
	onTestFinished(() => clock.close());
	const pad = {
		connected: true,
		index: 0,
		mapping: "standard",
		axes: [0, 0],
		buttons: [{ pressed: false }, { pressed: false }],
	};
	using dom = stubDom({ getGamepads: () => [pad] });

	const connection = new Moq.Connection({ enabled: false });
	const borrowed = { ...borrow(connection), status: new Signal<"connected">("connected") };
	const origin = new Moq.Origin.Producer();
	const expanded = new Signal<string | undefined>("nes");
	const game = new Game({
		sessionId: "nes",
		connection: borrowed,
		origin,
		expanded,
		gamePrefix: "game",
		viewerPrefix: "viewer",
	});
	const effect = new Effect();
	try {
		const element: unknown = grid(effect, {
			games: new Signal<ReadonlyMap<string, InstanceType<typeof Game>>>(new Map([["nes", game]])),
			expanded,
			connection: borrowed,
		});
		if (!(element instanceof FakeNode)) throw new Error("not built on the fake document");
		await settle();

		// One shared controller offers no choice, and the reset is immediate.
		const picker = element.find("boy__slots")[0];
		const reset = element.find("boy__util-btn--reset")[0];
		game.status.set({ buttons: [], latency: {} });
		await settle();
		expect(picker.hidden).toBe(true);
		expect(picker.children).toHaveLength(0);
		expect(reset.textContent).toBe("Reset");

		const status = {
			buttons: ["a", "b"],
			inputs: { one: ["a"], two: ["b"] },
			controllers: 2,
			slots: { 0: { one: ["a"] }, 1: { two: ["b"], idle: [] } },
			latency: { one: [], two: [], idle: [] },
		};
		game.status.set({ ...status, reset: { votes: 1, needed: 2 } });
		await settle();
		expect(picker.hidden).toBe(false);
		const slots = picker.find("boy__slot");
		const counts = () => slots.map((slot) => slot.find("boy__slot-count")[0].textContent);
		expect(slots.map((slot) => slot.children[0].textContent)).toEqual(["P1", "P2"]);
		expect(counts()).toEqual(["1", "2"]);
		expect(slots[0].className).toContain("boy__slot--selected");
		expect(element.find("boy__mode")[0].textContent).toBe("P1 · +1 other player");
		expect(reset.textContent).toBe("Reset 1/2");

		const held = () => element.find("boy__player").map((row) => row.children.at(-1)?.textContent);
		expect(held()).toEqual(["P1 A", "P2 B"]);

		// Only holds on the picked controller mark its buttons.
		const [b, a] = element.find("boy__ab-btn");
		expect(a.className).toContain("boy__btn--remote");
		expect(b.className).not.toContain("boy__btn--remote");
		slots[1].dispatchEvent(new Event("click"));
		await settle();
		expect(game.controller.peek()).toBe(1);
		expect(slots[1].className).toContain("boy__slot--selected");
		expect(element.find("boy__mode")[0].textContent).toBe("P2 · +2 other players");
		expect(a.className).not.toContain("boy__btn--remote");
		expect(b.className).toContain("boy__btn--remote");

		// Later statuses keep the same buttons, so a click is never cut short.
		game.status.set({ ...status, buttons: [] });
		await settle();
		expect(picker.find("boy__slot")[0]).toBe(slots[0]);
		expect(reset.textContent).toBe("Reset");

		// The pad and a key can hold the same button, which stays down until both let go.
		pad.buttons[1].pressed = true;
		dom.frame();
		expect(game.localButtons.peek()).toEqual(["a"]);
		document.dispatchEvent(Object.assign(new Event("keydown"), { key: "x" }));
		pad.buttons[1].pressed = false;
		dom.frame();
		expect(game.localButtons.peek()).toEqual(["a"]);
		document.dispatchEvent(Object.assign(new Event("keyup"), { key: "x" }));
		expect(game.localButtons.peek()).toEqual([]);

		// Another window's pad input is not ours, and one held on returning counts again.
		pad.buttons[0].pressed = true;
		dom.frame();
		expect(game.localButtons.peek()).toEqual(["b"]);
		document.hasFocus = () => false;
		window.dispatchEvent(new Event("blur"));
		expect(game.localButtons.peek()).toEqual([]);
		document.hasFocus = () => true;
		window.dispatchEvent(new Event("focus"));
		expect(game.localButtons.peek()).toEqual(["b"]);

		// Leaving the game lets go and stops polling.
		expanded.set(undefined);
		await settle();
		expect(game.localButtons.peek()).toEqual([]);
		dom.frame();
		expect(game.localButtons.peek()).toEqual([]);

		const card = element.find("boy__card")[0];
		game.dimensions.set({ width: 256, height: 240 });
		await settle();
		expect(Number(card.properties.get("--boy-aspect"))).toBeCloseTo(16 / 15);
	} finally {
		effect.close();
		game.close();
		origin.close();
		connection.close();
	}
});

test("1 Hz stats ticks update stats text in place without tearing down stats, latency, or player nodes", async () => {
	const clock = new Manual().install();
	onTestFinished(() => clock.close());
	using _dom = stubDom();

	const connection = new Moq.Connection({ enabled: false });
	const borrowed = { ...borrow(connection), status: new Signal<"connected">("connected") };
	const origin = new Moq.Origin.Producer();
	const expanded = new Signal<string | undefined>("gb");
	const game = new Game({
		sessionId: "gb",
		connection: borrowed,
		origin,
		expanded,
		gamePrefix: "game",
		viewerPrefix: "viewer",
	});
	const effect = new Effect();
	try {
		const element: unknown = grid(effect, {
			games: new Signal<ReadonlyMap<string, InstanceType<typeof Game>>>(new Map([["gb", game]])),
			expanded,
			connection: borrowed,
		});
		if (!(element instanceof FakeNode)) throw new Error("not built on the fake document");
		await settle();

		game.viewerId.set("self");
		const makeStatus = (wall: number) => ({
			buttons: ["a"],
			inputs: { one: ["a"] },
			controllers: 1,
			slots: { "0": { self: [], one: ["a"] } },
			latency: {
				self: [
					{ label: "encode", ms: 2 },
					{ label: "input", ms: 18 },
				],
				one: [],
			},
			stats: { emulation_secs: wall, video_secs: wall, audio_secs: 0, wall_secs: wall },
			location: "Dallas, TX",
		});

		game.status.set(makeStatus(10));
		await settle();

		const statsHeader = element.find("boy__stats-header")[0];
		const statsHeaderText = statsHeader.children[0];
		const statsEntries = element.find("boy__stats-entry");
		const statsValueTexts = statsEntries.map((entry) => entry.children[1].children[0]);
		const latencyEntries = element.find("boy__latency-entry");
		const latencyValueTexts = latencyEntries.map((entry) => entry.children[1].children[0]);
		const playerRows = element.find("boy__player");
		const inputsBox = element.find("boy__inputs")[0];
		expect(statsHeader.textContent).toBe("Uptime (10s)");
		expect(statsEntries).toHaveLength(3);
		expect(statsValueTexts[2].data).toBe("0s (0%)");
		expect(latencyEntries).toHaveLength(2);
		expect(playerRows).toHaveLength(1);

		const audioWritesBefore = statsValueTexts[2].dataWrites;
		let inputsReplaceCount = 0;
		const origReplace = inputsBox.replaceChildren.bind(inputsBox);
		inputsBox.replaceChildren = (...nodes: FakeNode[]) => {
			inputsReplaceCount++;
			origReplace(...nodes);
		};

		// Tick stats at 1 Hz without changing players, holds, muted audio, or latency values.
		for (let wall = 11; wall <= 15; wall++) {
			game.status.set(makeStatus(wall));
			await settle();
		}

		expect(statsHeader.textContent).toBe("Uptime (15s)");
		expect(statsHeader.children[0]).toBe(statsHeaderText);
		expect(element.find("boy__stats-header")[0]).toBe(statsHeader);
		expect(element.find("boy__stats-entry")).toEqual(statsEntries);
		expect(statsEntries.map((entry) => entry.children[1].children[0])).toEqual(statsValueTexts);
		expect(statsValueTexts[2].dataWrites).toBe(audioWritesBefore);
		expect(element.find("boy__latency-entry")).toEqual(latencyEntries);
		expect(latencyEntries.map((entry) => entry.children[1].children[0])).toEqual(latencyValueTexts);
		expect(element.find("boy__player")).toEqual(playerRows);
		expect(inputsReplaceCount).toBe(0);
	} finally {
		effect.close();
		game.close();
		origin.close();
		connection.close();
	}
});
