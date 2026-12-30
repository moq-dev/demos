import { expect, mock, spyOn, test } from "bun:test";
import { Duration } from "@moq/clock";
import { Manual } from "@moq/clock/test";
import * as Json from "@moq/json";
import { Net } from "@moq/publish";
import { Signal } from "@moq/signals";
import { stubGlobals } from "../../shared/test/test.ts";
import pkg from "../package.json";
import { agent, parseSessionId, STATUS, VoiceSession } from "./embed";

test("the embed entry is headless: it loads without a DOM and registers nothing", async () => {
	expect(Object.keys(pkg.exports)).toEqual([".", "./element", "./embed", "./cat", "./lib", "./worker"]);
	expect(typeof HTMLElement).toBe("undefined");
	const embed = await import("@moq/demo-voice/embed");
	const lib = await import("@moq/demo-voice/lib");
	expect(Object.keys(embed).sort()).toEqual(
		["CallLog", "Timeline", "VoiceSession", "align", ...Object.keys(lib)].sort(),
	);
});

const at = Net.Time.Timestamp.unscaled(0n);
const ticket = { project: "kit", id: parseSessionId("abcdefghijklmnop"), token: "test-ticket" };

function relay() {
	const origin = new Net.Origin.Producer();
	const track = origin.route(Net.Path.from(STATUS)).broadcast.createTrack("status");
	if (!track) throw new Error("duplicate status track");
	const capacity = new Json.Snapshot.Producer({ track });
	capacity.update({ active: 0, max: 4, busy: false, budget_exhausted: false, max_duration_secs: 300 }, at);
	return {
		origin,
		connection: {
			url: new Signal<URL | undefined>(new URL("https://relay.example.com/kit")),
			origin: new Signal<Net.Origin.Table | undefined>(origin),
			status: new Signal<Net.Connection.Status>("connected"),
		},
		[Symbol.dispose]() {
			capacity.finish();
			origin.close();
		},
	};
}

// Only the permission probe needs to resolve. Leave the real capture waiting for a device.
function inputs() {
	let probe = true;
	const fetch = mock(async (_url: string, _init: RequestInit) => Response.json(ticket));
	const capture = Promise.withResolvers<MediaStream>();
	const devices = Object.assign(new EventTarget(), {
		enumerateDevices: async () => [{ kind: "audioinput", deviceId: "mic" }],
		getUserMedia: async () => {
			if (!probe) return capture.promise;
			probe = false;
			return { getTracks: () => [] };
		},
	});
	const globals = stubGlobals({
		isSecureContext: true,
		navigator: { mediaDevices: devices },
		AudioWorkletNode: class {},
		WebTransport: undefined,
		WebSocket: class extends EventTarget {
			close() {}
		},
		fetch,
	});
	return {
		fetch,
		capture,
		[Symbol.dispose]() {
			globals[Symbol.dispose]();
		},
	};
}

