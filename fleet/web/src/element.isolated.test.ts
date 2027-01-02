import { afterEach, beforeEach, expect, onTestFinished, spyOn, test } from "bun:test";
import { Duration, type Installed, wall, yieldNow } from "@moq/clock";
import { Manual } from "@moq/clock/test";
import * as Json from "@moq/json";
import * as Moq from "@moq/net";
import { focusWindow, restingPad, stubFrames, stubPads } from "../../../shared/test/gamepad.ts";
import { hideTab, lend, scroll } from "../../../shared/test/test-dom.ts";
import scans from "../../fixtures/lidar.json";
import { FleetControl } from "./controls.ts";
import { FleetController } from "./fleet.ts";
import type { ControlInput, FleetAgent, FleetStatus } from "./schemas.ts";

let clock: Manual;
let installed: Installed;
beforeEach(() => {
	clock = new Manual();
	installed = clock.install();
});
afterEach(() => {
	document.body.replaceChildren();
	installed.close();
});

const { default: MoqFleet } = await import("./element.ts");

const settle = async () => {
	for (let i = 0; i < 10; i++) await yieldNow();
};

function agent(
	id: string,
	lease: Partial<FleetAgent["lease"]> = {},
	video: "ok" | "unavailable" | "sd_fallback" = "ok",
): FleetAgent {
	return {
		id,
		kind: "car",
		cameras: [{ id: "front", video_state: video }],
		pose: { x: 0, y: 0, z: 0, yaw: 0, pitch: 0, roll: 0, speed: 3 },
		lease: {
			mode: lease.driver_id ? "piloted" : "autonomous",
			driver_id: null,
			cmd_seq: null,
			cmd_sent_ms: null,
			...lease,
		},
	};
}

/** A lent relay whose worker publishes the given agents, played by one element. */
async function fleet(attributes = "") {
	const { connection, origin } = lend();
	const route = origin.route(Moq.Path.from("fleet/status"));
	const track = route.broadcast.createTrack("status", { timescale: Moq.Time.Timescale.MICRO });
	if (!track) throw new Error("the status track already exists");
	const producer = new Json.Snapshot.Producer<FleetStatus>({ track, deltas: false });
	document.body.innerHTML = `<moq-fleet ${attributes}></moq-fleet>`;
	const el = document.querySelector("moq-fleet");
	if (!el) throw new Error("the page did not render");
	onTestFinished(() => {
		el.remove();
		origin.close();
	});
	el.connection = connection;
	await settle();

	let seq = 0;
	const publish = async (...agents: FleetAgent[]) => {
		seq++;
		const capacity = { hd_active: 0, hd_max: null, sd_active: 0, sd_max: null, degraded: false };
		producer.update(
			{ version: 1, seq, timestamp_us: seq, parked: false, capacity, agents },
			Moq.Time.Timestamp.fromMicros(seq),
		);
		await settle();
	};
	/** Publish a value the status schema may reject. */
	const publishRaw = async (value: unknown) => {
		producer.update(value as FleetStatus, Moq.Time.Timestamp.fromMicros(++seq));
		await settle();
	};
	const find = <T extends HTMLElement>(selector: string) => {
		const found = el.shadowRoot?.querySelector<T>(selector);
		if (!found) throw new Error(`missing ${selector}`);
		return found;
	};
	const press = (type: "keydown" | "keyup", code: string, init: KeyboardEventInit = {}) =>
		find("canvas").dispatchEvent(new KeyboardEvent(type, { ...init, code, bubbles: true, cancelable: true }));
	return { el, connection, origin, publish, publishRaw, find, press };
}

/** The viewers currently claiming `id`. */
function claims(origin: Moq.Origin.Producer, id: string) {
	const live = new Set<string>();
	const announced = origin.announced(Moq.Path.from("viewer/fleet", id));
	onTestFinished(() => announced.close());
	void (async () => {
		for (;;) {
			const next = await announced.next();
			if (!next) return;
			const viewer = next.prefix.split("/").at(-1) ?? "";
			if (next.kind === "absent") live.delete(viewer);
			else live.add(viewer);
		}
	})();
	return live;
}

test("the element registers and stays idle while paused or off screen", async () => {
	expect(customElements.get("moq-fleet")).toBe(MoqFleet);
	const { el } = await fleet("paused");
	expect(el.shadowRoot?.querySelector(".board")).toBeNull();
	el.paused = false;
	expect(el.shadowRoot?.querySelector(".board")).not.toBeNull();

	el.compact = true;
	expect(el.shadowRoot?.querySelector(".board")).toBeNull();
	scroll(el, true);
	expect(el.shadowRoot?.querySelector(".board")).not.toBeNull();
	scroll(el, false);
	expect(el.shadowRoot?.querySelector(".board")).toBeNull();
});

test("a mounted fleet leaves the main landmark to its host page", async () => {
	const { el, find } = await fleet();
	expect(find(".board").localName).toBe("div");
	expect(el.shadowRoot?.querySelector("main, [role=main]")).toBeNull();
});

test("the map stays a named region of agent buttons in every status state", async () => {
	const { el, publish, publishRaw, find } = await fleet();
	const expectMap = (...labels: string[]) => {
		const map = find(".fleet-map");
		expect(map.localName).toBe("section");
		expect(map.getAttribute("aria-label")).toBe("Fleet agents");
		expect(map.getAttribute("role")).toBeNull();
		const cards = [...find(".agent-list").children];
		// The icon says the kind. A label on the button would hide the state and speed it shows.
		expect(cards.map((card) => card.getAttribute("aria-label"))).toEqual(labels.map(() => null));
		const named = (card: Element) =>
			[card.querySelector('[role="img"]')?.getAttribute("aria-label"), card.querySelector("bdi")?.textContent].join(
				" ",
			);
		expect(cards.map(named)).toEqual(labels);
		for (const card of cards) {
			expect(card.localName).toBe("button");
			expect(card.getAttribute("type")).toBe("button");
			expect(card.getAttribute("role")).toBeNull();
			expect((card as HTMLButtonElement).disabled).toBe(false);
			(card as HTMLButtonElement).click();
			expect(el.shadowRoot?.activeElement).toBe(find("canvas"));
			(card as HTMLButtonElement).focus();
			expect(el.shadowRoot?.activeElement).toBe(card);
		}
	};
	expectMap();
	await publish(agent("car-1"), agent("car-2"));
	expectMap("car car-1", "car car-2");
	await publish();
	expect(find(".notice").textContent).toBe("0 agents online");
	expectMap();
	await publish(agent("car-1"));
	await publishRaw({ version: "invalid" });
	expect(find(".notice").textContent).toBe("Invalid fleet status");
	expectMap();
	expect(find(".status").textContent).toBe("Invalid fleet status");
});

test("the element plays a lent connection and leaves it open", async () => {
	const { el, connection, origin, publish, find } = await fleet();
	await publish(agent("car-1"), agent("car-2"));
	expect(find(".notice").textContent).toBe("2 agents online");
	el.remove();
	await settle();
	expect(connection.status.peek()).toBe("connected");
	expect(origin.closed.peek()).toBeUndefined();
	el.connection = undefined;
	expect(el.connection).not.toBe(connection);
});

test("a viewer claims a free agent and drives it until another pilot takes it", async () => {
	const { origin, publish, find, press } = await fleet();
	const live = claims(origin, "car-1");
	await publish(agent("car-1"));
	find(".agent").click();
	await settle();
	await publish(agent("car-1"));
	press("keydown", "KeyW");
	await settle();
	expect(live.size).toBe(1);
	const [viewer] = live;

	// The worker has yet to award the lease.
	await publish(agent("car-1"));
	expect([...live]).toEqual([viewer]);

	const broadcast = await origin.request(Moq.Path.from("viewer/fleet/car-1", viewer)).broadcast();
	const commands = new Json.Snapshot.Consumer<ControlInput>({ track: broadcast.track("control") });
	onTestFinished(() => commands.close());
	const command = (await commands.next())?.value;
	expect(command).toMatchObject({ type: "control", kind: "car", throttle: 1 });
	if (!command) throw new Error("no command");

	const lease = { driver_id: viewer, cmd_seq: command.seq, cmd_sent_ms: command.sent_ms };
	await clock.advance(Duration.millis(20));
	await publish(agent("car-1", lease));
	expect(find(".agent").className).toContain("agent--piloted");
	const pill = find(".network-pill");
	scroll(pill, true);
	await settle();
	expect(pill.textContent).toContain("Control 20 ms");
	pill.click();
	await settle();
	expect(find(".network-panel").textContent).toContain("Control RTT20 ms");
	// Status repeats the echo until a newer command reaches it.
	await publish(agent("car-1", lease));
	await clock.advance(Duration.millis(250));
	expect(pill.textContent).toContain("Control 20 ms");

	find(".fleet-actions button:last-child").click();
	await settle();
	// Release is also an outside click, so the next reading is at the collapsed cadence.
	expect(pill.getAttribute("aria-expanded")).toBe("false");
	await clock.advance(Duration.secs(1));
	expect(pill.textContent).toContain("Relay");
	pill.click();
	await settle();
	expect(find(".network-panel").textContent).not.toContain("Control RTT");
	press("keydown", "KeyW");
	await settle();
	expect(live.size).toBe(1);

	await publish(agent("car-1", { driver_id: "rival" }));
	expect(live.size).toBe(0);
	expect(find(".fleet-hud").textContent).toContain("Spectating");
	press("keydown", "KeyW");
	await settle();
	expect(live.size).toBe(0);

	// Free again, with nothing left held.
	press("keyup", "KeyW");
	await publish(agent("car-1"));
	expect(live.size).toBe(0);
	press("keydown", "KeyA");
	await settle();
	expect(live.size).toBe(1);
});

