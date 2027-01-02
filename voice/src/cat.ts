// The voice demo cat, lip-syncing to whatever `voice` plays, with mouths on twos like a cartoon.
//
// Mouths are separate files so they can be redrawn by hand: public/voice/mouth/<shape>.svg, one
// per name in SHAPES. Each is a 200x120 box whose point (100,50) is the center of the mouth, and
// the box sits at (108,265) in the cat's 420x420 favicon box, just under the eyes. Draw on
// transparent: the cat's slate shows through.
import { Duration } from "@moq/clock";
import theme from "@moq/demo-ui/theme.css?inline";
import { Effect, type GetterInit, getter } from "@moq/signals";
import bigD from "../public/voice/mouth/big-d.svg?raw";
import bigO from "../public/voice/mouth/big-o.svg?raw";
import rest from "../public/voice/mouth/rest.svg?raw";
import slit from "../public/voice/mouth/slit.svg?raw";
import smallO from "../public/voice/mouth/small-o.svg?raw";
import { isStill } from "./motion.ts";
import { centroid, ease, follow, level, pick, SHAPES, type Shape } from "./mouth.ts";

// The original cat favicon, in its own upside-down tenths.
const M =
	"M1051 3668c-57-38-76-94-141-404-33-159-79-372-101-474-22-102-69-322-104-490-109-521-163-769-200-930-64-277-96-443-102-532l-6-87 31-31c25-24 37-30 54-25 57 17 111 103 163 258 87 260 535 2103 535 2200 0 47 25 10 90-136 165-368 249-517 338-598 98-89 99-90 471-60 130 10 266 18 302 18 111-1 141 20 267 188 116 154 182 261 264 425 63 126 57 114 63 108 3-3 23-120 45-259 56-366 85-537 170-989 16-91 46-259 66-375 58-349 87-447 208-705l81-174 6 54c4 30 17 118 30 195 18 109 22 178 22 310-1 211-12 288-148 1010-19 99-55 299-80 445-82 469-122 639-192 815-46 115-76 159-121 181-45 21-79 11-107-33-11-18-32-37-47-44-42-17-103-90-141-166-74-146-230-503-264-603-20-58-39-108-42-112-4-4-35-3-70 3-94 17-284-2-456-45-76-20-140-34-140-33-23 36-163 316-239 477-116 247-204 415-251 481-18 25-35 55-39 65-3 11-22 35-41 54-47 45-123 54-174 18z";
const EYES = [
	"M2306 2070c-39-12-73-46-101-101-50-98-41-173 29-243 53-53 95-63 170-42 145 43 191 228 83 334-56 54-116 71-181 52z",
	"M1715 2035c-92-33-147-134-124-229 32-137 195-182 295-82 66 66 71 165 13 245-51 71-112 93-184 66z",
];
const FAVICON = "translate(0 420) scale(0.1 -0.1)";
// Squash the eyes toward their middle row.
const BLINK = "translate(0 230) scale(1 0.15) translate(0 -230)";

// Imported, so a page that embeds the cat need not host them.
const MOUTHS: Record<Shape, string> = { rest, slit, "small-o": smallO, "big-d": bigD, "big-o": bigO };
let mounts = 0;

