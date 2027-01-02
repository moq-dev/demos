import { afterEach, beforeEach, expect, onTestFinished, test } from "bun:test";
import { Duration, type Installed, yieldNow } from "@moq/clock";
import { Manual } from "@moq/clock/test";
import * as Json from "@moq/json";
import * as Moq from "@moq/net";
import { focusWindow, restingPad, stubFrames, stubPads } from "../../../shared/test/gamepad.ts";
import { hideTab, lend, scroll } from "../../../shared/test/test-dom.ts";
import wire from "../../wire.json";

let clock: Manual;
let installed: Installed;
beforeEach(() => {
	clock = new Manual();
	installed = clock.install();
});
afterEach(() => {
	document.body.replaceChildren();
	hideTab(false);
	installed.close();
});

const { default: MoqBoy } = await import("./element");

// Effects rerun in a later task, so each check waits one out.
const settle = () => yieldNow();

// A refused prefix idles the element rather than discovering games under a default prefix.
for (const attribute of ["prefix", "prefix-game"] as const) {
	test(`an invalid ${attribute} idles the element until a valid one arrives`, async () => {
		const el = new MoqBoy();
		try {
			// Invalid markup, parsed before the element connects.
			expect(() => el.attributeChangedCallback(attribute, null, "/boy")).toThrow();
			el.connectedCallback();
			await settle();
			expect(el.connection.enabled.peek()).toBe(false);

			el.attributeChangedCallback(attribute, "/boy", "boy");
			await settle();
			expect(el.connection.enabled.peek()).toBe(true);

			expect(() => el.attributeChangedCallback(attribute, "boy", "boy//x")).toThrow();
			await settle();
			expect(el.connection.enabled.peek()).toBe(false);

			// Removing the attribute restores the default, which is valid.
			el.attributeChangedCallback(attribute, "boy//x", null);
			await settle();
			expect(el.connection.enabled.peek()).toBe(true);
		} finally {
			el.disconnectedCallback();
		}
	});
}

test("every JS prefix setter refuses a bad path and restores its own default", () => {
	const el = new MoqBoy();
	document.body.append(el);
	for (const [property, attribute, fallback] of [
		["prefixPath", "prefix", "boy"],
		["prefixGame", "prefix-game", "boy/game"],
		["prefixViewer", "prefix-viewer", "boy/viewer"],
	] as const) {
		expect(() => {
			el[property] = "/bad";
		}).toThrow();
		expect(el.connection.enabled.peek()).toBe(false);
		el[property] = "custom";
		expect(el.getAttribute(attribute)).toBe("custom");
		expect(el.connection.enabled.peek()).toBe(true);
		el.removeAttribute(attribute);
		expect(el[property]).toBe(fallback);
	}
});

// A page's explicit disable wins: correcting a refused path must not turn the element back on.
test("an explicit disable survives an invalid path being corrected", async () => {
	const el = new MoqBoy();
	try {
		el.connectedCallback();
		await settle();
		expect(el.connection.enabled.peek()).toBe(true);

		el.connection.enabled.set(false);
		expect(() => el.attributeChangedCallback("prefix", null, "/boy")).toThrow();
		await settle();
		el.attributeChangedCallback("prefix", "/boy", "boy");
		await settle();
		expect(el.connection.enabled.peek()).toBe(false);

		// A valid edit leaves the page's choice alone too.
		el.attributeChangedCallback("prefix", "boy", "other");
		await settle();
		expect(el.connection.enabled.peek()).toBe(false);
	} finally {
		el.disconnectedCallback();
	}
});

// The element is already off while a path is refused, so the page's disable there must still count.
test("an explicit disable while a path is refused survives the fix", async () => {
	const el = new MoqBoy();
	try {
		el.connectedCallback();
		expect(() => el.attributeChangedCallback("prefix", null, "/boy")).toThrow();
		el.connection.enabled.set(false);
		el.attributeChangedCallback("prefix", "/boy", "boy");
		await settle();
		expect(el.connection.enabled.peek()).toBe(false);

		el.connection.enabled.set(true);
		await settle();
		expect(el.connection.enabled.peek()).toBe(true);
	} finally {
		el.disconnectedCallback();
	}
});