test("the focused card and HUD ignore a delayed echo after release", async () => {
	const { origin, publish, find, press, el } = await fleet();
	const live = claims(origin, "car-1");
	await publish(agent("car-1"));
	find(".agent").click();
	await settle();
	press("keydown", "KeyW");
	await settle();
	const [viewer] = live;
	expect(viewer).toBeDefined();
	const mine = agent("car-1", { driver_id: viewer });
	await publish(mine);
	find(".fleet-actions button:last-child").click();
	await settle();
	expect(find(".agent").className).toContain("agent--autonomous");
	expect(find(".fleet-hud").textContent).not.toContain("Spectating");
	await publish(mine, agent("car-2", { driver_id: viewer }));
	expect(live.size).toBe(0);
	expect(find(".agent").className).toContain("agent--autonomous");
	expect(find(".fleet-hud").textContent).not.toContain("Spectating");
	expect(el.shadowRoot?.querySelectorAll(".agent")[1].className).toContain("agent--spectator");
	press("keydown", "KeyW");
	await settle();
	expect(live.size).toBe(1);
});

test("clicking the stage while the fleet is away keeps the selected agent", async () => {
	const { publish, find, el } = await fleet();
	await publish(agent("car-1"), agent("car-2"));
	el.shadowRoot?.querySelectorAll<HTMLElement>(".agent")[1].click();
	await settle();
	expect(find(".identity").textContent).toBe("car-2");
	await publish();
	find("canvas").click();
	await settle();
	await publish(agent("car-1"), agent("car-2"));
	expect(find(".identity").textContent).toBe("car-2");
});

test("an agent already piloted cannot be claimed before the next snapshot", async () => {
	const { origin, publish, find, press } = await fleet();
	const live = claims(origin, "car-1");
	await publish(agent("car-1", { driver_id: "rival" }));
	find(".agent").click();
	await settle();
	press("keydown", "KeyW");
	await settle();
	expect(live.size).toBe(0);
});

test("touch claims the agent, and losing it, switching or respawning lets go of every pad", async () => {
	const { origin, publish, find, el } = await fleet();
	const live = claims(origin, "car-1");
	await publish(agent("car-1"), agent("car-2"));
	const card = (index: number) => el.shadowRoot?.querySelectorAll<HTMLElement>(".agent")[index]?.click();
	const touch = (type: string, name: string, pointerId: number) =>
		find(
			name === "forward" ? '[data-touch-group="pedal"][data-touch="forward"]' : `[data-touch="${name}"]`,
		).dispatchEvent(new PointerEvent(type, { bubbles: true, cancelable: true, pointerId, pointerType: "touch" }));
	const held = () =>
		[...(el.shadowRoot?.querySelectorAll<HTMLElement>("[data-pressed]") ?? [])].map((pad) => pad.dataset.touch);
	const hold = async () => {
		touch("pointerdown", "left", 1);
		touch("pointerdown", "forward", 2);
		await settle();
		expect(held()).toEqual(["left", "forward"]);
	};

	card(0);
	await settle();
	await publish(agent("car-1"), agent("car-2"));
	await hold();
	expect(live.size).toBe(1);
	const [viewer = ""] = live;
	const broadcast = await origin.request(Moq.Path.from("viewer/fleet/car-1", viewer)).broadcast();
	const commands = new Json.Snapshot.Consumer<ControlInput>({ track: broadcast.track("control") });
	onTestFinished(() => commands.close());
	expect((await commands.next())?.value).toMatchObject({ kind: "car", throttle: 1, steer: 1 });

	find(".fleet-actions button").click();
	expect(held()).toEqual([]);

	await hold();
	card(1);
	await settle();
	expect(held()).toEqual([]);

	await publish(agent("car-1"), agent("car-2"));
	await hold();
	await publish(agent("car-1"), agent("car-2", { driver_id: "rival" }));
	expect(held()).toEqual([]);
	// A spectator's pads do nothing.
	touch("pointerdown", "left", 3);
	expect(held()).toEqual([]);
});

test("browser shortcuts neither drive nor leave a key held", async () => {
	const { origin, publish, find, press } = await fleet();
	const live = claims(origin, "car-1");
	await publish(agent("car-1"));
	find(".agent").click();
	await settle();
	for (const modifier of ["ctrlKey", "metaKey", "altKey"]) {
		// Not prevented, so the browser still acts on it.
		expect(press("keydown", "KeyD", { [modifier]: true })).toBe(true);
	}
	await settle();
	expect(live.size).toBe(0);
	expect(press("keydown", "KeyD")).toBe(false);
	await settle();
	expect(live.size).toBe(1);
});

/** A focused car, and the commands this viewer publishes for it. */
async function pilot(video: "ok" | "unavailable" = "ok") {
	const opened = await fleet();
	const { origin, publish, find } = opened;
	const live = claims(origin, "car-1");
	await publish(agent("car-1", {}, video));
	find(".agent").click();
	await settle();
	/** What the worker would read now. */
	const command = async () => {
		await settle();
		const [viewer] = live;
		if (!viewer) return undefined;
		const broadcast = await origin.request(Moq.Path.from("viewer/fleet/car-1", viewer)).broadcast();
		const commands = new Json.Snapshot.Consumer<ControlInput>({ track: broadcast.track("control") });
		try {
			return (await commands.next())?.value;
		} finally {
			commands.close();
		}
	};
	return { ...opened, live, command };
}

test("a focused stage schedules no frame until a gamepad connects, nor after the last one leaves", async () => {
	const frames = stubFrames();
	const pads = stubPads();
	const { el } = await pilot();
	expect(frames.pending).toBe(0);
	const pad = restingPad();
	const other = restingPad(1);
	pads.plug(pad);
	pads.plug(other);
	await settle();
	for (let i = 0; i < 3; i++) expect(frames.run()).toBe(1);
	pads.unplug(other);
	expect(frames.run()).toBe(1);
	pads.unplug(pad);
	await settle();
	expect(frames.pending).toBe(0);

	// Nor does anything poll for a stage that has gone.
	pads.plug(restingPad());
	await settle();
	expect(frames.pending).toBe(1);
	el.remove();
	await settle();
	expect(frames.pending).toBe(0);
	pads.plug(restingPad());
	expect(frames.pending).toBe(0);
});

test("a gamepad connected before the stage mounted, or while the tab was hidden, still drives", async () => {
	onTestFinished(() => hideTab(false));
	const frames = stubFrames();
	const first = restingPad();
	const pads = stubPads(first);
	const { command, find } = await pilot();
	expect(frames.run()).toBe(1);
	first.axes[1] = -1;
	frames.run();
	expect(await command()).toMatchObject({ throttle: 1 });

	pads.unplug(first);
	expect(await command()).toMatchObject({ throttle: 0 });
	hideTab(true);
	const second = restingPad();
	pads.plug(second, false);
	expect(frames.pending).toBe(0);
	hideTab(false);
	await settle();
	find(".agent").click();
	await settle();
	expect(frames.run()).toBe(1);
	second.axes[1] = -0.5;
	frames.run();
	expect(await command()).toMatchObject({ throttle: 0.5 });
});

test("a frame that may not read gamepads never polls", async () => {
	const frames = stubFrames();
	stubPads(restingPad()).denied = true;
	await pilot();
	window.dispatchEvent(new Event("gamepadconnected"));
	await settle();
	expect(frames.pending).toBe(0);
});

for (const [why, leave] of [
	["a disconnect", (pads, pad) => pads.unplug(pad)],
	["losing the window", () => focusWindow(false)],
	["hiding the tab", () => hideTab(true)],
	["leaving the stage", (_pads, _pad, canvas) => canvas.blur()],
] as [string, (pads: ReturnType<typeof stubPads>, pad: ReturnType<typeof restingPad>, canvas: HTMLElement) => void][]) {
	test(`${why} lets go of a deflected stick at once and stops polling`, async () => {
		onTestFinished(() => hideTab(false));
		const frames = stubFrames();
		const pad = restingPad();
		const pads = stubPads(pad);
		const { command, find } = await pilot();
		frames.run();
		pad.axes[1] = -1;
		frames.run();
		expect(await command()).toMatchObject({ throttle: 1 });
		leave(pads, pad, find("canvas"));
		// No frame has run since. Hiding the tab parks the whole embed and drops the claim.
		if (why === "hiding the tab") expect(await command()).toBeUndefined();
		else expect(await command()).toMatchObject({ throttle: 0 });
		expect(frames.pending).toBe(0);
	});
}

test("a gamepad drives only while the window and the stage have focus", async () => {
	const frames = stubFrames();
	const pad = restingPad(1);
	stubPads(pad);
	const { live, find } = await pilot();
	frames.run();
	focusWindow(false);
	pad.axes[1] = -1;
	await settle();
	expect(frames.run()).toBe(0);
	expect(live.size).toBe(0);
	find("canvas").blur();
	focusWindow(true);
	await settle();
	expect(frames.run()).toBe(0);
	find("canvas").focus();
	frames.run();
	await settle();
	expect(live.size).toBe(1);
});

