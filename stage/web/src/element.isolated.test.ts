import { afterEach, expect, spyOn, test } from "bun:test";
import { readFileSync } from "node:fs";
import { Duration, yieldNow } from "@moq/clock";
import { Manual } from "@moq/clock/test";
import * as Json from "@moq/json";
import * as Moq from "@moq/net";
import { hideTab, lend, scroll } from "../../../shared/test/test-dom.ts";
import manifest from "../../fixtures/manifest.json";
import { decodeState, encodeState } from "./wire.ts";

const { default: MoqStage } = await import("@moq/demo-stage/element");
const { Stage } = await import("@moq/demo-stage/embed");

afterEach(() => {
	document.body.replaceChildren();
	hideTab(false);
});

test("a visible compact stage borrows the relay and releases all subscriptions on idle", async () => {
	const { connection, origin } = lend();
	using route = origin.route(Moq.Path.from("stage/bay"));
	const tracks = ["manifest", "state", "status"].map((name) => {
		const track = route.broadcast.createTrack(name, { timescale: Moq.Time.Timescale.MICRO });
		if (!track) throw new Error(name);
		return track;
	});
	const el = new MoqStage();
	const own = el.connection;
	el.connection = connection;
	el.url = "https://unused.example/";
	const check = async (active: boolean) => {
		await yieldNow();
		expect(own.enabled.peek()).toBe(false);
		expect(connection.url.peek()?.href).toBe("https://relay.example.com/kit");
		expect(!!el.stage).toBe(active);
		expect(!!el.shadowRoot?.querySelector("canvas")?.isConnected).toBe(active);
		for (const track of tracks) expect(track.demand().wanted.peek()).toBe(active);
	};
	try {
		document.body.append(el);
		await check(false);
		scroll(el, true);
		await check(true);
		hideTab(true);
		await check(false);
		hideTab(false);
		await check(true);
		scroll(el, false);
		await check(false);
		scroll(el, true);
		el.paused = true;
		await check(false);
		el.shadowRoot?.querySelector("button")?.click();
		await check(true);
		expect(() => {
			el.broadcast = "/bad";
		}).toThrow();
		await check(false);
		el.broadcast = undefined;
		await check(true);
		el.remove();
		await check(false);
	} finally {
		el.remove();
		origin.close();
	}
});

test("a full stage parks all subscriptions in a hidden tab, including when the tab starts hidden, and restores selection on resume", async () => {
	const clock = new Manual();
	const installed = clock.install();
	const { connection, origin } = lend();
	using route = origin.route(Moq.Path.from("stage/bay"));
	const timescale = Moq.Time.Timescale.MICRO;
	const manifestTrack = route.broadcast.createTrack("manifest", { timescale, compression: "deflate" });
	const stateTrack = route.broadcast.createTrack("state", { timescale });
	const statusTrack = route.broadcast.createTrack("status", { timescale });
	if (!manifestTrack || !stateTrack || !statusTrack) throw new Error("missing tracks");
	const tracks = [manifestTrack, stateTrack, statusTrack];
	const manifests = new Json.Snapshot.Producer({ track: manifestTrack, deltas: false });
	const scene = {
		...manifest,
		assets: {},
		environment: {},
		entities: manifest.entities.map(({ assetId, ...entity }, index) =>
			index === 0 ? { ...entity, controllable: { agentId: "arm-1", kind: "ik_target" as const } } : entity,
		),
	};
	manifests.update(scene, Moq.Time.Timestamp.fromMicros(1));
	const el = new MoqStage();
	el.setAttribute("full", "");
	el.connection = connection;
	const check = async (active: boolean) => {
		for (let i = 0; i < 5; i++) await yieldNow();
		expect(!!el.stage).toBe(active);
		for (const track of tracks) expect(track.demand().wanted.peek()).toBe(active);
	};
	try {
		hideTab(true);
		document.body.append(el);
		await check(false);
		hideTab(false);
		await check(true);
		await clock.advance(Duration.millis(250));
		// Free cam enabled from director-follow keeps its moved pose and returns to Follow director when exited.
		el.stage?.camera?.setFreeCam(true);
		el.stage?.camera?.moveFreeCam([1, 2, 0]);
		const movedPos = [...(el.stage?.camera?.view.pos ?? [])];
		el.stage?.teleop.select("arm-1");
		expect(el.stage?.camera?.freeCam).toBe(true);
		expect(el.stage?.teleop.robot?.agentId).toBe("arm-1");

		hideTab(true);
		await check(false);
		// Rapid show/hide before manifest loads must not wipe saved selection.
		hideTab(false);
		hideTab(true);
		await check(false);

		hideTab(false);
		await check(true);
		await clock.advance(Duration.millis(250));
		expect(el.stage?.camera?.freeCam).toBe(true);
		expect([...(el.stage?.camera?.view.pos ?? [])]).toEqual(movedPos);
		expect(el.stage?.teleop.robot?.agentId).toBe("arm-1");
		expect(el.stage?.teleop.holding).toBe(false);
		el.stage?.camera?.setFreeCam(false);
		expect(el.stage?.camera?.followingDirector).toBe(true);
	} finally {
		el.remove();
		manifests.close();
		origin.close();
		installed.close();
	}
});

