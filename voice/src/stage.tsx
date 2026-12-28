// The voice demo on a small 16:9 stage, down to 400px wide: the cat, one caption, one button.
// Styled by stage.css inside `<moq-voice>`, whose light DOM fills the `challenge` slot, since
// Turnstile looks its widget up from the document.
import { type JSX, Show } from "solid-js";
import Cat from "./cat";
import type { Turn } from "./transcript";

export interface StageProps {
	voice?: AudioNode;
	/** The live reply-buffer lead meter, shown beneath the cat. */
	bufferLead?: JSX.Element;
	state: "idle" | "checking" | "challenge" | "minting" | "dialing" | "live";
	/** Whether a call can't start right now, which `status` explains. */
	disabled: boolean;
	status: string;
	/** Whether `status` says what went wrong. */
	failed: boolean;
	/** Seconds left in a live call. */
	remaining?: number;
	/** The newest run of speech, by either side. */
	turn?: Turn;
	onStart: () => void;
	onStop: () => void;
}

export default function Stage(props: StageProps) {
	const said = () => (props.state === "live" ? props.turn : undefined);
	return (
		<div class="voice" classList={{ "voice--challenge": props.state === "challenge" }}>
			<div class="voice__visual">
				<Cat voice={props.voice} class="voice__cat" />
				{props.bufferLead}
			</div>
			<div class="voice__body">
				<slot name="challenge" />
				<div class="voice__caption" classList={{ "voice__caption--said": said() !== undefined }}>
					<p role="status" aria-live="polite" classList={{ voice__failed: props.failed }}>
						{props.status}
					</p>
					<Show when={said()}>
						{(turn) => (
							<p class="voice__said">
								<b>{turn().who === "ai" ? "AI" : "You"}</b> {turn().text}{" "}
								<span class="voice__interim">{turn().interim}</span>
							</p>
						)}
					</Show>
				</div>
				<div class="voice__actions">
					<Show
						when={props.state !== "idle"}
						fallback={
							<button type="button" class="voice__start" disabled={props.disabled} onClick={() => props.onStart()}>
								Start talking
							</button>
						}
					>
						<button type="button" class="voice__stop" onClick={() => props.onStop()}>
							Stop
						</button>
					</Show>
					<Show when={props.remaining !== undefined}>
						<span class="voice__clock" role="timer" aria-label="Time left">
							{clock(props.remaining ?? 0)}
						</span>
					</Show>
				</div>
			</div>
			<p class="voice__privacy">{PRIVACY}</p>
		</div>
	);
}

/** Where a call's audio and words go, shown before anyone can start one. */
export const PRIVACY =
	"Your microphone goes to Deepgram, and the conversation to OpenAI and Cartesia. Don't share private information.";

/** Seconds as `m:ss`. */
export function clock(secs: number): string {
	return `${Math.floor(secs / 60)}:${String(secs % 60).padStart(2, "0")}`;
}
