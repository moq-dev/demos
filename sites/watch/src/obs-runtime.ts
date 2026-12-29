export type ObsStatus = "live" | "offline" | "connecting" | "loading" | "error" | "unsupported";

export interface MediaErrorState {
	fatal?: string;
	operator?: string;
	timestamp?: unknown;
	sourceError?: string;
	status?: ObsStatus;
	audioError?: boolean;
}

/** Keep the media surface hidden until the renderer has a frame timestamp. */
export function canvasVisibility(timestamp: unknown): "hidden" | "visible" {
	return timestamp === undefined ? "hidden" : "visible";
}

/** Pick only operator-fixable messages. Transient offline states remain transparent. */
export function mediaMessage(state: MediaErrorState): string | undefined {
	if (state.fatal || state.operator) return state.fatal ?? state.operator;
	if (state.sourceError === "NotSupportedError") return "This OBS browser cannot decode the broadcast video.";
	if (state.status === "error") return "The relay refused this broadcast.";
	if (state.status === "unsupported") return "This broadcast needs a newer player.";
	if (state.audioError && state.timestamp === undefined) return "The OBS browser could not render broadcast audio.";
	return undefined;
}

/** Increasing decoder recovery delays avoid spending the bounded budget during one reset burst. */
export function recoveryDelay(kind: "renderer" | "decoder", attempt: number): number {
	return kind === "renderer" ? 0 : Math.min(100 * 2 ** Math.max(0, attempt - 1), 1000);
}