test("live state consumes each delta, discards mismatched groups and resyncs on the next keyframe", async () => {
	const { connection, origin } = lend();
	using route = origin.route(Moq.Path.from("stage/bay"));
	const timescale = Moq.Time.Timescale.MICRO;
	const track = route.broadcast.createTrack("manifest", { timescale, compression: "deflate" });
	const state = route.broadcast.createTrack("state", { timescale });
	if (!track || !state) throw new Error("missing tracks");
	const manifests = new Json.Snapshot.Producer({ track, deltas: false });
	const scene = {
		...manifest,
		assets: {},
		environment: {},
		entities: manifest.entities.map(({ assetId, ...entity }) => entity),
	};
	const viewer = new Stage(connection);
	const time = Moq.Time.Timestamp.fromMicros;
	let tick = 0;
	function frame(kind: "keyframe" | "delta", manifestRevision: number) {
		const pose = decodeState(readFileSync(new URL(`../../fixtures/state-${kind}.bin`, import.meta.url)));
		const timestamp = time(++tick);
		const payload = encodeState({ ...pose, manifestRevision, timestampUs: BigInt(tick) });
		return { payload, timestamp };
	}
	try {
		await yieldNow();
		const early = state.appendGroup(frame("keyframe", 1));
		await yieldNow();
		manifests.update(scene, time(1));
		await yieldNow();
		early.writeFrame(frame("delta", 1));
		early.finish();
		await yieldNow();
		expect(viewer.manifest?.revision).toBe(1);
		expect(viewer.ready).toBe(true);
		const group = state.appendGroup(frame("keyframe", 1));
		group.writeFrame(frame("delta", 1));
		group.writeFrame(frame("delta", 1));
		await yieldNow();
		expect(viewer.ready).toBe(true);
		viewer.camera?.update(Infinity);
		expect(viewer.camera?.worldTransform(4).pos[2]).toBe(0.875);
		group.finish();
		const future = state.appendGroup(frame("keyframe", 2));
		await yieldNow();
		expect(viewer.ready).toBe(false);
		// Wake both readers in one turn, then leave the group open. Neither a
		// subsequent delta nor a group boundary should be needed to catch up.
		future.writeFrame(frame("delta", 2));
		manifests.update({ ...scene, revision: 2 }, time(2));
		await yieldNow();
		expect(viewer.manifest?.revision).toBe(2);
		expect(viewer.ready).toBe(true);
		viewer.camera?.update(Infinity);
		expect(viewer.camera?.worldTransform(4).pos[2]).toBe(0.875);
		future.finish();
		await yieldNow();
		expect(viewer.ready).toBe(true);
		const next = state.appendGroup(frame("keyframe", 2));
		await yieldNow();
		expect(viewer.ready).toBe(true);
		next.writeFrame({ timestamp: time(++tick), payload: new Uint8Array(1) });
		next.writeFrame(frame("delta", 2));
		next.finish();
		await yieldNow();
		expect(viewer.ready).toBe(false);
		state.appendGroup(frame("keyframe", 2)).finish();
		await yieldNow();
		expect(viewer.ready).toBe(true);
		// Exceed the frame cap with small valid deltas, then the byte cap
		// with a single large payload. Neither tail should be read or replayed.
		for (const revision of [3, 4]) {
			const full = state.appendGroup(frame("keyframe", revision));
			if (revision === 3) {
				for (let i = 0; i < 120; i++) full.writeFrame(frame("delta", revision));
			} else full.writeFrame({ timestamp: time(++tick), payload: new Uint8Array(4 * 1024 * 1024) });
			await yieldNow();
			const bytes = viewer.stats.stateBytes;
			full.writeFrame(frame("delta", revision));
			await yieldNow();
			expect(viewer.stats.stateBytes).toBe(bytes);
			full.finish();
			manifests.update({ ...scene, revision }, time(revision));
			await yieldNow();
			expect(viewer.manifest?.revision).toBe(revision);
			expect(viewer.ready).toBe(false);
			state.appendGroup(frame("keyframe", revision)).finish();
			await yieldNow();
			expect(viewer.ready).toBe(true);
		}
		// A manifest that ends before revision 5 arrives must not strand the state reader.
		const orphan = state.appendGroup(frame("keyframe", 5));
		await yieldNow();
		expect(viewer.ready).toBe(false);
		manifests.finish();
		await yieldNow();
		orphan.finish();
		state.appendGroup(frame("keyframe", 4)).finish();
		await yieldNow();
		expect(viewer.manifest?.revision).toBe(4);
		expect(viewer.ready).toBe(true);
		viewer.close();
		await yieldNow();
	} finally {
		viewer.close();
		manifests.close();
		origin.close();
	}
});

test("a failed manifest releases demand on status and state", async () => {
	const { connection, origin } = lend();
	using route = origin.route(Moq.Path.from("stage/bay"));
	const timescale = Moq.Time.Timescale.MICRO;
	const track = route.broadcast.createTrack("manifest", { timescale, compression: "deflate" });
	const state = route.broadcast.createTrack("state", { timescale });
	const status = route.broadcast.createTrack("status", { timescale, compression: "deflate" });
	if (!track || !state || !status) throw new Error("missing tracks");
	const manifests = new Json.Snapshot.Producer({ track, deltas: false });
	const viewer = new Stage(connection);
	const warn = spyOn(console, "warn").mockImplementation(() => {});
	try {
		await yieldNow();
		expect(status.demand().wanted.peek()).toBe(true);
		expect(state.demand().wanted.peek()).toBe(true);
		manifests.update({ revision: 0 }, Moq.Time.Timestamp.fromMicros(1));
		await yieldNow();
		expect(viewer.message).toContain("Invalid or unavailable manifest");
		expect(status.demand().wanted.peek()).toBe(false);
		expect(state.demand().wanted.peek()).toBe(false);
	} finally {
		warn.mockRestore();
		viewer.close();
		manifests.close();
		origin.close();
	}
});