for (const end of ["stop", "close"] as const) {
	test(`headless ${end} finishes the caller log before releasing the call connection`, async () => {
		expect(typeof document).toBe("undefined");
		using host = relay();
		using browser = inputs();
		const clock = new Manual();
		const installed = clock.install();
		const origin = new Net.Origin.Producer();
		const reply = origin.route(Net.Path.from(agent(ticket.id))).broadcast;
		reply.createTrack("catalog.json");
		const rtvi = reply.createTrack("transcript.json.z", { compression: "deflate" });
		const timeline = reply.createTrack("voice.json");
		if (!rtvi || !timeline) throw new Error("duplicate reply tracks");
		const messages = new Json.Stream.Producer({ track: rtvi });
		const records = new Json.Window.Producer({ track: timeline });
		const states: string[] = [];
		let connection: Net.Connection | undefined;
		const session = new VoiceSession({
			connection: host.connection,
			challenge: async () => "passed",
			tokenUrl: "/test/token",
			replyOrigin: (_scope, call, name) => {
				connection = call;
				expect(name).toBe(Net.Path.from(agent(ticket.id)));
				return origin;
			},
		});
		const unsubscribe = session.state.subscribe((state) => states.push(state));
		const append = spyOn(Json.Stream.Producer.prototype, "append");
		const finish = spyOn(Json.Stream.Producer.prototype, "finish");
		try {
			await session.agent.changed();
			await session.start();
			expect(browser.fetch).toHaveBeenCalledWith(
				"/test/token",
				expect.objectContaining({
					method: "POST",
					body: JSON.stringify({ challenge: "passed" }),
				}),
			);
			expect(connection?.url.peek()?.searchParams.get("jwt")).toBe(ticket.token);
			while (session.state.peek() !== "live") await session.state.changed();
			expect(session.remaining.peek()).toBe(300);
			await clock.advance(Duration.secs(2));
			expect(session.remaining.peek()).toBe(298);
			expect(states).toEqual(["checking", "challenge", "minting", "dialing", "live"]);
			records.push(
				{ version: 2, type: "word", speaker: "agent", text: "Hello", timescale: 1000, start_ticks: 0, end_ticks: 20 },
				at,
			);
			const spoken = {
				label: "rtvi-ai",
				type: "bot-output",
				epoch: "worker",
				seq: 1,
				data: { segment_id: 1, text: "Hello" },
			};
			messages.append(spoken, at);
			await session.transcript.changed();
			messages.append({ ...spoken, data: { segment_id: 2, text: "duplicate" } }, at);
			messages.append({ ...spoken, seq: 2 }, at);
			messages.append({ ...spoken, seq: 3, type: "user-transcription", data: { text: "Hi", final: true } }, at);
			await session.transcript.changed();
			expect(session.transcript.peek().map((turn) => turn.text)).toEqual(["Hello", "Hi"]);
			expect(session.log.peek()?.agentWords.map((word) => word.text)).toEqual(["Hello"]);
			expect(append.mock.calls[0][0]).toMatchObject({ type: "client-ready", seq: 0 });
			const closed = spyOn(Net.Connection.prototype, "close");
			try {
				session[end]();
				session.stop();
				session.close();
				expect(session.state.peek()).toBe("idle");
				expect(session.remaining.peek()).toBeUndefined();
				expect(append.mock.calls.at(-1)?.[0]).toMatchObject({ type: "session-ending", seq: 1 });
				expect(finish).toHaveBeenCalledTimes(1);
				expect(closed).toHaveBeenCalledTimes(1);
				expect(append.mock.invocationCallOrder.at(-1)).toBeLessThan(finish.mock.invocationCallOrder[0]);
				expect(finish.mock.invocationCallOrder[0]).toBeLessThan(closed.mock.invocationCallOrder[0]);
				expect(host.origin.closed.peek()).toBeUndefined();
				// A device prompt can complete after the session is gone.
				const stopped = Promise.withResolvers<void>();
				browser.capture.resolve({ getTracks: () => [{ stop: () => stopped.resolve() }] } as unknown as MediaStream);
				await stopped.promise;
				await session.start();
				expect(browser.fetch).toHaveBeenCalledTimes(1);
			} finally {
				closed.mockRestore();
			}
		} finally {
			session.close();
			unsubscribe();
			append.mockRestore();
			finish.mockRestore();
			messages.finish();
			records.finish();
			origin.close();
			installed.close();
		}
	});
}

test("Stop during a challenge cancels the widget and ignores a late solution", async () => {
	using host = relay();
	using browser = inputs();
	const solved = Promise.withResolvers<string>();
	const widget = Promise.withResolvers<AbortSignal>();
	const session = new VoiceSession({
		connection: host.connection,
		challenge: (signal) => {
			widget.resolve(signal);
			return solved.promise;
		},
	});
	try {
		await session.agent.changed();
		const start = session.start();
		const signal = await widget.promise;
		session.stop();
		expect(signal.aborted).toBe(true);
		solved.resolve("too late");
		await start;
		expect(session.state.peek()).toBe("idle");
		expect(browser.fetch).not.toHaveBeenCalled();
	} finally {
		session.close();
	}
});