// A lent relay with these games online, played by a compact element beside a page's own input.
async function compact(...games: string[]) {
	const { connection, origin } = lend();
	onTestFinished(() => origin.close());
	for (const game of games) {
		const { broadcast } = origin.route(Moq.Path.from("boy/game", game));
		broadcast.createTrack("catalog.json");
		broadcast.createTrack("status");
	}
	document.body.innerHTML = `<input><moq-boy compact></moq-boy>`;
	const el = document.querySelector("moq-boy");
	const input = document.querySelector("input");
	if (!el || !input) throw new Error("the page did not render");
	el.connection = connection;
	const settled = async () => {
		for (let i = 0; i < 5; i++) await settle();
	};
	const find = (selector: string) => {
		const found = el.shadowRoot?.querySelector<HTMLElement>(selector);
		if (!found) throw new Error(`missing ${selector}`);
		return found;
	};
	const tuned = () => el.games.peek().get(el.expanded.peek() ?? "");
	return { el, input, find, tuned, settled };
}

test("a compact element plays a lent connection's first game once on screen, and lets go off screen", async () => {
	const { el, tuned, settled } = await compact("opossum", "tetris");
	await settled();
	expect(el.games.peek().size).toBe(0);

	scroll(el, true);
	await settled();
	expect([...el.games.peek().keys()]).toEqual(["opossum", "tetris"]);
	expect(tuned()?.sessionId).toBe("opossum");

	scroll(el, false);
	await settled();
	expect(el.games.peek().size).toBe(0);
});

test("a compact element returns to the viewer's game, or the first one if it is gone", async () => {
	const { el, find, tuned, settled } = await compact("opossum", "tetris");
	scroll(el, true);
	await settled();
	find(".boy__next").click();
	await settled();
	expect(tuned()?.sessionId).toBe("tetris");

	// Rediscovery finds the first game before the chosen one.
	scroll(el, false);
	await settled();
	scroll(el, true);
	await settled();
	expect(el.expanded.peek()).toBe("tetris");
	expect(tuned()?.sessionId).toBe("tetris");

	el.expanded.set("gone");
	await settled();
	expect(tuned()).toBeUndefined();
	await clock.advance(Duration.secs(1));
	await settled();
	expect(tuned()?.sessionId).toBe("opossum");
});

test("a compact element starts muted, and the viewer's choice follows them to the next game", async () => {
	const { el, find, tuned, settled } = await compact("opossum", "tetris");
	scroll(el, true);
	await settled();
	expect(tuned()?.userMuted.peek()).toBe(true);
	tuned()?.userMuted.set(false);
	await settled();

	find(".boy__next").click();
	await settled();
	expect(tuned()?.sessionId).toBe("tetris");
	expect(tuned()?.userMuted.peek()).toBe(false);
});

