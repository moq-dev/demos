import { expect, spyOn, test } from "bun:test";
import { GlobalRegistrator } from "@happy-dom/global-registrator";
import { Duration, wall } from "@moq/clock";
import { Manual } from "@moq/clock/test";
import * as Watch from "@moq/watch";
import * as Try from "../../lib/try";
import { parse } from "./obs-config";

GlobalRegistrator.register({ url: "https://new.moq.watch/" });
Object.assign(globalThis, { __MOQ_OBS_TEST__: true });
const { mount } = await import("./obs");

type Signal<T> = Watch.Signals.Signal<T>;
type ConnectionProps = NonNullable<ConstructorParameters<typeof Watch.Net.Connection>[0]>;
type PlayerProps = NonNullable<ConstructorParameters<typeof Watch.Player>[0]>;

class StubConnection {
	readonly props: ConnectionProps;
	readonly enabled: Signal<boolean>;
	readonly error = new Watch.Signals.Signal<Error | undefined>(undefined);
	readonly failure = new Watch.Signals.Signal<Error | undefined>(undefined);
	readonly transport = new Watch.Signals.Signal<unknown>(undefined);
	readonly origin = new Watch.Signals.Signal<unknown>(undefined);
	readonly viewers = new Watch.Signals.Signal<unknown>(undefined);
	readonly url: Signal<URL | undefined>;
	readonly tokens: Signal<readonly string[]>;
	closed = 0;

	constructor(props: ConnectionProps = {}) {
		this.props = props;
		this.enabled = Watch.Signals.Signal.from(props.enabled ?? true) as Signal<boolean>;
		this.url = Watch.Signals.Signal.from(props.url) as Signal<URL | undefined>;
		this.tokens = Watch.Signals.Signal.from(
			(props.tokens ?? []) as readonly string[] | Signal<readonly string[]>,
		) as Signal<readonly string[]>;
	}

	close(): void {
		this.closed++;
	}
}

class StubPlayer {
	readonly renderer = {
		out: {
			timestamp: new Watch.Signals.Signal<unknown>(undefined),
			error: new Watch.Signals.Signal<Error | undefined>(undefined),
		},
	};
	readonly video = {
		out: { error: new Watch.Signals.Signal<Error | undefined>(undefined) },
		source: { out: { error: new Watch.Signals.Signal<Error | undefined>(undefined) } },
	};
	readonly broadcast = {
		out: {
			status: new Watch.Signals.Signal<string>("offline"),
			error: new Watch.Signals.Signal<Error | undefined>(undefined),
		},
	};
	readonly audio = { out: { error: new Watch.Signals.Signal<Error | undefined>(undefined) } };
	closed = 0;
	constructor(readonly props: PlayerProps) {}
	close(): void {
		this.closed++;
	}
}

function page(hash = ""): ReturnType<typeof parse> {
	return parse({
		pathname: "/try/stha344ew9.hang",
		search: "?obs=1&layer-name=Smoke&layer-width=1920&layer-height=1080",
		hash,
	});
}

function setup(
	config = page(),
	watchToken: typeof Try.watchToken = async () => ({
		project: "try",
		broadcast: "stha344ew9.hang",
		watchToken: "safe-test-token",
		expiresAt: wall().add(Duration.millis(5000)),
	}),
) {
	document.body.innerHTML = '<canvas></canvas><div id="message"></div>';
	const connections: StubConnection[] = [];
	const players: StubPlayer[] = [];
	const connection = (props?: ConnectionProps): Watch.Net.Connection => {
		const value = new StubConnection(props);
		connections.push(value);
		return value as unknown as Watch.Net.Connection;
	};
	const player = (props?: PlayerProps): Watch.Player => {
		if (!props) throw new Error("player props are required");
		const value = new StubPlayer(props);
		players.push(value);
		return value as unknown as Watch.Player;
	};
	return {
		connections,
		players,
		mount: () =>
			mount(config, {
				document,
				window,
				api: "https://api.example.test",
				relay: "https://relay.example.test",
				connection,
				player,
				watchToken,
			}),
	};
}

async function settle(): Promise<void> {
	await Promise.resolve();
	await Promise.resolve();
}

