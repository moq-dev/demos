// A synthetic voice agent for `just voice-smoke`: it answers every call over the relay in `?url=` with a
// canned reply, sent faster than real time as the Pipecat worker does.
import * as Json from "@moq/json";
import { Broadcast, Clock, Hang, MediaClock, Net } from "@moq/publish";
import { Signal } from "@moq/signals";
import type { AgentRecord } from "../src/call";
import * as Voice from "../src/lib";

/** One call, as the agent saw it. */
export interface Call {
	id: string;
	/** Bytes in the first microphone frame. */
	microphone?: number;
	/** The caller's RTVI messages. */
	messages: string[];
	/** The caller's broadcast was withdrawn. */
	gone: boolean;
	/** The caller's RTVI reader reached a clean end of stream. */
	ended: boolean;
	error?: string;
}

const calls: Call[] = [];
declare global {
	interface Window {
		voiceCalls: Call[];
	}
}
window.voiceCalls = calls;

const REPLY_SECS = 12;
const FRAME_US = 20_000;
const SAMPLE_RATE = 48_000;
const at = Net.Time.Timestamp.unscaled(0n);

const url = new URLSearchParams(location.search).get("url");
if (!url) throw new Error("Missing ?url=");
const connection = new Net.Connection({ url: new URL(url) });

/** REPLY_SECS of a quiet tone as 20 ms Opus packets. */
async function speech(): Promise<EncodedAudioChunk[]> {
	const chunks: EncodedAudioChunk[] = [];
	const failed = Promise.withResolvers<never>();
	const encoder = new AudioEncoder({ output: (chunk) => chunks.push(chunk), error: failed.reject });
	encoder.configure({ codec: "opus", sampleRate: SAMPLE_RATE, numberOfChannels: 1, bitrate: 32_000 });
	const frames = SAMPLE_RATE * REPLY_SECS;
	const data = Float32Array.from({ length: frames }, (_, i) => 0.1 * Math.sin((2 * Math.PI * 440 * i) / SAMPLE_RATE));
	const pcm = new AudioData({
		format: "f32-planar",
		sampleRate: SAMPLE_RATE,
		numberOfFrames: frames,
		numberOfChannels: 1,
		timestamp: 0,
		data,
	});
	encoder.encode(pcm);
	pcm.close();
	await Promise.race([encoder.flush(), failed.promise]);
	encoder.close();
	return chunks;
}

async function present<T>(signal: { peek(): T | undefined; changed(): Promise<unknown> }): Promise<T> {
	for (;;) {
		const value = signal.peek();
		if (value !== undefined) return value;
		await signal.changed();
	}
}

async function answer(origin: Net.Origin.Table, path: Net.Path.Valid, call: Call) {
	const caller = await origin.request(path).broadcast();
	const messages = new Json.Stream.Consumer<{ type: string }>({ track: caller.track(Voice.RTVI_TRACK).subscribe() });
	const hello = await messages.next();
	if (hello?.value.type !== "client-ready") throw new Error(`expected client-ready, not ${hello?.value.type}`);
	call.messages.push(hello.value.type);
	const microphone = await caller.track("audio").subscribe().ordered().readFrame();
	call.microphone = microphone?.payload.byteLength;

	const announce = new Signal(false);
	const broadcast = new Broadcast({
		origin: connection.origin,
		name: Net.Path.from(Voice.agent(Voice.parseSessionId(call.id))),
		announce,
	});
	const rendition = broadcast.audio("audio");
	const config = Hang.Catalog.AudioConfigSchema.parse({
		codec: "opus",
		container: { kind: "legacy" },
		sampleRate: SAMPLE_RATE,
		numberOfChannels: 1,
		bitrate: 32_000,
	});
	rendition.config.set(config);
	const reply = await present(broadcast.out.active);
	// The burst of reply audio must not preempt either control stream.
	const priority = Hang.Catalog.PRIORITY.catalog;
	const rtvi = reply.createTrack(Voice.RTVI_TRACK, { compression: "deflate", priority });
	const timeline = reply.createTrack(Voice.TIMELINE_TRACK, { priority });
	if (!rtvi || !timeline) throw new Error("duplicate reply tracks");
	const transcript = new Json.Stream.Producer({ track: rtvi });
	const records = new Json.Window.Producer<AgentRecord>({ track: timeline });

	const audio = new Hang.Container.Legacy.Producer(
		await present(rendition.track),
		new Hang.Container.Legacy.Format(config),
	);
	const chunks = await speech();
	announce.set(true);
	const start = Math.round(MediaClock.now().asMicros());
	// Ten packets a group, all of them sent at once.
	chunks.forEach((chunk, i) => {
		audio.encode(chunk, Clock.Duration.micros(start + i * FRAME_US), i % 10 === 0);
	});

	const say = (seq: number, type: string, data: object) =>
		transcript.append({ label: "rtvi-ai", type, epoch: call.id, seq, data }, at);
	say(0, "user-transcription", { text: "Is this on?", final: true });
	say(1, "bot-output", { segment_id: 1, text: "Loud and clear" });
	["Loud", "and", "clear"].forEach((text, i) => {
		// The last word lands near the end, still buffered while the first plays.
		const begin = Math.round(start / 1000) + [500, 1000, (REPLY_SECS - 1) * 1000][i];
		const word = { version: 2, type: "word", speaker: "agent", text, timescale: 1000 };
		records.push({ ...word, start_ticks: begin, end_ticks: begin + 400 }, at);
	});

	for await (const { value } of messages) call.messages.push(value.type);
	call.ended = true;
	transcript.finish();
	records.finish();
	audio.finish();
	broadcast.close();
}

const origin = await present(connection.origin);
const status = origin.route(Net.Path.from(Voice.STATUS)).broadcast.createTrack("status");
if (!status) throw new Error("duplicate status track");
new Json.Snapshot.Producer<Voice.AgentStatus>({ track: status }).update(
	{ active: 0, max: 4, busy: false, budget_exhausted: false, max_duration_secs: 300 },
	at,
);

for await (const entry of origin.announced(Net.Path.from("viewer/voice"))) {
	const id = /^viewer\/voice\/([a-z0-9]{16})\.hang$/.exec(entry.prefix)?.[1];
	if (!id) continue;
	if (entry.kind === "present") {
		const call: Call = { id, messages: [], gone: false, ended: false };
		calls.push(call);
		answer(origin, entry.prefix, call).catch((error) => {
			call.error = String(error);
		});
	} else {
		for (const call of calls) if (call.id === id) call.gone = true;
	}
}
