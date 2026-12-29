import { afterEach, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { yieldNow } from "@moq/clock";
import * as Json from "@moq/json";
import * as Moq from "@moq/net";
import { hideTab, lend, scroll, shadowed, tokens } from "@moq-demos/ui/test-dom";
import manifest from "../../fixtures/manifest.json";
import { decodeState, encodeState } from "./wire.ts";

const { default: MoqStage } = await import("@moq/demo-stage/element");
const { Stage } = await import("@moq/demo-stage/embed");

afterEach(() => {
	document.body.replaceChildren();
	hideTab(false);
});

test("inherits the page theme and supplies Midnight Tide defaults", () => {
	expect(customElements.get("moq-stage")).toBe(MoqStage);
	document.body.innerHTML = '<moq-stage></moq-stage><div style="--color-accent:#22c55e"><moq-stage></moq-stage></div>';
	const [alone, branded] = document.querySelectorAll("moq-stage");
	expect(shadowed(alone)).toEqual([]);
	expect(tokens(alone)).toMatchObject({ "--color-bg": "#06121f", "--color-accent": "#6de3ff" });
	expect(tokens(branded)["--color-accent"]).toBe("#22c55e");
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
		manifests.update({ ...scene, revision: 2 }, time(2));
		await yieldNow();
		expect(viewer.manifest?.revision).toBe(2);
		future.writeFrame(frame("delta", 2));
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
		// A manifest that ends before revision 3 arrives must not strand the state reader.
		const orphan = state.appendGroup(frame("keyframe", 3));
		await yieldNow();
		expect(viewer.ready).toBe(false);
		manifests.finish();
		await yieldNow();
		orphan.finish();
		state.appendGroup(frame("keyframe", 2)).finish();
		await yieldNow();
		expect(viewer.manifest?.revision).toBe(2);
		expect(viewer.ready).toBe(true);
		viewer.close();
		await yieldNow();
	} finally {
		viewer.close();
		manifests.close();
		origin.close();
	}
});