test("mount wires direct player options and canvas visibility to a real DOM", async () => {
	const manual = new Manual();
	const clock = manual.install();
	const state = setup(page("#jwt=static-token"));
	const teardown = await state.mount();
	const canvas = document.querySelector("canvas") as HTMLCanvasElement;
	const props = state.players[0].props;
	const video = props.video;
	const audio = props.audio;
	if (!video || !audio) throw new Error("player media options are missing");
	expect(video.visible).toBe("always");
	expect(video.target).toBeUndefined();
	expect(audio).toEqual({ muted: false, volume: 1 });
	expect(state.connections[0].tokens.peek()).toEqual(["static-token"]);
	expect(state.connections[0].url.peek()?.search).toBe("");
	expect(state.connections[0].url.peek()?.pathname).toBe("/try");
	expect(state.connections[0].enabled.peek()).toBe(true);
	expect(canvas.style.visibility).toBe("hidden");
	state.players[0].renderer.out.timestamp.set(1);
	await settle();
	expect(canvas.style.visibility).toBe("visible");
	state.players[0].renderer.out.timestamp.set(undefined);
	await settle();
	expect(canvas.style.visibility).toBe("hidden");
	teardown();
	expect(state.connections[0].closed).toBe(1);
	clock.close();
});

test("transient first dial retries while terminal static credentials stop", async () => {
	const manual = new Manual();
	const clock = manual.install();
	const state = setup(page("#jwt=static-token"));
	const teardown = await state.mount();
	expect(state.connections[0].props.backoff?.max).toEqual(Watch.Clock.Duration.secs(5));
	const errors: string[] = [];
	const originalError = console.error;
	console.error = (...args: unknown[]) => errors.push(args.join(" "));
	state.connections[0].error.set(new Error("relay temporarily unreachable https://relay.test/?jwt=secret"));
	await settle();
	expect(state.connections[0].enabled.peek()).toBe(false);
	window.dispatchEvent(new Event("online"));
	expect(state.connections[0].enabled.peek()).toBe(true);
	state.connections[0].transport.set({});
	state.connections[0].error.set(undefined);
	await settle();
	await settle();
	expect((document.querySelector("#message") as HTMLElement).textContent).toBe("");
	state.connections[0].failure.set(new Watch.Net.Errors.Session(Watch.Net.SessionCode.Expired));
	await settle();
	await manual.advance(Duration.millis(1));
	await settle();
	expect(state.connections[0].enabled.peek()).toBe(false);
	expect((document.querySelector("#message") as HTMLElement).textContent).toContain("expired");
	expect((document.querySelector("#message") as HTMLElement).textContent).not.toContain("static-token");
	state.connections[0].failure.set(new Error("diagnostic https://relay.test/?jwt=secret"));
	await settle();
	console.error = originalError;
	expect(errors.join(" ")).not.toContain("secret");
	teardown();
	clock.close();
});

test("try tokens renew proactively, reactively, and retry transient startup mint failures", async () => {
	const manual = new Manual();
	const clock = manual.install();
	let calls = 0;
	const watchToken = async () => {
		calls++;
		if (calls === 1) throw new Try.Unavailable("temporary");
		return {
			project: "try" as const,
			broadcast: "stha344ew9.hang",
			watchToken: `safe-test-token-${calls}`,
			expiresAt: wall().add(Duration.millis(500)),
		};
	};
	const state = setup(page(), watchToken);
	const pending = state.mount();
	await settle();
	await manual.advance(Duration.millis(200));
	const teardown = await pending;
	expect(calls).toBe(2);
	expect(state.connections[0].tokens.peek()).toEqual(["safe-test-token-2"]);
	await manual.advance(Duration.millis(250));
	await settle();
	expect(calls).toBe(3);
	state.connections[0].failure.set(new Watch.Net.Errors.Session(Watch.Net.SessionCode.Expired));
	await settle();
	await settle();
	expect(calls).toBe(4);
	expect(state.connections[0].tokens.peek()).toEqual(["safe-test-token-4"]);
	teardown();
	clock.close();
});

