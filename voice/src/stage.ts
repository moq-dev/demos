import { create } from "@moq/demo-ui/dom";
import type { Stage } from "@moq/demo-ui/embed";
import { NetworkStatsHud } from "@moq/demo-ui/stats";
import { Clock } from "@moq/publish";
import type { Effect } from "@moq/signals";
import { mountCat } from "./cat.ts";
import { freezeEnabled } from "./freeze.ts";
import { BUFFER_LEAD_WINDOW_SECS, type Outcome, sessionReplying, type VoiceSession } from "./session.ts";
import { mountTranscript } from "./transcript.ts";

const UNCONFIGURED = "The voice demo isn't set up on this site.";
const OUTCOMES: Record<Outcome, string> = {
	unavailable: "The demo is broken on our end. Try again in a bit.",
	challenge: "The bot check didn't pass. Try again.",
	rate_limited: "Too many calls from your network. Try again in a minute.",
	offline: "The self-hosted voice agent is offline right now.",
	busy: "Every line is busy. Try again in a few minutes.",
	daily_budget: "We're out of AI minutes for today. Come back tomorrow (UTC).",
	unsupported: "This browser can't run the demo. Try a current Chrome, Safari, or Firefox.",
	microphone: "No microphone access. Allow it in your browser's site settings, then try again.",
	no_microphone: "No microphone found. Plug one in and try again.",
	no_pickup: "Nobody picked up. Try again in a minute.",
	dropped: "The call dropped. Try again.",
	time_up: "Time is up. That's the demo.",
};

const PRIVACY =
	"Your microphone goes to Deepgram, and the conversation to OpenAI and Cartesia. Don't share private information.";

/** Seconds as `m:ss`. */
function clock(secs: number): string {
	return `${Math.floor(secs / 60)}:${String(secs % 60).padStart(2, "0")}`;
}

function summary(session: VoiceSession): string {
	switch (session.state.peek()) {
		case "checking":
			return "Asking for your microphone...";
		case "challenge":
			return "Checking you're not a bot...";
		case "minting":
			return "Getting a line...";
		case "dialing":
			return "Waiting for the agent to pick up...";
		case "live":
			return "Live. Talk normally, and interrupt whenever.";
	}
	const why = session.outcome.peek();
	if (why) return OUTCOMES[why];
	if (!session.configured.peek()) return UNCONFIGURED;
	const agent = session.agent.peek();
	if (!agent) return session.connected.peek() ? OUTCOMES.offline : "Connecting to relay...";
	if (agent.budget_exhausted) return OUTCOMES.daily_budget;
	if (agent.busy) return `Every line is busy (${agent.active}/${agent.max}). Try again in a few minutes.`;
	const secs = agent.max_duration_secs;
	const limit = secs < 60 ? `${secs} seconds` : `${Math.round(secs / 60)} minute${secs < 90 ? "" : "s"}`;
	return `${limit}, English, self-hosted preview (${agent.active}/${agent.max} active). Needs your microphone.`;
}