test("without video, neither touch, keys nor a gamepad drive", async () => {
	const frames = stubFrames();
	const pad = restingPad();
	stubPads(pad);
	const { live, command, press, publish, find } = await pilot("unavailable");
	const drive = async () => {
		const held = { bubbles: true, cancelable: true, pointerId: 1, pointerType: "touch" };
		find('[data-touch-group="pedal"][data-touch="forward"]').dispatchEvent(new PointerEvent("pointerdown", held));
		await settle();
		const touched = live.size;
		// Not left to scroll the page.
		expect(press("keydown", "KeyW")).toBe(false);
		await settle();
		const keyed = live.size;
		press("keyup", "KeyW");
		frames.run();
		pad.axes[1] = -1;
		frames.run();
		await settle();
		pad.axes[1] = 0;
		frames.run();
		return { touched, keyed, steered: live.size };
	};
	expect(await drive()).toEqual({ touched: 0, keyed: 0, steered: 0 });
	expect(find(".status").textContent).toBe("Waiting for video");
	expect(find(".hints").textContent).toBe("");

	// Losing the picture lets go of what is held.
	await publish(agent("car-1"));
	press("keydown", "KeyW");
	expect(await command()).toMatchObject({ throttle: 1 });
	await publish(agent("car-1", {}, "unavailable"));
	expect(await command()).toMatchObject({ throttle: 0 });
	press("keyup", "KeyW");
	await publish(agent("car-1"));
	frames.run();
	pad.axes[1] = -1;
	frames.run();
	expect(await command()).toMatchObject({ throttle: 1 });
	await publish(agent("car-1", {}, "unavailable"));
	expect(await command()).toMatchObject({ throttle: 0 });
	frames.run();
	expect(await command()).toMatchObject({ throttle: 0 });

	// Statuses without video are not input, so the idle lease still ends.
	expect(live.size).toBe(1);
	await clock.advance(Duration.secs(20));
	await publish(agent("car-1", {}, "unavailable"));
	await clock.advance(Duration.secs(11));
	await settle();
	expect(live.size).toBe(0);
});

test("a touch tap acts once, and only when the same finger pressed the button", async () => {
	const acted = {
		Respawn: spyOn(FleetControl.prototype, "respawn"),
		Release: spyOn(FleetControl.prototype, "release"),
	};
	onTestFinished(() => {
		for (const spy of Object.values(acted)) spy.mockRestore();
	});
	const { find, press } = await pilot();
	for (const name of ["Respawn", "Release"] as const) {
		press("keydown", "KeyW");
		press("keyup", "KeyW");
		await settle();
		const button = find<HTMLButtonElement>(`[aria-label="${name}"]`);
		const spy = acted[name];
		button.getBoundingClientRect = () => new DOMRect(0, 0, 40, 40);
		const touch = (type: string, pointerId: number, clientX = 20, target: Element = button) =>
			target.dispatchEvent(
				new PointerEvent(type, {
					bubbles: true,
					composed: true,
					pointerId,
					pointerType: "touch",
					clientX,
					clientY: 20,
				}),
			);
		// Safari's click is a plain MouseEvent, without a pointerType.
		const safari = () => button.dispatchEvent(new MouseEvent("click", { bubbles: true, detail: 1 }));

		touch("pointerdown", 1, 200, find("canvas"));
		touch("pointerup", 1);
		expect(spy).toHaveBeenCalledTimes(0);
		// Another finger's press is not this one's.
		touch("pointerdown", 2);
		touch("pointerup", 1);
		expect(spy).toHaveBeenCalledTimes(0);
		// Sliding off, or scrolling, takes it back.
		touch("pointerup", 2, 200);
		touch("pointerdown", 3);
		touch("pointercancel", 3);
		touch("pointerup", 3);
		expect(spy).toHaveBeenCalledTimes(0);

		touch("pointerdown", 4);
		touch("pointerup", 4);
		// Before effects can disable the button.
		safari();
		expect(spy).toHaveBeenCalledTimes(1);
		await settle();

		// A finger beside one on a pad gets no click, which must not cost the next mouse or key press.
		for (const click of [
			() => {
				button.dispatchEvent(new PointerEvent("pointerdown", { bubbles: true, pointerId: 9, pointerType: "mouse" }));
				button.dispatchEvent(new PointerEvent("click", { bubbles: true, pointerType: "mouse", detail: 1 }));
			},
			() => button.click(),
		]) {
			press("keydown", "KeyW");
			press("keyup", "KeyW");
			await settle();
			touch("pointerdown", 5);
			touch("pointerup", 5);
			press("keydown", "KeyW");
			press("keyup", "KeyW");
			await settle();
			spy.mockClear();
			click();
			expect(spy).toHaveBeenCalledTimes(1);
			await settle();
		}
	}
});

test("hovering previews another agent, but never while piloting", async () => {
	const { el, publish, find, press } = await fleet();
	const agents = [agent("car-1"), agent("car-2", {}, "unavailable")];
	await publish(...agents);
	find(".agent").click();
	await settle();
	const second = el.shadowRoot?.querySelectorAll(".agent")[1];
	const hud = find(".fleet-hud");
	second?.dispatchEvent(new PointerEvent("pointerenter", { pointerType: "mouse" }));
	await settle();
	expect(hud.textContent).toContain("HD");
	second?.dispatchEvent(new PointerEvent("pointermove", { pointerType: "mouse", movementX: 1 }));
	await settle();
	expect(hud.textContent).toContain("SD");
	expect(hud.textContent).toContain("No video");
	second?.dispatchEvent(new PointerEvent("pointerleave", { pointerType: "mouse" }));
	await settle();
	expect(hud.textContent).toContain("HD");

	press("keydown", "KeyW");
	second?.dispatchEvent(new PointerEvent("pointermove", { pointerType: "mouse", movementX: 1 }));
	await settle();
	expect(hud.textContent).toContain("HD");
	expect(hud.textContent).not.toContain("No video");
});

test("previewing a LiDAR robot leaves the focused car drivable", async () => {
	const { origin, publish, find, press } = await fleet();
	const live = claims(origin, "car-1");
	const car = agent("car-1");
	const robot = {
		...agent("robot-04"),
		kind: "robot" as const,
		cameras: [],
		sensors: [{ id: "lidar", active: false }],
	};
	await publish(car, robot);
	find(".agent").click();
	await settle();
	find('[data-agent="robot-04"]').dispatchEvent(
		new PointerEvent("pointermove", { pointerType: "mouse", movementX: 1 }),
	);
	await settle();
	expect(find(".rendition").textContent).toBe("LiDAR");
	expect(find(".fleet-touch").hidden).toBe(false);
	press("keydown", "KeyW");
	await settle();
	expect(live.size).toBe(1);
	await publish(car, robot);
	expect(find(".identity").textContent).toBe("car-1");
});

test("previewing another vehicle never lets a viewer drive an unseen LiDAR robot", async () => {
	const { origin, publish, find, press } = await fleet();
	const live = claims(origin, "robot-04");
	const robot = {
		...agent("robot-04"),
		kind: "robot" as const,
		cameras: [],
		sensors: [{ id: "lidar", active: false }],
	};
	await publish(robot, agent("car-1"));
	find('[data-agent="robot-04"]').click();
	await settle();
	expect(find(".fleet-touch").hidden).toBe(true);
	find('[data-agent="car-1"]').dispatchEvent(new PointerEvent("pointermove", { pointerType: "mouse", movementX: 1 }));
	await settle();
	expect(find(".identity").textContent).toBe("car-1");
	expect(find(".fleet-touch").hidden).toBe(true);
	press("keydown", "KeyW");
	await settle();
	expect(live.size).toBe(0);
});

test("actions are offered only when they can act", async () => {
	const { el, publish, find, press } = await fleet();
	const enabled = () =>
		[...(el.shadowRoot?.querySelectorAll<HTMLButtonElement>(".fleet-actions button") ?? [])]
			.filter((button) => !button.disabled)
			.map((button) => button.textContent);
	await publish(agent("car-1"));
	expect(enabled()).toEqual([]);
	find(".agent").click();
	await settle();
	expect(enabled()).toEqual([]);
	press("keydown", "KeyW");
	await settle();
	expect(enabled()).toEqual(["Respawn", "Release"]);
	find(".fleet-actions button:last-child").click();
	await settle();
	expect(enabled()).toEqual([]);
});

test("a card keeps its elements across snapshots, so a click in progress lands", async () => {
	const { publish, find } = await fleet();
	await publish(agent("car-1"));
	const state = find(".agent small");
	expect(state.textContent).toBe("Auto");
	await publish(agent("car-1", { driver_id: "rival" }));
	expect(find(".agent small")).toBe(state);
	expect(state.textContent).toBe("Live pilot");
	expect(find(".agent .metric").textContent).toBe("3.0 m/s");
	state.click();
	await settle();
	expect(find(".fleet-hud").textContent).toContain("HD");
});

test("a compact stage explains the agent it shows by default", async () => {
	const { el, publish, find } = await fleet("compact");
	scroll(el, true);
	await settle();
	await publish(agent("car-1", { driver_id: "rival" }, "unavailable"), agent("car-2"));
	const hud = find(".fleet-hud");
	expect(hud.textContent).toContain("No video");
	expect(hud.textContent).toContain("Spectating");
	expect(hud.textContent).toContain("video latency —");

	find(".fleet-switcher button:last-child").click();
	await settle();
	expect(hud.textContent).not.toContain("No video");
	expect(hud.textContent).not.toContain("Spectating");
});

test("video latency is how far the painted frame trails the newest received one", async () => {
	const { connection, publish } = await fleet();
	const controller = new FleetController({ connection });
	onTestFinished(() => controller.close());
	expect(controller.videoLatency()).toBeUndefined();
	await publish(agent("car-1"));
	// Stand in for the decoder and renderer, which need WebCodecs.
	const { video, renderer } = controller.player;
	const stats = video.out.stats as Moq.Signals.Signal<ReturnType<typeof video.out.stats.peek>>;
	const arrival = { timestamp: Duration.millis(5_000), wall: wall() };
	stats.set({ frames: 1, bytes: 1, late: 0, errors: 0, stalls: 0, stalled: Duration.ZERO, arrival });
	expect(controller.videoLatency()).toBeUndefined();
	Object.assign(renderer.out.timestamp, { peek: () => Duration.millis(4_960) });
	expect(controller.videoLatency()).toBe(40);
	// It grows while nothing arrives.
	await clock.advance(Duration.millis(10));
	expect(controller.videoLatency()).toBe(50);
});

