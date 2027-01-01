import { type Wall, wall } from "@moq/clock";
import * as Watch from "@moq/watch";
import { assets } from "@moq/watch";
import type * as Broadcast from "../../lib/broadcast";
import * as Try from "../../lib/try";
import { isRetryable } from "../../lib/try";
import { ObsConfigError, parse, relay, sanitize } from "./obs-config";
import {
	canvasVisibility,
	connectionRetryDelay,
	mediaMessage,
	recoveryAllowed,
	recoveryDelay,
	renewalDelay,
} from "./obs-runtime";

export interface ObsMountDependencies {
	document?: Document;
	window?: Window;
	api?: string;
	relay?: string;
	connection?: (props: ConstructorParameters<typeof Watch.Net.Connection>[0]) => Watch.Net.Connection;
	player?: (props: ConstructorParameters<typeof Watch.Player>[0]) => Watch.Player;
	watchToken?: typeof Try.watchToken;
}

function defaultDependencies(): Required<Pick<ObsMountDependencies, "document" | "window" | "api" | "relay">> {
	return {
		document,
		window,
		api: import.meta.env.PUBLIC_API_URL,
		relay: import.meta.env.PUBLIC_RELAY_URL,
	};
}

function log(error: unknown): void {
	console.error(sanitize(error));
}
function isSession(error: unknown): error is Watch.Net.Errors.Session {
	return error instanceof Watch.Net.Errors.Session;
}
function code(error: unknown, wanted: readonly Watch.Net.SessionCode[]): boolean {
	return isSession(error) && wanted.includes(error.code);
}
function auth(error: unknown): boolean {
	return code(error, [
		Watch.Net.SessionCode.Unauthorized,
		Watch.Net.SessionCode.MalformedAuthToken,
		Watch.Net.SessionCode.Expired,
	]);
}
function terminal(error: unknown): boolean {
	return (
		auth(error) ||
		code(error, [Watch.Net.SessionCode.Version, Watch.Net.SessionCode.Unsupported]) ||
		error instanceof Watch.Net.Errors.RefusedRedirect
	);
}
function waitOnline(view: Window, ms: number, signal?: AbortSignal): Promise<void> {
	return new Promise((resolve, reject) => {
		let settled = false;
		const timer = new AbortController();
		const finish = (error?: unknown) => {
			if (settled) return;
			settled = true;
			view.removeEventListener("online", online);
			signal?.removeEventListener("abort", abort);
			timer.abort();
			if (error === undefined) resolve();
			else reject(error);
		};
		const online = () => finish();
		const abort = () => finish(signal?.reason ?? new DOMException("timer closed", "AbortError"));
		if (signal?.aborted) return abort();
		signal?.addEventListener("abort", abort, { once: true });
		view.addEventListener("online", online, { once: true });
		void Watch.Clock.sleep(Watch.Clock.Duration.millis(ms), { signal: timer.signal }).then(
			() => finish(),
			(error) => finish(error),
		);
	});
}
async function mint(
	view: Window,
	api: string,
	broadcast: Broadcast.Broadcast,
	signal: AbortSignal,
	watchToken: typeof Try.watchToken,
): Promise<Try.TryWatch> {
	let delay = 200;
	for (;;) {
		signal.throwIfAborted();
		try {
			return await watchToken(api, broadcast, signal);
		} catch (error) {
			if (!isRetryable(error)) throw error;
			log(error);
			await waitOnline(view, delay, signal);
			delay = Math.min(delay * 2, 5000);
		}
	}
}
function makePlayer(
	player: (props: ConstructorParameters<typeof Watch.Player>[0]) => Watch.Player,
	connection: Watch.Net.Connection,
	broadcast: Broadcast.Broadcast,
	canvas: Watch.Signals.Getter<HTMLCanvasElement | undefined>,
	playerEnabled: Watch.Signals.Signal<boolean>,
): Watch.Player {
	return player({
		origin: connection.origin,
		name: Watch.Net.Path.from(broadcast.name),
		enabled: playerEnabled,
		follow: true,
		video: { canvas, visible: "always" },
		audio: { muted: false, volume: 1 },
		viewer: { viewers: connection.viewers },
	});
}
export async function mount(
	config: ReturnType<typeof parse>,
	supplied: ObsMountDependencies = {},
): Promise<() => void> {
	const deps = { ...defaultDependencies(), ...supplied };
	const view = deps.window;
	const doc = deps.document;
	const message = doc.querySelector<HTMLElement>("#message");
	const canvasNode = doc.querySelector("canvas");
	if (!canvasNode || !message) throw new Error("OBS page is missing its media surface.");
	const show = (text: string | undefined) => {
		message.textContent = text ?? "";
		message.dataset.visible = String(text !== undefined);
	};
	const canvas = new Watch.Signals.Signal<HTMLCanvasElement | undefined>(canvasNode);
	const enabled = new Watch.Signals.Signal(true);
	const playerEnabled = new Watch.Signals.Signal(true);
	const tokens = new Watch.Signals.Signal<readonly string[]>([]);
	const expiry = new Watch.Signals.Signal<Wall | undefined>(undefined);
	const playerSignal = new Watch.Signals.Signal<Watch.Player | undefined>(undefined);
	const terminalError = new Watch.Signals.Signal<string | undefined>(undefined);
	const operatorError = new Watch.Signals.Signal<string | undefined>(undefined);
	const connectionFactory = supplied.connection ?? ((props) => new Watch.Net.Connection(props));
	const playerFactory = supplied.player ?? ((props) => new Watch.Player(props));
	const watchToken = supplied.watchToken ?? Try.watchToken;
	const relayUrl = relay(config, deps.relay, Boolean(config.jwt || config.needsTryToken));
	const lifetime = new AbortController();
	const { signal } = lifetime;
	if (config.needsTryToken) {
		const cancel = () => lifetime.abort();
		view.addEventListener("pagehide", cancel, { once: true });
		try {
			const minted = await mint(view, deps.api, config.broadcast, signal, watchToken);
			signal.throwIfAborted();
			tokens.set([minted.watchToken]);
			expiry.set(minted.expiresAt);
		} catch (error) {
			if (!signal.aborted) throw error;
			show("OBS startup cancelled. Reload the source to try again.");
			return () => {};
		} finally {
			view.removeEventListener("pagehide", cancel);
		}
	} else if (config.jwt) tokens.set([config.jwt]);
	const connection = connectionFactory({
		url: relayUrl,
		enabled,
		tokens,
		backoff: { max: Watch.Clock.Duration.secs(5) },
	});
	let player = makePlayer(playerFactory, connection, config.broadcast, canvas, playerEnabled);
	playerSignal.set(player);
	let closed = false;
	let retryCancel: (() => void) | undefined;
	let startupRetries = 0;
	let gpuRetries = 0;
	let decoderRetries = 0;
	let rendererRecoveryCancel: (() => void) | undefined;
	let decoderRecoveryCancel: (() => void) | undefined;
	let lastError: unknown;
	let lastFailure: unknown;
	let lastAudioError: unknown;
	let renewing: { restart: boolean; reactive: boolean } | undefined;
	const renew = async (restart = false, reactive = false) => {
		if (closed || !config.needsTryToken || terminalError.peek()) return;
		if (restart) {
			retryCancel?.();
			enabled.set(false);
		}
		// An expired session can race a proactive mint. Upgrade that same
		// request so the new token is installed before reconnecting.
		if (renewing) {
			renewing.restart ||= restart;
			renewing.reactive ||= reactive;
			return;
		}
		const pending = { restart, reactive };
		renewing = pending;
		try {
			if (restart) {
				operatorError.set("Connection unavailable. Retrying soon.");
				await waitOnline(view, connectionRetryDelay(startupRetries++), signal);
			}
			for (let attempt = 0; !closed; attempt++) {
				try {
					const minted = await mint(view, deps.api, config.broadcast, signal, watchToken);
					if (closed || terminalError.peek()) return;
					tokens.set([minted.watchToken]);
					expiry.set(minted.expiresAt);
					if (pending.restart) enabled.set(true);
					operatorError.set(undefined);
					return;
				} catch (error) {
					if (closed) return;
					// mint handles transient outages. Retry a refusal only while
					// the current credential is still usable.
					if (pending.restart || pending.reactive || !expiry.peek()?.gt(wall())) {
						terminalError.set("The try relay refused its watch credentials.");
						enabled.set(false);
						return;
					}
					log(error);
					const delay = connectionRetryDelay(attempt);
					await Watch.Clock.sleep(Watch.Clock.Duration.millis(delay), { signal });
					if (!expiry.peek()?.gt(wall())) {
						pending.restart = true;
						retryCancel?.();
						enabled.set(false);
					}
				}
			}
		} catch (error) {
			if (!signal.aborted) log(error);
		} finally {
			renewing = undefined;
		}
	};
	const retry = (error: unknown) => {
		if (closed || retryCancel !== undefined || renewing?.restart || terminalError.peek()) return;
		operatorError.set(`Connection unavailable. Retrying soon. (${sanitize(error)})`);
		enabled.set(false);
		const delay = connectionRetryDelay(startupRetries++);
		const controller = new AbortController();
		const online = () => {
			controller.abort();
			if (retryCancel === cancel) retryCancel = undefined;
			view.removeEventListener("online", online);
			if (!closed) enabled.set(true);
		};
		const cancel = () => {
			controller.abort();
			view.removeEventListener("online", online);
			if (retryCancel === cancel) retryCancel = undefined;
		};
		retryCancel = cancel;
		view.addEventListener("online", online, { once: true });
		void Watch.Clock.sleep(Watch.Clock.Duration.millis(delay), { signal: controller.signal }).then(
			() => {
				if (retryCancel !== cancel) return;
				retryCancel = undefined;
				view.removeEventListener("online", online);
				if (!closed) enabled.set(true);
			},
			() => {},
		);
	};
	const rebuild = (kind: "renderer" | "decoder") => {
		if (kind === "renderer" && decoderRecoveryCancel !== undefined) return;
		if (kind === "renderer" && rendererRecoveryCancel !== undefined) return;
		if (kind === "decoder" && decoderRecoveryCancel !== undefined) return;
		if (kind === "decoder" && rendererRecoveryCancel !== undefined) {
			rendererRecoveryCancel();
			rendererRecoveryCancel = undefined;
		}
		const count = kind === "renderer" ? ++gpuRetries : ++decoderRetries;
		if (!recoveryAllowed(count)) {
			operatorError.set(
				kind === "renderer" ? "The graphics renderer could not recover." : "The video decoder could not recover.",
			);
			return;
		}
		const delay = recoveryDelay(kind, count);
		const controller = new AbortController();
		const cancel = () => controller.abort();
		if (kind === "renderer") rendererRecoveryCancel = cancel;
		else decoderRecoveryCancel = cancel;
		void Watch.Clock.sleep(Watch.Clock.Duration.millis(delay), { signal: controller.signal }).then(
			() => {
				if (kind === "renderer") {
					if (rendererRecoveryCancel !== cancel) return;
					rendererRecoveryCancel = undefined;
				} else {
					if (decoderRecoveryCancel !== cancel) return;
					decoderRecoveryCancel = undefined;
				}
				if (closed) return;
				const next = doc.createElement("canvas");
				next.setAttribute("aria-hidden", "true");
				canvas.peek()?.replaceWith(next);
				canvas.set(next);
				if (kind === "renderer") return;
				player.close();
				player = makePlayer(playerFactory, connection, config.broadcast, canvas, playerEnabled);
				playerSignal.set(player);
			},
			() => {
				if (kind === "renderer" && rendererRecoveryCancel === cancel) rendererRecoveryCancel = undefined;
				if (kind === "decoder" && decoderRecoveryCancel === cancel) decoderRecoveryCancel = undefined;
			},
		);
	};
	const mediaEffect = new Watch.Signals.Effect((effect) => {
		const current = effect.get(playerSignal);
		const fatal = effect.get(terminalError);
		const operator = effect.get(operatorError);
		if (!current) {
			show(fatal ?? operator);
			return;
		}
		const timestamp = effect.get(current.renderer.out.timestamp);
		const currentCanvas = canvas.peek();
		if (currentCanvas) currentCanvas.style.visibility = canvasVisibility(timestamp);
		if (timestamp !== undefined) {
			gpuRetries = 0;
			decoderRetries = 0;
			startupRetries = 0;
			rendererRecoveryCancel?.();
			rendererRecoveryCancel = undefined;
			decoderRecoveryCancel?.();
			decoderRecoveryCancel = undefined;
			if (!fatal) operatorError.set(undefined);
		}
		const rendererError = effect.get(current.renderer.out.error);
		if (rendererError?.name === "InvalidStateError") rebuild("renderer");
		else if (rendererError) operatorError.set("The graphics renderer failed.");
		const videoError = effect.get(current.video.out.error);
		if (videoError && effect.get(current.video.source.out.error)?.name !== "NotSupportedError") rebuild("decoder");
		const sourceError = effect.get(current.video.source.out.error);
		const status = effect.get(current.broadcast.out.status);
		const audioError = effect.get(current.audio.out.error);
		const visible = mediaMessage({
			fatal,
			operator,
			timestamp,
			sourceError: sourceError?.name,
			status,
			audioError: audioError !== undefined,
		});
		if (audioError && timestamp !== undefined && audioError !== lastAudioError) {
			lastAudioError = audioError;
			log(audioError);
		} else if (audioError === undefined) {
			lastAudioError = undefined;
		}
		show(visible);
	});
	const connectionEffect = new Watch.Signals.Effect((effect) => {
		const error = effect.get(connection.error);
		const failure = effect.get(connection.failure);
		const transport = effect.get(connection.transport);
		if (transport && error === undefined && failure === undefined && terminalError.peek() === undefined) {
			operatorError.set(undefined);
		}
		if (error && error !== lastError) {
			lastError = error;
			if (config.needsTryToken && auth(error)) void renew(true);
			else if (terminal(error)) {
				terminalError.set(
					config.jwt ? "The OBS token was refused or expired." : "The relay refused this OBS connection.",
				);
				enabled.set(false);
			} else retry(error);
		}
		if (failure && failure !== lastFailure) {
			lastFailure = failure;
			if (config.needsTryToken && auth(failure)) void renew(false, true);
			else if (config.jwt && auth(failure)) {
				terminalError.set("The OBS token expired or was revoked.");
				enabled.set(false);
			} else log(failure);
		}
	});
	const teardown = () => {
		if (closed) return;
		closed = true;
		lifetime.abort();
		retryCancel?.();
		rendererRecoveryCancel?.();
		decoderRecoveryCancel?.();
		mediaEffect.close();
		connectionEffect.close();
		player.close();
		connection.close();
	};
	const expiryEffect = new Watch.Signals.Effect((effect) => {
		const at = effect.get(expiry);
		if (!config.needsTryToken || at === undefined) return;
		effect.timer(() => void renew(), renewalDelay(at));
	});
	const pagehide = () => {
		view.removeEventListener("pagehide", pagehide);
		expiryEffect.close();
		teardown();
	};
	view.addEventListener("pagehide", pagehide, { once: true });
	return pagehide;
}
export async function start(): Promise<() => void> {
	assets("/assets/");
	return mount(parse(location));
}

if (
	typeof document !== "undefined" &&
	typeof window !== "undefined" &&
	(globalThis as { __MOQ_OBS_TEST__?: boolean }).__MOQ_OBS_TEST__ !== true
) {
	try {
		await start();
	} catch (error) {
		const message = document.querySelector<HTMLElement>("#message");
		const text = error instanceof ObsConfigError ? error.message : "OBS playback could not be configured.";
		if (message) {
			message.textContent = text;
			message.dataset.visible = "true";
		}
		log(error);
	}
}