test("a full element keeps a back escape during a disconnect, then returns to the grid", async () => {
	const { connection, origin } = lend();
	onTestFinished(() => origin.close());
	const first = origin.route(Moq.Path.from("boy/game", "opossum"));
	first.broadcast.createTrack("catalog.json");
	first.broadcast.createTrack("status");
	const second = origin.route(Moq.Path.from("boy/game", "tetris"));
	second.broadcast.createTrack("catalog.json");
	second.broadcast.createTrack("status");
	document.body.innerHTML = "<moq-boy></moq-boy>";
	const el = document.querySelector("moq-boy") as InstanceType<typeof MoqBoy> | null;
	if (!el) throw new Error("the full element did not render");
	el.connection = connection;
	try {
		await settle();
		el.expanded.set("opossum");
		await settle();
		const input = document.createElement("input");
		document.body.prepend(input);
		input.dispatchEvent(new KeyboardEvent("keydown", { key: "x", code: "KeyX", bubbles: true, cancelable: true }));
		expect(el.games.peek().get("opossum")?.localButtons.peek()).toEqual([]);
		first.close();
		await settle();
		expect(el.expanded.peek()).toBe("opossum");
		expect(el.shadowRoot?.querySelector(".boy__back-btn")).not.toBeNull();
		const back = el.shadowRoot?.querySelector<HTMLButtonElement>(".boy__back-btn");
		if (!back) throw new Error("missing disconnect back button");
		back.click();
		expect(el.expanded.peek()).toBeUndefined();
		el.expanded.set("opossum");
		first.close();
		await clock.advance(Duration.secs(1));
		await settle();
		expect(el.expanded.peek()).toBeUndefined();
	} finally {
		el.disconnectedCallback();
		second.close();
	}
});

test("the compact next control is harmless when discovery is empty", async () => {
	const { el, find, settled } = await compact();
	scroll(el, true);
	await settled();
	expect(el.expanded.peek()).toBeUndefined();
	find(".boy__next").click();
	expect(el.expanded.peek()).toBeUndefined();
});

test("a compact element takes only the keys aimed at it", async () => {
	const { el, input, find, tuned, settled } = await compact("opossum");
	scroll(el, true);
	await settled();
	const press = (target: Element, type: string, key: string) => {
		const event = new KeyboardEvent(type, { key, code: key, bubbles: true, composed: true, cancelable: true });
		target.dispatchEvent(event);
		return event.defaultPrevented;
	};
	const held = () => tuned()?.localButtons.peek();

	for (const target of [input, document.body]) {
		expect(press(target, "keydown", "ArrowDown")).toBe(false);
		expect(held()).toEqual([]);
	}
	const video = find(".boy__video");
	// Anywhere on the stage counts: a button just clicked, or what surrounds the screen.
	for (const target of [video, find(".boy__next"), find(".boy__grid")]) {
		expect(press(target, "keydown", "ArrowDown")).toBe(true);
		expect(held()).toEqual(["down"]);
		press(target, "keyup", "ArrowDown");
		expect(held()).toEqual([]);
	}
	expect(find(".boy__grid").tabIndex).toBe(0);
	press(video, "keydown", "ArrowDown");

	// Nothing stays held once focus is back on the page.
	video.dispatchEvent(new FocusEvent("focusout", { relatedTarget: input, bubbles: true, composed: true }));
	expect(held()).toEqual([]);
	// There is no grid to go back to.
	press(video, "keydown", "Escape");
	await settled();
	expect(tuned()?.sessionId).toBe("opossum");
});

test("a gamepad plays a compact element only while it has focus", async () => {
	const frames = stubFrames();
	const pad = restingPad();
	stubPads(pad);
	const { el, input, find, tuned, settled } = await compact("opossum");
	const held = () => tuned()?.localButtons.peek();
	scroll(el, true);
	await settled();
	input.focus();
	pad.buttons[1].pressed = true;
	frames.run();
	expect(held()).toEqual([]);

	find(".boy__grid").focus();
	frames.run();
	expect(held()).toEqual(["a"]);

	input.focus();
	expect(held()).toEqual([]);
});