/** The same call controls and buffer meter drive both layouts. */
export function mountStage(effects: Effect, { root, compact, connection }: Stage, session: VoiceSession): void {
	const visual = create("div", { className: "voice__visual" });
	// Detach the cat's analyser whenever reply audio is stalled so RAF parks at 0 Hz between replies.
	const speaking = effects.computed((effect) =>
		effect.get(sessionReplying(session)) ? effect.get(session.voice) : undefined,
	);
	effects.cleanup(mountCat(visual, { voice: speaking, class: "voice__cat" }));
	const value = create("span", { className: "buffer-lead__value" });
	const progress = create("progress", {
		className: "buffer-lead__track",
		max: BUFFER_LEAD_WINDOW_SECS,
		attributes: { "aria-label": "Reply audio buffered ahead of playback" },
	});
	visual.append(
		create(
			"div",
			{ className: "buffer-lead" },
			create(
				"div",
				{ className: "buffer-lead__heading" },
				create("span", { className: "buffer-lead__label" }, "Reply buffer"),
				value,
			),
			progress,
		),
	);

	const status = create("p", { attributes: { role: "status", "aria-live": "polite" } });
	const said = create("p", { className: "voice__said", hidden: true });
	const caption = create("div", { className: "voice__caption" }, status, said);
	const button = create("button", { type: "button" });
	const freeze = create("button", { type: "button", className: "voice__freeze", title: "Freeze network 3s" });
	const timer = create("span", {
		className: "voice__clock",
		hidden: true,
		attributes: { role: "timer", "aria-label": "Time left" },
	});
	const stage = create(
		"div",
		{ className: "voice" },
		visual,
		create(
			"div",
			{ className: "voice__body" },
			create("slot", { name: "challenge" }),
			caption,
			create("div", { className: "voice__actions" }, button, freeze, timer),
		),
		create("p", { className: "voice__privacy" }, PRIVACY),
	);
	const hud = new NetworkStatsHud(effects, {
		connection: (effect) => effect.get(session.callConnection) ?? connection,
		media: () => session.mediaStats(),
		audioOnly: true,
		audioLabels: { sent: "Caller audio", received: "Agent audio" },
	});
	stage.append(hud.element);
	root.append(stage);
	effects.cleanup(() => stage.remove());

	let freezeHidden: boolean | undefined;
	let freezeDisabled: boolean | undefined;
	let freezeText: string | undefined;
	const updateFreeze = (lead?: number) => {
		const state = session.state.peek();
		const log = session.log.peek();
		const currentLead = lead ?? log?.bufferLead ?? 0;
		const nextHidden = state !== "live";
		if (nextHidden !== freezeHidden) {
			freezeHidden = nextHidden;
			freeze.hidden = nextHidden;
		}
		const nextDisabled =
			state !== "live" ||
			!log ||
			!session.freezeAvailable.peek() ||
			!freezeEnabled(log.isReplying, currentLead, log.replyFinished) ||
			session.freezeRemaining.peek() !== undefined;
		if (nextDisabled !== freezeDisabled) {
			freezeDisabled = nextDisabled;
			freeze.disabled = nextDisabled;
		}
		// The compact stage has one row for the controls.
		const remaining = session.freezeRemaining.peek();
		const nextText =
			remaining === undefined
				? compact
					? "Freeze 3s"
					: "Freeze network 3s"
				: `${compact ? "Frozen" : "Network frozen"} ${remaining}s`;
		if (nextText !== freezeText) {
			freezeText = nextText;
			freeze.textContent = nextText;
		}
	};

	const controls = () => {
		const state = session.state.peek();
		const agent = session.agent.peek();
		const idle = state === "idle";
		button.className = idle ? "voice__start" : "voice__stop";
		button.textContent = idle ? "Start talking" : "Stop";
		button.disabled = idle && (!session.configured.peek() || !agent || agent.busy || agent.budget_exhausted);

		stage.classList.toggle("voice--challenge", state === "challenge");
		const outcome = session.outcome.peek();
		status.classList.toggle("voice__failed", !!outcome && outcome !== "time_up");
		const message = summary(session);
		if (message !== status.textContent) status.textContent = message;
		updateFreeze();
	};
	controls();
	for (const signal of [session.state, session.outcome, session.agent, session.configured, session.connected]) {
		effects.cleanup(signal.subscribe(controls));
	}
	effects.cleanup(session.freezeRemaining.subscribe(() => updateFreeze()));
	effects.event(button, "click", () => {
		if (session.state.peek() === "idle") void session.start();
		else session.stop();
		controls();
	});
	effects.event(freeze, "click", () => {
		session.freeze(3000);
		updateFreeze();
	});
	effects.watch(session.remaining, (remaining) => {
		timer.hidden = remaining === undefined;
		timer.textContent = remaining === undefined ? "" : clock(remaining);
	});

	if (compact) {
		effects.run((effect) => {
			const turn = effect.get(session.state) === "live" ? effect.get(session.transcript).at(-1) : undefined;
			caption.classList.toggle("voice__caption--said", !!turn);
			said.hidden = !turn;
			if (turn)
				said.replaceChildren(
					create("b", {}, turn.who === "ai" ? "AI" : "You"),
					` ${turn.text} `,
					create("span", { className: "voice__interim" }, turn.interim),
				);
		});
	}
	const transcript = compact ? undefined : mountTranscript(effects, stage);
	let lastLeadLabel: string | undefined;
	let lastProgress: number | undefined;
	const draw = () => {
		const state = session.state.peek();
		const live = state === "live" || state === "dialing";
		const log = session.log.peek();
		const lead = live && log ? log.bufferLead : 0;
		const leadLabel = lead.toFixed(1);
		if (leadLabel !== lastLeadLabel) {
			lastLeadLabel = leadLabel;
			value.textContent = `+${leadLabel}s buffered ahead`;
			progress.setAttribute("aria-valuetext", `${leadLabel} seconds buffered ahead`);
		}
		const nextProgress = Math.min(BUFFER_LEAD_WINDOW_SECS, lead);
		if (nextProgress !== lastProgress) {
			lastProgress = nextProgress;
			progress.value = nextProgress;
		}
		updateFreeze(lead);
		transcript?.(session.transcript.peek(), log, live);
	};
	draw();
	effects.run((effect) => {
		const state = effect.get(session.state);
		draw();
		if (state === "dialing" || state === "live") effect.interval(draw, Clock.Duration.millis(100));
	});
}