test("the stage shows video latency while the network pill is off screen", async () => {
	const videoLatency = spyOn(FleetController.prototype, "videoLatency").mockReturnValue(40);
	onTestFinished(() => videoLatency.mockRestore());
	const { publish, find } = await fleet();
	await publish(agent("car-1"));
	scroll(find(".network-pill"), false);
	await clock.advance(Duration.secs(1));
	expect(find(".latency").textContent).toBe("video latency 40 ms");
	videoLatency.mockReturnValue(55);
	await clock.advance(Duration.secs(1));
	expect(find(".latency").textContent).toBe("video latency 55 ms");
	// A hidden tab stops reading, and catches up at once when it shows again.
	onTestFinished(() => hideTab(false));
	hideTab(true);
	await settle();
	videoLatency.mockClear();
	videoLatency.mockReturnValue(70);
	await clock.advance(Duration.secs(3));
	expect(videoLatency).not.toHaveBeenCalled();
	hideTab(false);
	await settle();
	expect(find(".latency").textContent).toBe("video latency 70 ms");
});

test("video waits for status, keeps demand during failure and drops the HD hold on switch or teardown", async () => {
	const { el, origin, publish, find } = await fleet();
	const camera = (id: string) => {
		const { broadcast } = origin.route(Moq.Path.from("fleet", id, "front.hang"));
		const wanted = (name: string) => {
			const track = broadcast.createTrack(name);
			if (!track) throw new Error("duplicate track");
			return track.demand().wanted;
		};
		return { catalog: wanted("catalog.json"), hd: wanted("hd") };
	};
	const bogus = camera("none");
	const first = camera("car-1");
	const second = camera("car-2");
	await settle();
	expect(bogus.catalog.peek()).toBe(false);
	const fallback = agent("car-1", {}, "sd_fallback");
	const unavailable = agent("car-2", {}, "unavailable");
	await publish(fallback, unavailable);
	expect(first.catalog.peek()).toBe(true);
	expect(first.hd.peek()).toBe(false);
	find(".agent").click();
	await settle();
	expect(find(".fleet-hud").textContent).toContain("SD fallback");
	expect(first.hd.peek()).toBe(true);
	const other = el.shadowRoot?.querySelectorAll(".agent")[1];
	other?.dispatchEvent(new PointerEvent("pointermove", { pointerType: "mouse", movementX: 1 }));
	await settle();
	expect(first.hd.peek()).toBe(false);
	expect(second.catalog.peek()).toBe(true);
	expect(second.hd.peek()).toBe(false);
	// Disconnect removes the hovered card without a pointerleave. Resume the focused camera.
	el.status = "fleet/other-status";
	await settle();
	expect(second.catalog.peek()).toBe(false);
	el.status = "fleet/status";
	await settle();
	expect(first.hd.peek()).toBe(true);
	await publish(agent("car-1"));
	expect(first.hd.peek()).toBe(false);
	expect(find(".fleet-hud").textContent).toContain("HD");
	await publish(fallback);
	expect(first.hd.peek()).toBe(true);
	el.remove();
	await settle();
	expect(first.hd.peek()).toBe(false);
	expect(first.catalog.peek()).toBe(false);
});