// The hand-drawn files share IDs. Keep every use and clip path local to one shape on one cat.
function mouth(shape: Shape, mount: number): SVGGElement {
	const group = document.createElementNS("http://www.w3.org/2000/svg", "g");
	group.setAttribute("data-mouth", shape);
	group.setAttribute("transform", "translate(108 265)");
	group.setAttribute("visibility", shape === "rest" ? "visible" : "hidden");
	const prefix = `moq-cat-${mount}-${shape}-`;
	group.innerHTML = MOUTHS[shape].replace(/(\bid="|\bhref="#|url\(#)/g, `$1${prefix}`);
	const drawing = group.querySelector("svg");
	if (!drawing) throw new Error(`Missing mouth drawing for ${shape}`);
	drawing.querySelector("title")?.remove();
	// Drop the standalone file's comment and viewport. The path coordinates are already in cat units.
	group.replaceChildren(...drawing.children);
	return group;
}

// Mouths on twos at 24 fps.
const MOUTH_MS = 83;
const BLINK_MS = 120;
// Wait through short inter-word pauses before parking RAF on a connected voice, then poll RMS
// faster than half a mouth frame so speech resumes without visible lag.
const SILENCE_HOLD_MS = 350;
const SILENCE_POLL_MS = 40;
// An analyser smooths once per spectrum read. This is the default 0.8 per 60 Hz frame, over a mouth step.
const SMOOTHING = 0.8 ** (MOUTH_MS / (1000 / 60));
// Below this, `pick` always rests.
const REST = 0.08;

type Tap = { analyser: AnalyserNode; samples: Float32Array<ArrayBuffer>; spectrum: Float32Array<ArrayBuffer> };

// With no voice, `babble` makes up speech: bursts of syllables, each a random loudness and
// brightness, through the same lip sync as the real thing. Reduced motion keeps the cat still,
// apart from lip sync to a real voice.
export function mountCat(
	parent: HTMLElement | ShadowRoot,
	props: {
		voice?: GetterInit<AudioNode | undefined>;
		babble?: boolean;
		class?: string;
	} = {},
): () => void {
	const effects = new Effect();
	const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
	svg.setAttribute("viewBox", "0 0 420 420");
	svg.setAttribute("role", "img");
	svg.setAttribute("aria-label", "The MoQ cat");
	if (props.class) svg.setAttribute("class", props.class);
	svg.innerHTML = `
		<rect width="420" height="420" rx="90" fill="var(--_surface)" />
		<path transform="${FAVICON}" d="${M}" fill="var(--_ink)" />
		<g><g transform="${FAVICON}" fill="var(--_accent)">
			${EYES.map((d) => `<path d="${d}" />`).join("")}
		</g></g>`;
	const eyes = svg.querySelector("g");
	const mount = ++mounts;
	const mouths = new Map(
		SHAPES.map((shape) => {
			const group = mouth(shape, mount);
			svg.append(group);
			return [shape, group] as const;
		}),
	);
	parent.append(svg);
	effects.cleanup(() => svg.remove());

	let shape: Shape = "rest";
	function setShape(next: Shape) {
		if (shape === next) return;
		mouths.get(shape)?.setAttribute("visibility", "hidden");
		mouths.get(next)?.setAttribute("visibility", "visible");
		shape = next;
	}
	let blink = false;
	function setBlink(next: boolean) {
		if (blink === next) return;
		blink = next;
		if (next) eyes?.setAttribute("transform", BLINK);
		else eyes?.removeAttribute("transform");
	}
	let tap: Tap | undefined;

	let open = 0;
	// The voice's brightness now and on average, in Hz, to tell its dark sounds from its bright.
	let bright = 0;
	let usual = 0;
	// The previous frame's time, or undefined when the loop starts or resumes.
	let last: number | undefined;
	let mouthAt: number | undefined;
	let silentFor = 0;
	let stopBlink: (() => void) | undefined;
	let stopPoll: (() => void) | undefined;
	let frame = 0;
	let disposed = false;
	let visible = true;
	let silent = false;
	const reduce = typeof matchMedia === "function" ? matchMedia("(prefers-reduced-motion: reduce)") : undefined;
	let still = isStill();
	let syllable = { open: 0, tone: 1, closeAt: 0, endAt: 0 };
	let syllables = 0;

	const cancelFrame = () => {
		if (frame) cancelAnimationFrame(frame);
		frame = 0;
		last = undefined;
		mouthAt = undefined;
	};
	const cancelPoll = () => {
		stopPoll?.();
		stopPoll = undefined;
	};
	const suspended = () => disposed || document.hidden || !visible;

	// Schedule frames only while something can move. Safe to call any time.
	const syncLoop = () => {
		const idle = !tap && (still || !props.babble);
		// A closing mouth only approaches zero, so finish once it looks shut.
		if (idle && open < REST) {
			open = 0;
			setShape("rest");
		}
		if (suspended()) {
			cancelFrame();
			cancelPoll();
			return;
		}
		if (tap && silent && open < REST) {
			open = 0;
			setShape("rest");
			cancelFrame();
			stopPoll ??= effects.run((effect) => {
				const poll = () => {
					if (!tap || suspended()) return;
					tap.analyser.getFloatTimeDomainData(tap.samples);
					if (level(tap.samples) > 0) {
						silent = false;
						silentFor = 0;
						cancelPoll();
						syncLoop();
						return;
					}
					effect.timer(poll, Duration.millis(SILENCE_POLL_MS));
				};
				effect.timer(poll, Duration.millis(SILENCE_POLL_MS));
			});
			return;
		}
		cancelPoll();
		if (!idle || open >= REST) {
			frame ||= requestAnimationFrame(tick);
			return;
		}
		cancelFrame();
	};
	const syncStill = () => {
		still = isStill();
		if (still || suspended()) {
			stopBlink?.();
			stopBlink = undefined;
			setBlink(false);
			if (still && !tap) open = 0;
		} else {
			stopBlink ??= effects.run((effect) => {
				const blink = () => {
					setBlink(true);
					effect.timer(() => {
						setBlink(false);
						effect.timer(blink, Duration.millis(2000 + Math.random() * 4000));
					}, Duration.millis(BLINK_MS));
				};
				effect.timer(blink, Duration.millis(2500));
			});
		}
		syncLoop();
	};

	const tick = (now: number) => {
		frame = 0;
		if (last === undefined) {
			// Time spent stopped does not count.
			last = now;
			mouthAt = undefined;
		}
		const dt = now - last;
		last = now;

		let target = 0;
		let tone = 1;
		if (props.babble && !still && !tap) {
			if (now >= syllable.endAt) {
				// Between phrases, a breath.
				const pause = syllables-- <= 0;
				if (pause) syllables = 3 + Math.floor(Math.random() * 8);
				const ms = pause ? 700 + Math.random() * 1500 : 140 + Math.random() * 120;
				syllable = {
					open: pause ? 0 : 0.2 + Math.random() * 0.8,
					tone: 0.7 + Math.random() * 0.5,
					// Close a little before the next one so syllables read apart.
					closeAt: now + ms * 0.65,
					endAt: now + ms,
				};
			}
			target = now < syllable.closeAt ? syllable.open : 0;
			tone = syllable.tone;
		} else if (tap) {
			tap.analyser.getFloatTimeDomainData(tap.samples);
			target = level(tap.samples);
		}
		open = follow(open, target, dt);

		if (tap && target === 0 && open < REST) {
			open = 0;
			setShape("rest");
			silentFor += dt;
			if (silentFor >= SILENCE_HOLD_MS) {
				silent = true;
				syncLoop();
				return;
			}
		} else {
			silentFor = 0;
		}

		// The mouth has had no time to open on the frame that starts the loop, so wait for the next.
		if (dt > 0 && (mouthAt === undefined || now - mouthAt >= MOUTH_MS)) {
			const dtMouth = mouthAt === undefined ? dt : now - mouthAt;
			mouthAt = now;
			if (tap) {
				if (target > 0) {
					const { analyser, spectrum } = tap;
					analyser.getFloatFrequencyData(spectrum);
					const hz = centroid(spectrum, analyser.context.sampleRate / analyser.fftSize);
					bright = bright ? ease(bright, hz, 0.3, dtMouth) : hz;
					usual = usual ? ease(usual, hz, 0.02, dtMouth) : hz;
				}
				if (usual) tone = bright / usual;
			}
			setShape(pick(open, tone));
		}

		syncLoop();
	};
	if (typeof IntersectionObserver === "function") {
		const observer = new IntersectionObserver((entries) => {
			const entry = entries.at(-1);
			if (!entry) return;
			const next = entry.isIntersecting;
			if (next === visible) return;
			visible = next;
			syncStill();
		});
		observer.observe(svg);
		effects.cleanup(() => observer.disconnect());
	}
	document.addEventListener("motion", syncStill);
	document.addEventListener("visibilitychange", syncStill);
	reduce?.addEventListener("change", syncStill);
	effects.cleanup(() => {
		document.removeEventListener("motion", syncStill);
		document.removeEventListener("visibilitychange", syncStill);
		reduce?.removeEventListener("change", syncStill);
	});
	syncStill();

	// A side branch off the player's output: nothing downstream of the analyser, so playback is
	// untouched.
	const source = getter(props.voice);
	effects.run((effect) => {
		const voice = effect.get(source);
		if (!voice) return;
		const analyser = new AnalyserNode(voice.context, { fftSize: 1024, smoothingTimeConstant: SMOOTHING });
		voice.connect(analyser);
		const current = {
			analyser,
			samples: new Float32Array(analyser.fftSize),
			spectrum: new Float32Array(analyser.frequencyBinCount),
		};
		tap = current;
		silent = false;
		silentFor = 0;
		syncLoop();
		effect.cleanup(() => {
			if (tap === current) {
				tap = undefined;
				silent = false;
				silentFor = 0;
			}
			syncLoop();
			// The player can disconnect all outputs before this signal update runs.
			try {
				voice.disconnect(analyser);
			} catch (error) {
				if (!(error instanceof DOMException && error.name === "InvalidAccessError")) throw error;
			}
		});
	});

	return () => {
		// First, so releasing the tap cannot restart the loop.
		disposed = true;
		syncLoop();
		effects.close();
	};
}

// The homepage renders this on the server, then mounts it when visible. Only the
// browser needs the element. Disconnecting it also stops animation and analysis.
if (typeof customElements !== "undefined") {
	customElements.define(
		"moq-cat",
		class extends HTMLElement {
			#dispose?: () => void;
			connectedCallback() {
				this.#dispose?.();
				const root = this.shadowRoot ?? this.attachShadow({ mode: "open" });
				const style = document.createElement("style");
				style.textContent = `${theme}:host { display: block } :host > svg { display: block; width: 100%; height: 100% }`;
				root.replaceChildren(style);
				this.#dispose = mountCat(root, { babble: this.hasAttribute("babble") });
			}
			disconnectedCallback() {
				this.#dispose?.();
				this.#dispose = undefined;
			}
		},
	);
}