for (const layout of ["compact", "expanded", "hovered"]) {
	test(`${layout === "compact" ? "a compact element" : `${layout} card`} polls only connected gamepads, and never keeps a button held`, async () => {
		const frames = stubFrames();
		const pads = stubPads();
		const { el, find, settled } = await compact("opossum");
		const game = () => el.games.peek().get("opossum");
		if (layout === "compact") {
			scroll(el, true);
			await settled();
			find(".boy__grid").focus();
		} else {
			el.compact = false;
			await settled();
			if (layout === "expanded") el.expanded.set("opossum");
			else find(".boy__card").dispatchEvent(new MouseEvent("mouseenter"));
		}
		await settled();
		// Only what the page draws once may be pending, never a loop.
		const quiet = async () => {
			for (let i = 0; i < 3; i++) {
				frames.run();
				await settled();
			}
			return frames.pending;
		};
		expect(game()?.active.peek()).toBe(true);
		expect(await quiet()).toBe(0);

		// A page without the permission hears nothing useful.
		pads.denied = true;
		window.dispatchEvent(new Event("gamepadconnected"));
		expect(await quiet()).toBe(0);
		pads.denied = false;

		const pad = restingPad();
		const leaves = [
			() => pads.unplug(pad),
			() => focusWindow(false),
			() => hideTab(true),
			() => (layout === "hovered" ? game()?.hovered.set(false) : el.remove()),
		];
		for (const leave of leaves) {
			hideTab(false);
			focusWindow(true);
			if (layout === "compact") {
				scroll(el, true);
				await settled();
				find(".boy__grid").focus();
			}
			await settled();
			Object.assign(pad, restingPad());
			pads.plug(pad);
			expect(await quiet()).toBe(1);
			pad.buttons[1].pressed = true;
			pad.axes[0] = 1;
			frames.run();
			const playing = game();
			expect(playing?.localButtons.peek().toSorted()).toEqual(["a", "right"]);
			leave();
			// Nothing runs a frame here. Only the card itself closing waits for its effect.
			if (leave === leaves[3]) await settled();
			expect(playing?.localButtons.peek()).toEqual([]);
			expect(await quiet()).toBe(0);
		}
	});
}

test("Enter and Escape on network stats never play Start or collapse an expanded game", async () => {
	const { el, find, tuned, settled } = await compact("opossum");
	el.compact = false;
	await settled();
	el.expanded.set("opossum");
	await settled();
	const button = find(".network-pill");
	scroll(button, true);
	await settled();
	const key = (target: HTMLElement, key: string) =>
		target.dispatchEvent(new KeyboardEvent("keydown", { key, bubbles: true, composed: true, cancelable: true }));
	expect(key(button, "Enter")).toBe(true);
	button.click(); // Native activation is exercised in Chromium.
	await settled();
	expect(button.getAttribute("aria-expanded")).toBe("true");
	const panel = find(".network-panel");
	key(panel, "Enter");
	for (const arrow of ["ArrowDown", "ArrowUp", "ArrowLeft", "ArrowRight"]) {
		expect(key(panel, arrow)).toBe(true);
		expect(tuned()?.localButtons.peek()).toEqual([]);
	}
	key(panel, "Escape");
	await settled();
	expect(button.getAttribute("aria-expanded")).toBe("false");
	expect(el.expanded.peek()).toBe("opossum");
	expect(tuned()?.localButtons.peek()).toEqual([]);
	expect(tuned()?.viewerId.peek()).toBeUndefined();
});

test("the emulator's location and uptime show once in each layout", async () => {
	const { connection, origin } = lend();
	onTestFinished(() => origin.close());
	const { broadcast } = origin.route(Moq.Path.from("boy/game/opossum"));
	broadcast.createTrack("catalog.json");
	const track = broadcast.createTrack("status", { timescale: Moq.Time.Timescale.MICRO });
	if (!track) throw new Error("the status track already exists");
	const producer = new Json.Snapshot.Producer<typeof wire.status>({ track, deltas: false });
	producer.update({ ...wire.status, location: "Mars" }, Moq.Time.Timestamp.fromMicros(1));
	const el = new MoqBoy();
	el.connection = connection;
	document.body.append(el);
	const settled = async () => {
		for (let i = 0; i < 30; i++) await settle();
	};
	for (const compact of [false, true]) {
		el.compact = compact;
		scroll(el, true);
		await settled();
		el.expanded.set("opossum");
		await settled();
		const pill = el.shadowRoot?.querySelector<HTMLElement>(".network-pill");
		if (!pill) throw new Error("missing pill");
		scroll(pill, true);
		await settled();
		pill.click();
		await settled();
		const network = el.shadowRoot?.querySelector(".network-panel")?.textContent;
		expect(network).toContain("Relay hop RTT");
		expect(network?.includes("Mars")).toBe(compact);
		expect(network?.includes("Uptime")).toBe(compact);
		// Compact styles hide this panel.
		expect(el.shadowRoot?.querySelector(".boy__panel--right")?.textContent).toContain("Mars");
	}
});