test("spectating exposes only a safe pilot tag and jumps to a free camera of the same kind", async () => {
	const { el, publish, find } = await fleet();
	const raw = `secret-visitor-<svg onload=alert(1)>\u202e${"z".repeat(4096)}`;
	const occupied = agent("car-1", { driver_id: raw });
	const robot = { ...agent("robot-1"), kind: "robot" as const };
	const blind = agent("car-2", {}, "unavailable");
	await publish(occupied, robot, blind);
	find(".marker").click();
	await settle();
	const jump = find<HTMLButtonElement>(".jump");
	expect(jump.disabled).toBe(true);
	await publish(occupied, robot, blind, agent("car-3", { driver_id: "busy" }), agent("car-4", {}, "sd_fallback"));
	expect(find(".count").textContent).toBe("2 live pilots");
	expect(find(".spectating strong").textContent).toMatch(/^Spectating live driver · Pilot #[0-9a-f]{4}$/);
	expect(el.shadowRoot?.innerHTML).not.toContain("secret-visitor");
	expect(find(".marker .badge").textContent).toBe("Live pilot");
	expect(find(".agent .pill").textContent).toBe("Live pilot");
	expect(find(".marker.no-video").getAttribute("aria-label")).toContain("No video");
	expect(jump.disabled).toBe(false);
	jump.click();
	await settle();
	expect(find(".identity").textContent).toBe("car-4");
	expect(find(".warning").textContent).toBe("SD fallback");
	expect(find(".spectating").hidden).toBe(true);
	expect(el.shadowRoot?.activeElement).toBe(find("canvas"));
});

test("unsupported IDs, malformed kinds, duplicated agents and unsafe camera names cannot allocate viewer routes or markers", async () => {
	const good = agent("car-1");
	for (const agents of [
		[good, good],
		[agent("../car-1")],
		[agent("x".repeat(256))],
		[{ ...good, kind: "<svg>" }],
		[{ ...good, sensors: [{ id: "..", active: false }] }],
		[{ ...good, sensors: [{ id: "/lidar", active: false }] }],
		[
			{
				...good,
				sensors: [
					{ id: "lidar", active: false },
					{ id: "lidar", active: true },
				],
			},
		],
		[{ ...good, cameras: [{ id: "../other", video_state: "ok" }] }],
	]) {
		const { el, publishRaw, find } = await fleet();
		await publishRaw({
			version: 1,
			seq: 1,
			timestamp_us: 1,
			parked: false,
			capacity: { hd_active: 0, hd_max: null, sd_active: 0, sd_max: null, degraded: false },
			agents,
		});
		expect(find(".notice").textContent).toBe("Invalid fleet status");
		expect(el.shadowRoot?.querySelector(".marker,.agent")).toBeNull();
		el.remove();
	}
});

test("map focus, filter and keycaps follow the vehicle kind", async () => {
	const { el, find, publish, press } = await fleet();
	await publish(agent("car-1"), { ...agent("robot-1"), kind: "robot" }, { ...agent("drone-1"), kind: "drone" });
	for (const [kind, hint] of [
		["car", "Brake"],
		["robot", "Turn"],
		["drone", "Altitude"],
	]) {
		const marker = find(`[data-marker="${kind}-1"]`);
		const previous = find(".identity").textContent;
		marker.dispatchEvent(new PointerEvent("pointerenter", { pointerType: "mouse" }));
		await settle();
		expect(find(".identity").textContent).toBe(previous);
		marker.dispatchEvent(new PointerEvent("pointermove", { pointerType: "mouse", movementX: 1 }));
		await settle();
		expect(find(".identity .icon").dataset.icon).toBe(kind);
		expect(find(".hints").textContent).toContain(hint);
		marker.click();
		await settle();
		expect(marker.getAttribute("aria-pressed")).toBe("true");
	}
	press("keydown", "ShiftRight");
	await settle();
	expect(find("kbd.held").textContent).toBe("Shift");
	press("keyup", "ShiftRight");
	find(".filters button:last-child").click();
	await settle();
	expect(el.shadowRoot?.querySelector("kbd.held")).toBeNull();
	expect(el.shadowRoot?.querySelectorAll(".agent:not([hidden])")).toHaveLength(1);
	expect(el.shadowRoot?.querySelectorAll(".marker")).toHaveLength(3);
});

test("the map coalesces frames and parks when unchanged, hidden, offscreen or paused", async () => {
	const { el, find, publish } = await fleet();
	const request = globalThis.requestAnimationFrame;
	const cancel = globalThis.cancelAnimationFrame;
	const pending = new Map<number, FrameRequestCallback>();
	let id = 0;
	globalThis.requestAnimationFrame = (callback) => {
		pending.set(++id, callback);
		return id;
	};
	globalThis.cancelAnimationFrame = (key) => {
		pending.delete(key);
	};
	onTestFinished(() => {
		globalThis.requestAnimationFrame = request;
		globalThis.cancelAnimationFrame = cancel;
		hideTab(false);
	});
	const move = async (x: number) => {
		const car = agent("car-1");
		car.pose.x = x;
		await publish(car);
	};
	scroll(find(".yard"), true);
	await move(1);
	await move(2);
	await move(3);
	expect(pending.size).toBe(1);
	await clock.advance(Duration.millis(34));
	for (const [key, callback] of [...pending]) {
		pending.delete(key);
		callback(0);
	}
	await move(3);
	expect(pending.size).toBe(0);
	await move(4);
	expect(pending.size).toBe(1);
	hideTab(true);
	await move(5);
	expect(pending.size).toBe(0);
	hideTab(false);
	await settle();
	scroll(find(".yard"), true);
	await move(6);
	expect(pending.size).toBe(1);
	scroll(find(".yard"), false);
	await move(7);
	expect(pending.size).toBe(0);
	scroll(find(".yard"), true);
	await move(8);
	expect(pending.size).toBe(1);
	el.paused = true;
	await settle();
	expect(pending.size).toBe(0);
});

test("worker names are independent of kind and only the DOM has a roster budget", async () => {
	const { el, connection, publish, find } = await fleet();
	const headless = new FleetController({ connection });
	onTestFinished(() => headless.close());
	const agents = [
		agent("car1"),
		{ ...agent("bot1"), kind: "robot" as const },
		{ ...agent("fly1"), kind: "drone" as const },
		...Array.from({ length: 62 }, (_, i) => agent(`custom ${i}`)),
		agent("last", { driver_id: "visitor" }),
	];
	await publish(...agents);
	expect(headless.status.peek()?.agents).toEqual(agents);
	expect(find(".count").textContent).toBe("1 live pilot");
	expect(el.shadowRoot?.querySelectorAll(".marker")).toHaveLength(64);
	find('[data-agent="bot1"]').click();
	await settle();
	expect(find(".identity .icon").dataset.icon).toBe("robot");
	await publish(agent("bot1"));
	expect(find(".identity .icon").dataset.icon).toBe("car");
	expect(find(".marker .icon").dataset.icon).toBe("car");
});

test("compact map hover leaves camera demand alone, clicking selects, and malformed status clears stale controls", async () => {
	const { el, publish, publishRaw, find, press, origin } = await fleet("compact");
	scroll(el, true);
	await settle();
	await publish(agent("car1"), agent("car2"));
	find("canvas").click();
	await settle();
	find(".map-toggle").click();
	const marker = find('[data-marker="car2"]');
	marker.dispatchEvent(new PointerEvent("pointerenter", { pointerType: "mouse" }));
	marker.dispatchEvent(new PointerEvent("pointermove", { pointerType: "mouse", movementX: 1 }));
	await settle();
	expect(marker.title).toContain("3.0 m/s");
	expect(find(".identity").textContent).toBe("car1");
	expect(find(".rendition").textContent).toBe("HD");
	marker.click();
	await settle();
	expect(find(".fleet-map").hidden).toBe(true);
	expect(find(".identity").textContent).toBe("car2");
	const live = claims(origin, "car2");
	press("keydown", "KeyW");
	await settle();
	expect(live.size).toBe(1);
	await publishRaw({ version: "invalid" });
	expect(live.size).toBe(0);
	expect(find(".status").textContent).toBe("Invalid fleet status");
});

test("RGB and LiDAR demand are exclusive, and a cameraless pilot still drives", async () => {
	const { origin, find, publish, press, el } = await fleet();
	const route = (id: string, name: string) => origin.route(Moq.Path.from("fleet", id, name)).broadcast;
	const camera = route("car-1", "front.hang");
	const rgb = camera.createTrack("catalog.json")?.demand().wanted;
	const hd = camera.createTrack("hd")?.demand().wanted;
	const lidar = route("car-1", "sensors").createTrack("lidar")?.demand().wanted;
	const track = route("robot-04", "sensors").createTrack("lidar", { timescale: Moq.Time.Timescale.MICRO });
	const robot = track?.demand().wanted;
	const getContext = spyOn(HTMLCanvasElement.prototype, "getContext").mockImplementation(
		() => new Proxy({}, { get: (_, key) => () => key !== "isContextLost" }) as never,
	);
	onTestFinished(() => getContext.mockRestore());
	const live = claims(origin, "robot-04");
	const car = agent("car-1", {}, "sd_fallback");
	await publish(car);
	expect(find(".fleet-layers").hidden).toBe(true);
	const sensors = [{ id: "lidar", active: false }];
	await publish({ ...car, sensors }, { ...agent("robot-04"), kind: "robot", cameras: [], sensors });
	find(".agent").click();
	await settle();
	const wanted = () => [rgb, hd, lidar, robot].map((x) => x?.peek());
	expect(wanted()).toEqual([true, true, false, false]);
	find('[data-layer="lidar"]').click();
	await settle();
	expect(wanted()).toEqual([false, false, true, false]);
	find('[data-layer="rgb"]').click();
	await settle();
	expect(wanted()).toEqual([true, true, false, false]);
	find('[data-agent="robot-04"]').click();
	await settle();
	expect(wanted()).toEqual([false, false, false, true]);
	expect(find(".cloud").dispatchEvent(new Event("webglcontextlost", { cancelable: true }))).toBe(false);
	hideTab(true);
	await settle();
	expect(wanted()).toEqual([false, false, false, false]);
	expect(el.shadowRoot?.querySelector(".cloud")).toBeNull();
	hideTab(false);
	await settle();
	expect(wanted()).toEqual([false, false, false, true]);
	expect(find(".rendition").textContent).toBe("LiDAR");
	expect(find('[data-layer="rgb"]').hidden).toBe(true);
	press("keydown", "KeyW");
	await settle();
	expect(live.size).toBe(0);
	track?.writeFrame({
		timestamp: Moq.Time.Timestamp.fromMicros(33999),
		payload: Buffer.from(scans.valid, "hex").subarray(6),
	});
	await settle();
	expect(find(".fleet-touch").hidden).toBe(false);
	press("keydown", "KeyW");
	await settle();
	expect(live.size).toBe(1);
	await clock.advance(Duration.secs(2));
	await settle();
	expect(find(".fleet-touch").hidden).toBe(true);
	el.remove();
	await settle();
	expect(wanted()).toEqual([false, false, false, false]);
});

test("dragging the LiDAR view orbits by pointer position, without movementX or movementY", async () => {
	const frames = stubFrames();
	const { Cloud } = await import("./lidar.ts");
	const scope = new Moq.Signals.Effect();
	const canvas = document.createElement("canvas");
	const input = document.createElement("canvas");
	const drawn: Record<string, number> = {};
	const gl = new Proxy(
		{},
		{
			get: (_, name) => {
				if (name === "isContextLost") return () => false;
				if (name === "getUniformLocation") return (_program: unknown, uniform: string) => uniform;
				if (name === "uniform1f") {
					return (uniform: string, value: number) => {
						drawn[uniform] = value;
					};
				}
				return () => true;
			},
		},
	);
	Object.assign(canvas, { getContext: () => gl });
	Object.defineProperty(input, "clientHeight", { value: 300 });
	Object.assign(input, { setPointerCapture: () => {} });
	const send = (type: string, pointerId: number, clientX: number, clientY: number, isPrimary = true) => {
		const event = new PointerEvent(type, { button: 0, clientX, clientY, isPrimary, pointerId, pointerType: "touch" });
		Object.defineProperties(event, { movementX: { value: undefined }, movementY: { value: undefined } });
		input.dispatchEvent(event);
	};
	const cloud = new Cloud(scope, canvas, input, false, () => {});
	cloud.push({
		timestamp: 0n,
		origin: [0, 0, 0],
		min: [0, 0, 0],
		max: [1, 1, 1],
		yaw: 0,
		count: 0,
		vertices: new Uint8Array(),
	} as unknown as Parameters<typeof cloud.push>[0]);
	frames.run();
	expect(drawn).toMatchObject({ orbit: 0, tilt: 0.45 });
	// The first finger here is not the primary one while another holds a driving control.
	send("pointerdown", 2, 100, 100, false);
	send("pointermove", 2, 130, 110, false);
	send("pointerdown", 3, 500, 500, false);
	send("pointermove", 3, 900, 900, false);
	send("pointerup", 3, 900, 900, false);
	send("pointermove", 2, 150, 120, false);
	expect(frames.pending).toBe(1);
	frames.run();
	expect(drawn.orbit).toBeCloseTo(0.5);
	expect(drawn.tilt).toBeCloseTo(0.65);
	for (const end of ["pointerup", "pointercancel", "lostpointercapture"]) {
		send(end, 2, 150, 120, false);
		send("pointermove", 2, 300, 300, false);
		frames.run();
		expect(drawn.orbit).toBeCloseTo(0.5);
		send("pointerdown", 2, 10, 10, false);
	}
	send("pointermove", 2, 20, 10, false);
	frames.run();
	expect(drawn.orbit).toBeCloseTo(0.6);
	expect(drawn.tilt).toBeCloseTo(0.65);
	scope.close();
});

test("the LiDAR stage yields compact scrolling until focused, ignores zero height and retries lost WebGL", async () => {
	const { Cloud } = await import("./lidar.ts");
	const scope = new Moq.Signals.Effect();
	const canvas = document.createElement("canvas");
	const input = document.createElement("canvas");
	input.tabIndex = 0;
	document.body.append(input);
	let attempts = 0;
	Object.assign(canvas, {
		getContext: () => {
			attempts++;
			return null;
		},
	});
	let message = "";
	new Cloud(scope, canvas, input, true, (text) => {
		message = text;
	});
	const wheel = () => input.dispatchEvent(new WheelEvent("wheel", { cancelable: true, deltaY: 10 }));
	let height = 200;
	Object.defineProperty(input, "clientHeight", { get: () => height });
	expect(wheel()).toBe(true);
	input.focus();
	expect(wheel()).toBe(false);
	height = 0;
	expect(wheel()).toBe(true);
	Object.assign(input, { setPointerCapture: () => {} });
	input.dispatchEvent(new PointerEvent("pointerdown", { button: 0, pointerId: 1 }));
	input.dispatchEvent(new PointerEvent("pointermove", { clientX: 3, pointerId: 1 }));
	canvas.dispatchEvent(new Event("webglcontextlost", { cancelable: true }));
	expect(message).toContain("Restoring");
	canvas.dispatchEvent(new Event("webglcontextrestored"));
	expect(attempts).toBe(2);
	scope.close();
	canvas.dispatchEvent(new Event("webglcontextrestored"));
	expect(attempts).toBe(2);
});

import overlays from "../../fixtures/overlay.json";

test("RGB, projected scans and radar subscribe independently and park on hide, switch or close", async () => {
	const { origin, find, publish, el, press } = await fleet();
	const id = "car-01";
	const camera = origin.route(Moq.Path.from("fleet", id, "front.hang")).broadcast;
	const rgb = camera.createTrack("catalog.json")?.demand().wanted;
	const tracks = origin.route(Moq.Path.from("fleet", id, "sensors")).broadcast;
	const lidar = tracks.createTrack("lidar")?.demand().wanted;
	const radar = tracks.createTrack("overlay", { timescale: Moq.Time.Timescale.MICRO });
	const overlay = radar?.demand().wanted;
	const wanted = () => [rgb, lidar, overlay].map((v) => v?.peek());
	const sensors = ["lidar", "overlay"].map((id) => ({ id, active: false }));
	const robot = { ...agent("robot-04"), kind: "robot" as const, cameras: [], sensors };
	const robotTracks = origin.route(Moq.Path.from("fleet", robot.id, "sensors")).broadcast;
	robotTracks.createTrack("lidar");
	const robotRadar = robotTracks.createTrack("overlay", { timescale: Moq.Time.Timescale.MICRO });
	const live = claims(origin, robot.id);
	await publish({ ...agent(id), sensors }, robot);
	const click = async (selector: string) => {
		find(selector).click();
		await settle();
	};
	const toggle = (layer: string) => click(`[data-layer="${layer}"]`);
	await click(".agent");
	expect(wanted()).toEqual([true, false, false]);
	await toggle("projection");
	expect(wanted()).toEqual([true, true, false]);
	await toggle("overlay");
	expect(wanted()).toEqual([true, true, true]);
	const send = (track: typeof radar, frame: (typeof overlays.valid)[number]) =>
		track?.writeFrame({
			timestamp: Moq.Time.Timestamp.fromMicros(frame.timestamp_us),
			payload: Buffer.from(JSON.stringify(frame)),
		});
	send(radar, overlays.valid[0]);
	await settle();
	expect(find(".radar").hidden).toBe(false);
	await clock.advance(Duration.millis(350));
	await settle();
	expect(find(".radar").hidden).toBe(true);
	await toggle("projection");
	expect(wanted()).toEqual([true, false, true]);
	await toggle("projection");
	// A transient hover preview at tab hide must not overwrite the focused car's layers.
	find('[data-agent="robot-04"]').dispatchEvent(
		new PointerEvent("pointermove", { pointerType: "mouse", movementX: 1 }),
	);
	await settle();
	hideTab(true);
	await settle();
	expect(wanted()).toEqual([false, false, false]);
	// A quick show/hide before status arrives must not wipe the saved selection.
	hideTab(false);
	hideTab(true);
	await settle();
	expect(wanted()).toEqual([false, false, false]);
	hideTab(false);
	await settle();
	expect(wanted()).toEqual([true, true, true]);
	await click('[data-agent="robot-04"]');
	expect(wanted()).toEqual([false, false, false]);
	expect(find('[data-layer="projection"]').hidden).toBe(true);
	await toggle("overlay");
	send(robotRadar, overlays.valid[1]);
	await settle();
	expect(find(".radar").hidden).toBe(false);
	expect(find(".fleet-touch").hidden).toBe(true);
	press("keydown", "KeyW");
	await settle();
	expect(live.size).toBe(0);
	el.remove();
	await settle();
	expect(robotRadar?.demand().wanted.peek()).toBe(false);
});

test("a full fleet stays parked when the tab starts hidden and resumes when shown", async () => {
	onTestFinished(() => hideTab(false));
	const { connection, origin } = lend();
	onTestFinished(() => origin.close());
	const route = origin.route(Moq.Path.from("fleet/status"));
	const status = route.broadcast.createTrack("status", { timescale: Moq.Time.Timescale.MICRO });
	if (!status) throw new Error("duplicate status track");
	const producer = new Json.Snapshot.Producer<FleetStatus>({ track: status, deltas: false });
	producer.update(
		{
			version: 1,
			seq: 1,
			timestamp_us: 1,
			parked: false,
			capacity: { hd_active: 0, hd_max: null, sd_active: 0, sd_max: null, degraded: false },
			agents: [agent("car-1")],
		},
		Moq.Time.Timestamp.fromMicros(1),
	);
	const camera = origin.route(Moq.Path.from("fleet/car-1/front.hang")).broadcast;
	const rgb = camera.createTrack("catalog.json")?.demand().wanted;

	hideTab(true);
	const el = new MoqFleet();
	el.connection = connection;
	document.body.append(el);
	onTestFinished(() => el.remove());
	await settle();
	expect(el.shadowRoot?.querySelector(".board")).toBeNull();
	expect(status.demand().wanted.peek()).toBe(false);
	expect(rgb?.peek()).toBe(false);

	hideTab(false);
	await settle();
	expect(el.shadowRoot?.querySelector(".board")).not.toBeNull();
	expect(status.demand().wanted.peek()).toBe(true);
	expect(rgb?.peek()).toBe(true);
});

test("yard 44 px nearest-marker touch assist works on Safari-style plain MouseEvent clicks", async () => {
	const { publish, find } = await fleet();
	await publish(agent("car-1"), agent("car-2"));
	const yard = find(".yard");
	const m1 = find<HTMLButtonElement>('[data-marker="car-1"]');
	const m2 = find<HTMLButtonElement>('[data-marker="car-2"]');
	m1.getBoundingClientRect = () => new DOMRect(10, 10, 20, 20);
	m2.getBoundingClientRect = () => new DOMRect(50, 10, 20, 20);

	// Safari emits pointerdown(touch) followed by a plain MouseEvent click (pointerType === undefined).
	yard.dispatchEvent(new PointerEvent("pointerdown", { bubbles: true, pointerId: 1, pointerType: "touch" }));
	yard.dispatchEvent(new MouseEvent("click", { bubbles: true, cancelable: true, detail: 1, clientX: 77, clientY: 20 }));
	await settle();
	expect(find(".identity").textContent).toBe("car-2");

	// touchstart without pointerdown also activates the assist.
	yard.dispatchEvent(new Event("touchstart", { bubbles: true }));
	yard.dispatchEvent(new MouseEvent("click", { bubbles: true, cancelable: true, detail: 1, clientX: 37, clientY: 20 }));
	await settle();
	expect(find(".identity").textContent).toBe("car-1");

	// Mouse clicks outside a marker silhouette do not trigger touch assist.
	yard.dispatchEvent(new PointerEvent("pointerdown", { bubbles: true, pointerId: 2, pointerType: "mouse" }));
	yard.dispatchEvent(new MouseEvent("click", { bubbles: true, cancelable: true, detail: 1, clientX: 77, clientY: 20 }));
	await settle();
	expect(find(".identity").textContent).toBe("car-1");

	// pointercancel clears touch state, and keyboard detail=0 clicks never hijack another marker.
	yard.dispatchEvent(new PointerEvent("pointerdown", { bubbles: true, pointerId: 3, pointerType: "touch" }));
	yard.dispatchEvent(new PointerEvent("pointercancel", { bubbles: true, pointerId: 3, pointerType: "touch" }));
	m2.dispatchEvent(new MouseEvent("click", { bubbles: true, cancelable: true, detail: 0, clientX: 20, clientY: 20 }));
	await settle();
	expect(find(".identity").textContent).toBe("car-2");
});

test("hovering an RGB vehicle blocks driving a dual-sensor agent focused in LiDAR mode and hides stale hints", async () => {
	const { origin, publish, find, press } = await fleet();
	const live = claims(origin, "car-1");
	const sensors = [{ id: "lidar", active: false }];
	const scanTrack = origin
		.route(Moq.Path.from("fleet/car-1/sensors"))
		.broadcast.createTrack("lidar", { timescale: Moq.Time.Timescale.MICRO });
	Object.assign(find(".cloud"), {
		getContext: () => new Proxy({}, { get: (_, key) => () => key !== "isContextLost" }),
	});
	await publish({ ...agent("car-1"), sensors }, agent("car-2"));
	find('[data-agent="car-1"]').click();
	await settle();
	find('[data-layer="lidar"]').click();
	await settle();

	// While LiDAR has no scan yet: cannot drive and keyboard hints stay hidden.
	expect(find(".status").textContent).toBe("Waiting for LiDAR");
	expect(find(".fleet-touch").hidden).toBe(true);
	expect(find(".hints").textContent).toBe("");
	press("keydown", "KeyW");
	await settle();
	expect(live.size).toBe(0);
	press("keyup", "KeyW");

	// Once a scan arrives, driving and hints are enabled.
	scanTrack?.writeFrame({
		timestamp: Moq.Time.Timestamp.fromMicros(33999),
		payload: Buffer.from(scans.valid, "hex").subarray(6),
	});
	await settle();
	expect(find(".status").textContent).toBe("Ready to drive");
	expect(find(".fleet-touch").hidden).toBe(false);
	expect(find(".hints").textContent).toContain("Brake");

	// Hovering car-2 unsubscribes car-1's LiDAR track; car-1 must not fall through to RGB drivable.
	find('[data-agent="car-2"]').dispatchEvent(new PointerEvent("pointermove", { pointerType: "mouse", movementX: 1 }));
	await settle();
	expect(find(".identity").textContent).toBe("car-2");
	expect(find(".fleet-touch").hidden).toBe(true);
	expect(find(".hints").textContent).toBe("");
	press("keydown", "KeyW");
	await settle();
	expect(live.size).toBe(0);
	press("keyup", "KeyW");
});

test("gamepad polling stays idle when offline, spectating, or without video, and disconnect prunes while paused", async () => {
	const frames = stubFrames();
	const pad = restingPad();
	const pads = stubPads(pad);
	const { live, publish, find } = await pilot("unavailable");
	expect(frames.pending).toBe(0);

	// Video arrives: polling starts and centers pad 0.
	await publish(agent("car-1"));
	expect(frames.pending).toBe(1);
	frames.run();

	// Spectating stops the gamepad rAF loop.
	await publish(agent("car-1", { driver_id: "rival" }));
	expect(frames.pending).toBe(0);

	// While unavailable, unplug pad 0 and plug a deflected pad in slot 0; returning video must not drive.
	await publish(agent("car-1", {}, "unavailable"));
	expect(frames.pending).toBe(0);
	pads.unplug(pad);
	const deflected = restingPad(0);
	deflected.axes[1] = -1;
	pads.plug(deflected);
	await publish(agent("car-1"));
	expect(frames.pending).toBe(1);
	frames.run();
	await settle();
	expect(live.size).toBe(0);
	expect(find(".status").textContent).toBe("Ready to drive");
});

test("Cloud guards setPointerCapture and shader init errors, and reuses one WebGL2 program across agent switches", async () => {
	const frames = stubFrames();
	const { Cloud } = await import("./lidar.ts");
	const scope = new Moq.Signals.Effect();
	onTestFinished(() => scope.close());
	const canvas = document.createElement("canvas");
	const input = document.createElement("canvas");
	const drawn: Record<string, number> = {};
	let failCompile = true;
	let lost = false;
	const gl = new Proxy(
		{},
		{
			get: (_, name) => {
				if (name === "isContextLost") return () => lost;
				if (name === "getShaderParameter") return () => !failCompile;
				if (name === "getShaderInfoLog") return () => "compile boom";
				if (name === "getUniformLocation") return (_program: unknown, uniform: string) => uniform;
				if (name === "uniform1f") {
					return (uniform: string, value: number) => {
						drawn[uniform] = value;
					};
				}
				return () => true;
			},
		},
	);
	Object.assign(canvas, { getContext: () => gl });
	Object.defineProperty(input, "clientHeight", { value: 300 });
	Object.assign(input, {
		setPointerCapture: () => {
			throw new DOMException("no active pointer", "NotFoundError");
		},
	});
	const messages: string[] = [];
	const cloud = new Cloud(scope, canvas, input, false, (text) => messages.push(text));
	expect(messages.at(-1)).toContain("compile boom");

	// Context restoration failure during context loss reports Restoring instead of throwing.
	lost = true;
	canvas.dispatchEvent(new Event("webglcontextrestored"));
	expect(messages.at(-1)).toContain("Restoring");

	// Recovery succeeds, and dragging still works even when setPointerCapture throws.
	lost = false;
	failCompile = false;
	canvas.dispatchEvent(new Event("webglcontextrestored"));
	expect(messages.at(-1)).toBe("");
	cloud.push({
		timestamp: 0n,
		origin: [0, 0, 0],
		min: [0, 0, 0],
		max: [1, 1, 1],
		yaw: 0,
		count: 1,
		vertices: new Uint8Array(10),
	} as unknown as Parameters<typeof cloud.push>[0]);
	input.dispatchEvent(
		new PointerEvent("pointerdown", { button: 0, clientX: 100, clientY: 100, isPrimary: false, pointerId: 2 }),
	);
	input.dispatchEvent(
		new PointerEvent("pointermove", { button: 0, clientX: 130, clientY: 100, isPrimary: false, pointerId: 2 }),
	);
	frames.run();
	expect(drawn.orbit).toBeCloseTo(0.3);

	// Persistent Cloud in <moq-fleet> compiles shaders once across LiDAR/RGB/agent switches.
	const { publish, find } = await fleet();
	let programs = 0;
	Object.assign(find(".cloud"), {
		getContext: () =>
			new Proxy(
				{},
				{
					get: (_, key) => () => {
						if (key === "isContextLost") return false;
						if (key === "createProgram") programs++;
						return true;
					},
				},
			),
	});
	const sensors = [{ id: "lidar", active: false }];
	await publish(
		{ ...agent("car-1"), sensors },
		{ ...agent("robot-04"), kind: "robot", cameras: [], sensors },
		{ ...agent("robot-05"), kind: "robot", cameras: [], sensors },
	);
	find('[data-agent="robot-04"]').click();
	await settle();
	expect(programs).toBe(1);
	find('[data-agent="robot-05"]').click();
	await settle();
	expect(programs).toBe(1);
	find('[data-agent="car-1"]').click();
	await settle();
	// While RGB is active, wheel over the stage must not be prevented by the persistent Cloud.
	const stageCanvas = find("canvas");
	Object.defineProperty(stageCanvas, "clientHeight", { value: 300, configurable: true });
	expect(stageCanvas.dispatchEvent(new WheelEvent("wheel", { cancelable: true, deltaY: 10 }))).toBe(true);
	find('[data-agent="robot-04"]').click();
	await settle();
	expect(programs).toBe(1);
});

test("projection unsubscribes on unavailable RGB, invalid frames never inflate bitrates, and HUD/meters gate cleanly", async () => {
	const { origin, publish, find } = await fleet();
	const id = "car-01";
	const tracks = origin.route(Moq.Path.from("fleet", id, "sensors")).broadcast;
	const lidarTrack = tracks.createTrack("lidar", { timescale: Moq.Time.Timescale.MICRO });
	const overlayTrack = tracks.createTrack("overlay", { timescale: Moq.Time.Timescale.MICRO });
	const lidarWanted = lidarTrack?.demand().wanted;
	const sensors = ["lidar", "overlay"].map((name) => ({ id: name, active: false }));
	await publish({ ...agent(id), sensors });
	find(".agent").click();
	await settle();

	// Switcher buttons expose descriptive tooltips.
	expect(find('[aria-label="previous agent"]').title).toBe("Previous agent");
	expect(find('[aria-label="next agent"]').title).toBe("Next agent");

	find('[data-layer="projection"]').click();
	find('[data-layer="overlay"]').click();
	await settle();
	expect(lidarWanted?.peek()).toBe(true);

	// RGB becoming unavailable unsubscribes projection LiDAR; recovering restores it.
	await publish({ ...agent(id, {}, "unavailable"), sensors });
	expect(lidarWanted?.peek()).toBe(false);
	await publish({ ...agent(id, {}, "ok"), sensors });
	expect(lidarWanted?.peek()).toBe(true);

	// With layers panel hidden and Network HUD closed, 1 Hz meters stay paused at 0 kbps.
	const validScan = Buffer.from(scans.valid, "hex").subarray(6);
	const validOverlay = Buffer.from(JSON.stringify(overlays.valid[0]));
	const panel = find(".layers-panel");
	const pill = find(".network-pill");
	scroll(panel, false);
	scroll(pill, true);
	await settle();
	lidarTrack?.writeFrame({ timestamp: Moq.Time.Timestamp.fromMicros(33999), payload: validScan });
	overlayTrack?.writeFrame({
		timestamp: Moq.Time.Timestamp.fromMicros(overlays.valid[0].timestamp_us),
		payload: validOverlay,
	});
	await settle();
	await clock.advance(Duration.secs(1));
	expect(find('[data-layer="projection"] small').textContent).toBe("0 kbps");
	expect(find('[data-layer="overlay"] small').textContent).toBe("0 kbps");

	// Opening the Network HUD starts meters and reports LiDAR overlay and Path/Radar bitrates.
	pill.click();
	await settle();
	// Invalid/hostile frames must not increment byte counters.
	lidarTrack?.writeFrame({ timestamp: Moq.Time.Timestamp.fromMicros(40000), payload: new Uint8Array([1, 2, 3]) });
	overlayTrack?.writeFrame({
		timestamp: Moq.Time.Timestamp.fromMicros(overlays.valid[0].timestamp_us + 100),
		payload: Buffer.from('{"invalid":true}'),
	});
	await settle();
	await clock.advance(Duration.secs(1));
	expect(find('[data-layer="projection"] small').textContent).toBe("0 kbps");
	expect(find('[data-layer="overlay"] small').textContent).toBe("0 kbps");

	// Valid frames with matching timestamps update both chips and the Network HUD rows.
	const nextScan = Buffer.from(validScan);
	new DataView(nextScan.buffer, nextScan.byteOffset, nextScan.byteLength).setBigUint64(2, 50000n, true);
	const nextOverlay = { ...overlays.valid[0], timestamp_us: overlays.valid[0].timestamp_us + 1000 };
	lidarTrack?.writeFrame({ timestamp: Moq.Time.Timestamp.fromMicros(50000), payload: nextScan });
	overlayTrack?.writeFrame({
		timestamp: Moq.Time.Timestamp.fromMicros(nextOverlay.timestamp_us),
		payload: Buffer.from(JSON.stringify(nextOverlay)),
	});
	await settle();
	await clock.advance(Duration.secs(1));
	expect(find('[data-layer="projection"] small').textContent).not.toBe("0 kbps");
	expect(find('[data-layer="overlay"] small').textContent).not.toBe("0 kbps");
	const hudText = find(".network-panel").textContent ?? "";
	expect(hudText).toContain(`LiDAR overlay${find('[data-layer="projection"] small').textContent}`);
	expect(hudText).toContain(`Path/Radar${find('[data-layer="overlay"] small').textContent}`);
});

test("videoLatency clears stale RGB timestamps when returning from LiDAR until a fresh frame paints", async () => {
	const { connection, publish } = await fleet();
	const controller = new FleetController({ connection });
	onTestFinished(() => controller.close());
	const sensors = [{ id: "lidar", active: false }];
	await publish({ ...agent("car-1"), sensors });
	controller.setFocused("car-1");

	const { video, renderer } = controller.player;
	const stats = video.out.stats as Moq.Signals.Signal<ReturnType<typeof video.out.stats.peek>>;
	let painted: Duration | undefined = Duration.millis(4_960);
	Object.assign(renderer.out.timestamp, { peek: () => painted });
	const firstArrival = { timestamp: Duration.millis(5_000), wall: wall() };
	stats.set({ frames: 1, bytes: 1, late: 0, errors: 0, stalls: 0, stalled: Duration.ZERO, arrival: firstArrival });
	expect(controller.videoLatency()).toBe(40);

	// Switch to LiDAR for 10 seconds, then return to RGB.
	controller.setLayer("lidar");
	expect(controller.videoLatency()).toBeUndefined();
	await clock.advance(Duration.secs(10));
	controller.setLayer("rgb");
	expect(controller.videoLatency()).toBeUndefined();

	// A new packet arrives before the fresh frame paints: still undefined.
	const nextArrival = { timestamp: Duration.millis(15_000), wall: wall() };
	stats.set({ frames: 2, bytes: 2, late: 0, errors: 0, stalls: 0, stalled: Duration.ZERO, arrival: nextArrival });
	expect(controller.videoLatency()).toBeUndefined();

	// Once a fresh frame paints, latency resumes with the fresh reading.
	painted = Duration.millis(14_965);
	expect(controller.videoLatency()).toBe(35);
});

test("steady gamepad driving survives 30 Hz status updates without neutral glitches, and unfocused disconnects never drive", async () => {
	const frames = stubFrames();
	const padA = restingPad(0);
	const padB = restingPad(1);
	const pads = stubPads(padA, padB);
	const { origin, live, publish, find } = await pilot();
	// Center both pads while focused, then move focus off the stage before deflecting pad A and unplugging pad B.
	frames.run();
	expect(live.size).toBe(0);
	find("canvas").blur();
	await settle();
	expect(frames.pending).toBe(0);
	padA.axes[1] = -1;
	pads.unplug(padB);
	await settle();
	expect(live.size).toBe(0);
	expect(frames.pending).toBe(0);

	// Refocus and drive steadily with pad A; repeated 30 Hz status updates must not restart polling or send neutral.
	find("canvas").focus();
	frames.run();
	await settle();
	expect(live.size).toBe(1);
	const [viewer] = live;
	const broadcast = await origin.request(Moq.Path.from("viewer/fleet/car-1", viewer)).broadcast();
	const commands = new Json.Snapshot.Consumer<ControlInput>({
		track: broadcast.track("control"),
		delay: Duration.millis(250),
	});
	onTestFinished(() => commands.close());
	expect((await commands.next())?.value).toMatchObject({ type: "control", throttle: 1 });

	const setGamepads = spyOn(FleetControl.prototype, "setGamepads");
	onTestFinished(() => setGamepads.mockRestore());
	for (let i = 0; i < 5; i++) await publish(agent("car-1", { driver_id: viewer }));
	expect(setGamepads).toHaveBeenCalledTimes(0);
	expect(frames.pending).toBe(1);
});

test("a transient WebGL2 init failure retries and recovers on switching back to LiDAR", async () => {
	const { publish, find } = await fleet();
	let available = false;
	Object.assign(find(".cloud"), {
		getContext: () => (available ? new Proxy({}, { get: (_, key) => () => key !== "isContextLost" }) : null),
	});
	const sensors = [{ id: "lidar", active: false }];
	await publish({ ...agent("car-1"), sensors }, { ...agent("robot-04"), kind: "robot", cameras: [], sensors });
	find('[data-agent="robot-04"]').click();
	await settle();
	expect(find(".cloud-message").textContent).toBe("WebGL2 unavailable");

	available = true;
	find('[data-agent="car-1"]').click();
	await settle();
	find('[data-agent="robot-04"]').click();
	await settle();
	expect(find(".cloud-message").textContent).toBe("");
});

test("Cloud caches uniforms, uses a 4-slot VBO ring with zero orbit uploads, and coalesces draws to vsync", async () => {
	const frames = stubFrames();
	const { Cloud } = await import("./lidar.ts");
	const { MAX_POINTS, STRIDE } = await import("./scan.ts");
	const scope = new Moq.Signals.Effect();
	onTestFinished(() => scope.close());
	const canvas = document.createElement("canvas");
	const input = document.createElement("canvas");
	let uniformLookups = 0;
	let bufferDataCalls = 0;
	const subUploads: { offset: number; size: number }[] = [];
	const pointDraws: { first: number; count: number }[] = [];
	let clears = 0;
	const gl = new Proxy(
		{ POINTS: 0, LINE_STRIP: 3, LINES: 1, TRIANGLES: 4 },
		{
			get(target, name) {
				if (name in target) return target[name as keyof typeof target];
				if (name === "isContextLost") return () => false;
				if (name === "getUniformLocation") {
					return (_program: unknown, uniform: string) => {
						uniformLookups++;
						return uniform;
					};
				}
				if (name === "bufferData") {
					return () => {
						bufferDataCalls++;
					};
				}
				if (name === "bufferSubData") {
					return (_target: number, offset: number, data: Uint8Array) => {
						subUploads.push({ offset, size: data.byteLength });
					};
				}
				if (name === "drawArrays") {
					return (mode: number, first: number, count: number) => {
						if (mode === 0) pointDraws.push({ first, count });
					};
				}
				if (name === "clear") {
					return () => {
						clears++;
					};
				}
				return () => true;
			},
		},
	);
	Object.assign(canvas, { getContext: () => gl });
	Object.defineProperty(input, "clientHeight", { value: 300 });
	Object.assign(input, { setPointerCapture: () => {} });

	const cloud = new Cloud(scope, canvas, input, false, () => {});
	expect(uniformLookups).toBe(10);
	expect(bufferDataCalls).toBe(1);
	expect(frames.pending).toBe(0);

	const makeScan = (timestamp: bigint, count: number) =>
		({
			timestamp,
			origin: [0, 0, 0],
			min: [0, 0, 0],
			max: [1, 1, 1],
			yaw: 0,
			count,
			vertices: new Uint8Array(count * STRIDE),
		}) as unknown as Parameters<typeof cloud.push>[0];

	// Push 5 scans within the 250 ms window: wraps slot 0 without overwriting slots 1, 2, 3.
	for (let i = 0; i < 5; i++) {
		cloud.push(makeScan(BigInt(i * 50_000), 10 + i));
	}
	expect(subUploads.map((u) => u.offset / (MAX_POINTS * STRIDE))).toEqual([0, 1, 2, 3, 0]);
	expect(frames.pending).toBe(1);
	clears = 0;
	pointDraws.length = 0;
	frames.run();
	expect(clears).toBe(1);
	expect(uniformLookups).toBe(10);
	expect(bufferDataCalls).toBe(1);
	expect(pointDraws).toEqual([
		{ first: 0 * MAX_POINTS, count: 14 },
		{ first: 3 * MAX_POINTS, count: 13 },
		{ first: 2 * MAX_POINTS, count: 12 },
		{ first: 1 * MAX_POINTS, count: 11 },
	]);

	// Coalesce many pointermove + wheel events into 1 draw with 0 GPU uploads.
	subUploads.length = 0;
	clears = 0;
	input.dispatchEvent(new PointerEvent("pointerdown", { button: 0, clientX: 100, clientY: 100, pointerId: 1 }));
	for (let i = 1; i <= 10; i++) {
		input.dispatchEvent(
			new PointerEvent("pointermove", { button: 0, clientX: 100 + i * 5, clientY: 100, pointerId: 1 }),
		);
	}
	input.dispatchEvent(new WheelEvent("wheel", { cancelable: true, deltaY: 20 }));
	expect(frames.pending).toBe(1);
	expect(clears).toBe(0);
	frames.run();
	expect(clears).toBe(1);
	expect(subUploads).toHaveLength(0);
	expect(bufferDataCalls).toBe(1);
	expect(uniformLookups).toBe(10);
	expect(frames.pending).toBe(0);

	// Context restoration allocates once and re-uploads all 4 retained history slots.
	canvas.dispatchEvent(new Event("webglcontextlost", { cancelable: true }));
	canvas.dispatchEvent(new Event("webglcontextrestored"));
	expect(bufferDataCalls).toBe(2);
	expect(subUploads.map((u) => u.offset / (MAX_POINTS * STRIDE))).toEqual([0, 3, 2, 1]);
});

test("yard markers animate via compositor transforms, viewerStatus fast-paths unchanged rosters, and drone altitude reuses its SVG", async () => {
	const frames = stubFrames();
	const pathFrom = spyOn(Moq.Path, "from");
	onTestFinished(() => pathFrom.mockRestore());

	const { publish, publishRaw, find } = await fleet();
	const drone = (y: number, x = 0): FleetAgent => ({
		...agent("drone-01"),
		kind: "drone",
		sensors: [{ id: "overlay", active: false }],
		pose: { x, y, z: 0, yaw: 0.5, pitch: 0, roll: 0, speed: 3 },
	});
	scroll(find(".yard"), true);
	await publish(drone(5.0, 0), agent("car-01"));
	find('[data-agent="drone-01"]').click();
	await settle();

	const altitude = find(".altitude");
	const firstSvg = altitude.querySelector("svg");
	expect(firstSvg).not.toBeNull();
	expect(altitude.textContent).toBe("5.0 m");

	// Repeated ticks with identical roster shape skip Moq.Path.from() in viewerStatus and reuse the altitude SVG.
	pathFrom.mockClear();
	await publish(drone(5.1, 2), agent("car-01"));
	await publish(drone(5.2, 4), agent("car-01"));
	await publish(drone(5.3, 6), agent("car-01"));
	expect(altitude.querySelector("svg")).toBe(firstSvg);
	expect(altitude.textContent).toBe("5.3 m");
	// #display() calls Moq.Path.from once per tick for the video path; viewerStatus must not call it per agent/camera/sensor.
	expect(pathFrom.mock.calls.length).toBeLessThanOrEqual(4);

	// Moving markers updates transform: translate3d(...) without mutating style.left or style.top.
	await clock.advance(Duration.millis(17));
	frames.run();
	const marker = find<HTMLElement>('[data-marker="drone-01"]');
	expect(marker.style.left).toBe("");
	expect(marker.style.top).toBe("");
	expect(marker.style.transform).toContain("translate3d(");

	// Fast-path still rejects lease invariant mismatches on an unchanged roster.
	await publishRaw({
		version: 1,
		seq: 99,
		timestamp_us: 99,
		parked: false,
		capacity: { hd_active: 0, hd_max: null, sd_active: 0, sd_max: null, degraded: false },
		agents: [
			{
				...drone(5.4),
				lease: { mode: "piloted", driver_id: null, cmd_seq: null, cmd_sent_ms: null },
			},
			agent("car-01"),
		],
	});
	expect(find(".notice").textContent).toBe("Invalid fleet status");
});
