import { Duration, Instant, now } from "@moq/clock";
import * as Json from "@moq/json";
import * as Moq from "@moq/net";
import * as Publish from "@moq/publish";
import chunks from "../../fixtures/chunks.json";
import manifest from "../../fixtures/manifest.json";
import status from "../../fixtures/status.json";
import { type Control, controlSchema, decodeState, encodeState, type Status } from "./wire.ts";

const time = Moq.Time.Timestamp.fromMicros;
const files = import.meta.glob<string>("../../fixtures/{state-keyframe.bin,state-delta.bin,*.glb,*.spz}", {
	query: "?url",
	import: "default",
});
async function read(name: string) {
	const url = await files[`../../fixtures/${name}`]();
	const response = await fetch(url);
	if (!response.ok) throw new Error(`Missing fixture ${name}`);
	return new Uint8Array(await response.arrayBuffer());
}

/** The wrist camera: a moving pattern whose left half stays red, encoded for real. A still one waits for `paint`. */
function wrist(origin: Moq.Origin.Producer, still: boolean) {
	const canvas = new OffscreenCanvas(320, 240);
	const context = canvas.getContext("2d");
	if (!context) throw new Error("Canvas2D unavailable");
	const effects = new Moq.Signals.Effect();
	let paint = () => {};
	const frames = new ReadableStream<VideoFrame>({
		start(controller) {
			let tick = 0;
			paint = () => {
				context.fillStyle = "#e01020";
				context.fillRect(0, 0, 160, 240);
				context.fillStyle = "#1030e0";
				context.fillRect(160, 0, 160, 240);
				context.fillStyle = "#fff";
				context.fillRect(160 + ((tick++ * 4) % 140), 100, 20, 40);
				const timestamp = Publish.MediaClock.now().asMicros();
				controller.enqueue(new VideoFrame(canvas, { timestamp }));
			};
			if (!still) effects.interval(paint, Duration.secs(1 / 15));
		},
		cancel: () => effects.close(),
	});
	const capture = new Publish.Video.Capture({ source: { frames, frameRate: 15 } });
	const broadcast = new Publish.Broadcast({
		origin: new Moq.Signals.Signal<Moq.Origin.Table | undefined>(origin),
		name: Moq.Path.from("stage/bay/cam/wrist.hang"),
		onDemand: "all",
	});
	const encoder = new Publish.Video.Encoder("main", { broadcast, capture, config: { maxBitrate: 400_000 } });
	return {
		paint: () => paint(),
		close() {
			encoder.close();
			broadcast.close();
			capture.close();
			effects.close();
		},
	};
}

/**
 * Standalone local producer. Exercise the same track readers as a lent relay session.
 * A `still` one keeps publishing like a producer whose robots rest: repeated keyframes and empty deltas.
 */
export async function fixture(still = false) {
	const origin = new Moq.Origin.Producer();
	const route = origin.route(Moq.Path.from("stage/bay"));
	function track(name: string, json = false) {
		const producer = route.broadcast.createTrack(name, {
			timescale: Moq.Time.Timescale.MICRO,
			compression: json ? "deflate" : "none",
		});
		if (!producer) throw new Error(`Duplicate fixture track ${name}`);
		return producer;
	}
	const manifests = new Json.Snapshot.Producer({ track: track("manifest", true), deltas: false });
	const statuses = new Json.Snapshot.Producer({ track: track("status", true), deltas: false });
	manifests.update(manifest, time(1));
	// Bob keeps the rover. The arm and the spare are free, and answer any visitor.
	const agents: Status["agents"] = { ...(status as Status).agents, arm: { mode: "autonomous" } };
	const publish = () =>
		statuses.update({ ...status, agents } as Status, time(1 + Math.round(now().since(Instant.ZERO).asMicros())));
	publish();
	const commands: Control[] = [];
	const pilots = origin.announced(Moq.Path.from("viewer/stage/bay"));
	async function follow(path: Moq.Path.Valid) {
		const [agentId, pilotId] = path.split("/").slice(-2);
		if (agents[agentId]?.mode !== "autonomous") return;
		const request = origin.request(path);
		let stopped = false;
		try {
			const control = new Json.Snapshot.Consumer({
				track: (await request.broadcast()).track("control"),
				schema: controlSchema,
				delay: Duration.millis(250),
			});
			for await (const { value } of control) {
				commands.push(value);
				if (value.type === "estop") stopped = true;
				else if (value.type === "reset_estop" || value.type === "respawn") stopped = false;
				const { sequence, timestamps } = value;
				agents[agentId] = { mode: "piloted", pilotId, sequence, timestamps, estopped: stopped };
				publish();
			}
		} finally {
			request.close();
			agents[agentId] = { mode: "autonomous" };
			publish();
		}
	}
	void (async () => {
		for await (const event of pilots) {
			if (event.kind === "present") follow(event.prefix).catch((error) => console.warn("Fixture pilot failed", error));
		}
	})();
	for (const { kind, lods } of Object.values(manifest.assets)) {
		for (const [level, ref] of Object.entries(lods)) {
			const name = `${level}.${kind}` as keyof typeof chunks;
			const bytes = await read(name);
			let offset = 0;
			const frames = chunks[name].map((length) => {
				const payload = bytes.subarray(offset, offset + length);
				offset += length;
				return { payload, timestamp: time(offset) };
			});
			const asset = track(ref.track);
			const group = asset.appendGroup(frames[0]);
			for (const frame of frames.slice(1)) group.writeFrame(frame);
			group.finish();
			asset.finish();
		}
	}
	const key = decodeState(await read("state-keyframe.bin"));
	const delta = decodeState(await read("state-delta.bin"));
	const state = track("state");
	let group: Moq.Group.Producer | undefined;
	let tick = 0;
	let revision = manifest.revision;
	let moved = false;
	const step = () => {
		const first = !group || tick % manifest.targetHz === 0;
		const timestamp = Math.round((++tick * 1e6) / manifest.targetHz);
		const pose = still ? (first || moved ? key : { ...key, flags: 0, entities: [], cameras: [] }) : first ? key : delta;
		const flags = Number(first);
		moved = false;
		const payload = encodeState({ ...pose, flags, manifestRevision: revision, timestampUs: BigInt(timestamp) });
		const frame = { timestamp: time(timestamp), payload };
		if (first || !group) {
			group?.finish();
			group = state.appendGroup(frame);
		} else group.writeFrame(frame);
	};
	step();
	const camera = wrist(origin, still);
	const effects = new Moq.Signals.Effect();
	effects.interval(step, Duration.secs(1 / manifest.targetHz));
	const connection = Object.assign(new Moq.Connection({ enabled: false }), {
		origin: new Moq.Signals.Signal<Moq.Origin.Table | undefined>(origin),
		status: new Moq.Signals.Signal<Moq.Connection.Status>("connected"),
		announced: origin.announced.bind(origin),
	});
	return {
		connection,
		/** Every command accepted from a visitor. */
		commands,
		/** Send one frame of wrist video. */
		paint: camera.paint,
		/** Move the rover along Z in the next delta. */
		move(distance: number) {
			const rover = key.entities.find(({ entityId }) => entityId === 4);
			if (!rover) throw new Error("Missing rover");
			rover.pos[2] += distance;
			moved = true;
		},
		revise() {
			group?.finish();
			group = undefined;
			revision++;
			manifests.update({ ...manifest, revision }, time(revision));
			step();
		},
		close() {
			effects.close();
			camera.close();
			group?.finish();
			pilots.close();
			state.close();
			manifests.close();
			statuses.close();
			route.close();
			origin.close();
			connection.close();
		},
	};
}