test("renderer and decoder failures recover with bounded retries and no secret output", async () => {
	const manual = new Manual();
	const clock = manual.install();
	const state = setup(page("#jwt=never-print-this"));
	const teardown = await state.mount();
	const firstCanvas = document.querySelector("canvas");
	state.players[0].renderer.out.error.set(Object.assign(new Error("GPU"), { name: "InvalidStateError" }));
	await manual.advance(Duration.millis(1));
	expect(document.querySelector("canvas")).not.toBe(firstCanvas);
	state.players[0].video.source.out.error.set(Object.assign(new Error(), { name: "NotSupportedError" }));
	await settle();
	expect((document.querySelector("#message") as HTMLElement).textContent).toContain("cannot decode");
	state.players[0].video.source.out.error.set(undefined);
	state.players[0].video.out.error.set(new Error("decoder reset"));
	await manual.advance(Duration.millis(100));
	expect(state.players.length).toBe(2);
	for (const delay of [200, 400, 800]) {
		state.players[state.players.length - 1].video.out.error.set(new Error("decoder reset"));
		await manual.advance(Duration.millis(delay));
	}
	await settle();
	expect(state.players.length).toBe(4);
	expect((document.querySelector("#message") as HTMLElement).textContent).toContain("decoder could not recover");
	expect((document.querySelector("#message") as HTMLElement).textContent).not.toContain("never-print-this");
	const message = document.querySelector("#message") as HTMLElement;
	window.dispatchEvent(new Event("pagehide"));
	expect(state.connections[0].closed).toBe(1);
	expect(state.players.every((player) => player.closed > 0)).toBe(true);
	expect(message.textContent).not.toContain("never-print-this");
	teardown();
	clock.close();
});

function credential(watchToken: string): Try.TryWatch {
	return {
		project: "try",
		broadcast: "stha344ew9.hang",
		watchToken,
		expiresAt: wall().add(Duration.millis(300)),
	};
}

test("expiry during proactive renewal restarts with the single pending token", async () => {
	const manual = new Manual();
	const clock = manual.install();
	const next = Promise.withResolvers<Try.TryWatch>();
	let calls = 0;
	const state = setup(page(), async () => (++calls === 1 ? credential("first") : next.promise));
	const teardown = await state.mount();
	const connection = state.connections[0];
	await manual.advance(Duration.millis(150));
	expect(calls).toBe(2);
	expect(connection.enabled.peek()).toBe(true);
	connection.error.set(new Watch.Net.Errors.Session(Watch.Net.SessionCode.Expired));
	await settle();
	expect(connection.enabled.peek()).toBe(false);
	expect(connection.tokens.peek()).toEqual(["first"]);
	next.resolve(credential("second"));
	await settle();
	await settle();
	expect(connection.tokens.peek()).toEqual(["second"]);
	expect(connection.enabled.peek()).toBe(true);
	expect(calls).toBe(2);
	teardown();
	clock.close();
});

test("a refusal followed by expiry in backoff forces a fresh credential or a visible stop", async () => {
	for (const recover of [true, false]) {
		const manual = new Manual();
		const clock = manual.install();
		let calls = 0;
		const state = setup(page(), async () => {
			if (++calls === 1) return credential("first");
			if (calls === 3 && recover) return credential("new");
			throw new Error("refused");
		});
		const teardown = await state.mount();
		await manual.advance(Duration.millis(350));
		expect(calls).toBe(3);
		expect(state.connections[0].enabled.peek()).toBe(recover);
		if (recover) expect(state.connections[0].tokens.peek()).toEqual(["new"]);
		else expect(document.querySelector("#message")?.textContent).toContain("refused");
		teardown();
		clock.close();
	}
});

test("disposing during renewal backoff removes pagehide and cancels the retry", async () => {
	const manual = new Manual();
	const clock = manual.install();
	let calls = 0;
	let renewal: AbortSignal | undefined;
	const state = setup(page(), async (_api, _broadcast, signal) => {
		if (++calls === 1) return credential("first");
		renewal = signal;
		throw new Error("refused");
	});
	const teardown = await state.mount();
	await manual.advance(Duration.millis(150));
	using remove = spyOn(window, "removeEventListener");
	teardown();
	expect(remove).toHaveBeenCalledWith("pagehide", teardown);
	expect(renewal?.aborted).toBe(true);
	window.dispatchEvent(new Event("pagehide"));
	await manual.advance(Duration.secs(1));
	expect(calls).toBe(2);
	expect(state.connections[0].closed).toBe(1);
	clock.close();
});

test("pagehide cancels startup during a try service outage before opening a connection", async () => {
	const manual = new Manual();
	const clock = manual.install();
	let startup: AbortSignal | undefined;
	let calls = 0;
	const state = setup(page(), async (_api, _broadcast, signal) => {
		calls++;
		startup = signal;
		throw new Try.Unavailable("offline");
	});
	const pending = state.mount();
	await settle();
	window.dispatchEvent(new Event("pagehide"));
	const teardown = await pending;
	expect(startup?.aborted).toBe(true);
	expect(document.querySelector("#message")?.textContent).toContain("cancelled");
	window.dispatchEvent(new Event("online"));
	await manual.advance(Duration.secs(1));
	expect(calls).toBe(1);
	expect(state.connections).toHaveLength(0);
	teardown();
	clock.close();
});
