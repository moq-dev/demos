import * as Json from "@moq/json";
import * as Moq from "@moq/net";
import * as Publish from "@moq/publish";
import chunks from "../../fixtures/chunks.json";
import manifest from "../../fixtures/manifest.json";
import status from "../../fixtures/status.json";
import { decodeState, encodeState } from "./wire.ts";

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

/** The wrist camera: a moving pattern whose left half stays red, encoded for real. */
function wrist(origin: Moq.Origin.Producer) {
	const canvas = new OffscreenCanvas(320, 240);
	const context = canvas.getContext("2d");
	if (!context) throw new Error("Canvas2D unavailable");
	let timer: number | undefined;
	const frames = new ReadableStream<VideoFrame>({
		start(controller) {
			let tick = 0;
			timer = window.setInterval(() => {
				context.fillStyle = "#e01020";
				context.fillRect(0, 0, 160, 240);
				context.fillStyle = "#1030e0";
				context.fillRect(160, 0, 160, 240);
				context.fillStyle = "#fff";
				context.fillRect(160 + ((tick++ * 4) % 140), 100, 20, 40);
				const timestamp = Publish.MediaClock.now().asMicros();
				controller.enqueue(new VideoFrame(canvas, { timestamp }));
			}, 1000 / 15);
		},
		cancel: () => window.clearInterval(timer),
	});
	const capture = new Publish.Video.Capture({ source: { frames, frameRate: 15 } });
	const broadcast = new Publish.Broadcast({
		origin: new Moq.Signals.Signal<Moq.Origin.Table | undefined>(origin),
		name: Moq.Path.from("stage/bay/cam/wrist.hang"),
		onDemand: "all",
	});
	const encoder = new Publish.Video.Encoder("main", { broadcast, capture, config: { maxBitrate: 400_000 } });
	return () => {
		encoder.close();
		broadcast.close();
		capture.close();
		window.clearInterval(timer);
	};
}

/** Standalone local producer. Exercise the same track readers as a lent relay session. */
export async function fixture() {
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
	statuses.update(status, time(1));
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
	const step = () => {
		const first = tick % manifest.targetHz === 0;
		const timestamp = Math.round((++tick * 1e6) / manifest.targetHz);
		const pose = first ? key : delta;
		const payload = encodeState({ ...pose, timestampUs: BigInt(timestamp) });
		const frame = { timestamp: time(timestamp), payload };
		if (first || !group) {
			group?.finish();
			group = state.appendGroup(frame);
		} else group.writeFrame(frame);
	};
	step();
	const stopWrist = wrist(origin);
	const timer = window.setInterval(step, 1000 / manifest.targetHz);
	const connection = Object.assign(new Moq.Connection({ enabled: false }), {
		origin: new Moq.Signals.Signal<Moq.Origin.Table | undefined>(origin),
		status: new Moq.Signals.Signal<Moq.Connection.Status>("connected"),
		announced: origin.announced.bind(origin),
	});
	return {
		connection,
		close() {
			window.clearInterval(timer);
			stopWrist();
			group?.finish();
			state.close();
			manifests.close();
			statuses.close();
			route.close();
			origin.close();
			connection.close();
		},
	};
}