test("full Boy parks in a hidden tab when silent, carries on while sound is on, and handles sound changes around hide/show", async () => {
	const { connection, origin } = lend();
	onTestFinished(() => origin.close());
	const route = origin.route(Moq.Path.from("boy/game/opossum"));
	route.broadcast.createTrack("catalog.json");
	const status = route.broadcast.createTrack("status");
	if (!status) throw new Error("duplicate status track");
	const settled = async () => {
		for (let i = 0; i < 8; i++) await settle();
	};

	// Tab starts hidden: full Boy stays parked until shown, even with a preselected game.
	hideTab(true);
	const el = new MoqBoy();
	el.expanded.set("opossum");
	el.connection = connection;
	document.body.append(el);
	await settled();
	expect(el.games.peek().size).toBe(0);
	expect(status.demand().wanted.peek()).toBe(false);

	// Shown: resumes discovery and opens the expanded game with sound on.
	hideTab(false);
	await settled();
	const first = el.games.peek().get("opossum");
	expect(first).toBeDefined();
	expect(first?.userMuted.peek()).toBe(false);
	expect(status.demand().wanted.peek()).toBe(true);

	// Hide while expanded with sound on -> carries on without tearing down.
	hideTab(true);
	await settled();
	expect(el.games.peek().get("opossum")).toBe(first);
	expect(status.demand().wanted.peek()).toBe(true);

	// Show again -> same game instance still playing.
	hideTab(false);
	await settled();
	expect(el.games.peek().get("opossum")).toBe(first);

	// Turn sound off (mute) while hidden -> parks immediately and remembers mute across show/hide.
	hideTab(true);
	await settled();
	expect(el.games.peek().get("opossum")).toBe(first);
	first?.userMuted.set(true);
	await settled();
	expect(el.games.peek().size).toBe(0);
	expect(status.demand().wanted.peek()).toBe(false);

	hideTab(false);
	await settled();
	const mutedAgain = el.games.peek().get("opossum");
	expect(mutedAgain).toBeDefined();
	expect(mutedAgain).not.toBe(first);
	expect(mutedAgain?.userMuted.peek()).toBe(true);

	// Still muted -> hiding parks again.
	hideTab(true);
	await settled();
	expect(el.games.peek().size).toBe(0);

	// Unmute via the UI button after showing -> hiding now carries on again.
	hideTab(false);
	await settled();
	const muteBtn = el.shadowRoot?.querySelector<HTMLButtonElement>(".boy__util-btn");
	if (!muteBtn) throw new Error("missing mute button");
	expect(muteBtn.textContent).toBe("Unmute");
	muteBtn.click();
	await settled();
	const unmuted = el.games.peek().get("opossum");
	expect(unmuted?.userMuted.peek()).toBe(false);
	hideTab(true);
	await settled();
	expect(el.games.peek().get("opossum")).toBe(unmuted);

	// Volume 0 counts as sound off: synchronous mute/zero-volume before hide parks immediately.
	hideTab(false);
	await settled();
	unmuted?.volume.set(0);
	hideTab(true);
	await settled();
	expect(el.games.peek().size).toBe(0);

	// Restores volume 0 on resume; raising volume restores background audio.
	hideTab(false);
	await settled();
	const quiet = el.games.peek().get("opossum");
	expect(quiet?.volume.peek()).toBe(0);
	quiet?.volume.set(0.5);
	hideTab(true);
	await settled();
	expect(el.games.peek().get("opossum")).toBe(quiet);

	// Returning to the grid with nothing hovered turns sound off and parks while hidden.
	el.expanded.set(undefined);
	await settled();
	expect(el.games.peek().size).toBe(0);

	// Grid with nothing hovered parks on hide; hovering a card carries on until unhovered.
	hideTab(false);
	await settled();
	const gridGame = el.games.peek().get("opossum");
	expect(gridGame).toBeDefined();
	hideTab(true);
	await settled();
	expect(el.games.peek().size).toBe(0);

	hideTab(false);
	await settled();
	const hovered = el.games.peek().get("opossum");
	hovered?.hovered.set(true);
	await settled();
	hideTab(true);
	await settled();
	expect(el.games.peek().get("opossum")).toBe(hovered);
	hovered?.hovered.set(false);
	await settled();
	expect(el.games.peek().size).toBe(0);

	// Compact Boy still parks in a hidden tab even when unmuted.
	hideTab(false);
	el.compact = true;
	scroll(el, true);
	await settled();
	const compactGame = el.games.peek().get("opossum");
	expect(compactGame?.userMuted.peek()).toBe(true);
	compactGame?.userMuted.set(false);
	await settled();
	hideTab(true);
	await settled();
	expect(el.games.peek().size).toBe(0);
});

test("background Boy sound survives a brief retract or reconnect and parks once grace expires", async () => {
	const { connection, origin } = lend();
	onTestFinished(() => origin.close());
	const publish = () => {
		const route = origin.route(Moq.Path.from("boy/game/opossum"));
		route.broadcast.createTrack("catalog.json");
		const status = route.broadcast.createTrack("status");
		if (!status) throw new Error("duplicate status track");
		return { route, status };
	};
	const settled = async () => {
		for (let i = 0; i < 8; i++) await settle();
	};
	const first = publish();
	const el = new MoqBoy();
	el.connection = connection;
	document.body.append(el);
	await settled();
	el.expanded.set("opossum");
	await settled();
	expect(first.status.demand().wanted.peek()).toBe(true);

	// Hide tab with sound on, then retract and re-announce within the 1s grace window.
	hideTab(true);
	first.route.close();
	await settled();
	expect(el.games.peek().size).toBe(0);
	expect(el.expanded.peek()).toBe("opossum");
	expect(el.shadowRoot?.querySelector(".boy__grid")).not.toBeNull();

	await clock.advance(Duration.millis(500));
	const second = publish();
	await settled();
	expect(el.games.peek().has("opossum")).toBe(true);
	expect(second.status.demand().wanted.peek()).toBe(true);

	// A prolonged outage past the 1s grace window collapses expanded and parks the hidden tab.
	second.route.close();
	await settled();
	await clock.advance(Duration.secs(1));
	await settled();
	expect(el.expanded.peek()).toBeUndefined();
	expect(el.shadowRoot?.querySelector(".boy__grid")).toBeNull();

	// Re-announcing while parked does not wake the hidden tab until it is shown.
	const third = publish();
	await settled();
	expect(third.status.demand().wanted.peek()).toBe(false);
	hideTab(false);
	await settled();
	expect(third.status.demand().wanted.peek()).toBe(true);

	// A muted Boy preserves controller selection and delay across hidden-tab park and resume.
	el.expanded.set("opossum");
	await settled();
	const game = el.games.peek().get("opossum");
	game?.controllers.set(2);
	game?.controller.set(1);
	game?.delay.set(Duration.millis(250));
	game?.userMuted.set(true);
	hideTab(true);
	await settled();
	expect(el.games.peek().size).toBe(0);

	hideTab(false);
	await settled();
	const resumed = el.games.peek().get("opossum");
	expect(resumed?.userMuted.peek()).toBe(true);
	expect(resumed?.controller.peek()).toBe(1);
	expect(resumed?.delay.peek()).toEqual(Duration.millis(250));
});
