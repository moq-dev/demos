# [M] Make Voice AI transcript O(1), eliminate dead Cat FFT work, and stop double getUserMedia

## Goal

Eliminate Voice AI's O(call-length) transcript and alignment recomputation, remove dead per-frame FFT/off-screen RAF work in `<moq-cat>`, bound `CallLog`/`Timeline` memory and O(R²) buffer calculations, and acquire the microphone once per call while preserving the pre-Turnstile permission refusal check.

## Plan

Decided 2027-01-01 (Orchestrator, `/quest-plan` root-causes & physics-limits):
- ✅ Compute `cat.ts` FFT/centroid on the existing `83 ms` (`MOUTH_MS`) mouth animation step—scaling `bright` and `usual` running averages (`cat.ts:193-199`) by elapsed time since the last mouth step (`dt_mouth`) rather than per-frame `dt` so adaptation speed is unchanged—and park RAF/blinks when silent or off-screen via `IntersectionObserver` (rejected: running 510 `pow()` calls at 60–120 Hz when mouth shapes only step every 83 ms; keeping `<moq-cat babble>` spinning off-screen).
- ✅ Keep the microphone permission check **before** the Turnstile bot check in `voice/src/session.ts` so a denied mic never consumes a Turnstile token, eliminating double `getUserMedia` open/close/reopen by opening a single `Publish.Source.Microphone` before Turnstile, waiting for its `out.state`, and handing that same instance to `#publish` (since `@moq/publish@0.22.2`'s `MicrophoneProps` accepts `{ enabled, device, constraints }`, not an external `MediaStream`; rejected: adding a local shim; moving mic acquisition after Turnstile; dropping `voice/worker/voice.ts` env parsing memoization as cold trivia).

Physical budget & baseline:
- **Transcript & alignment (`voice/src/stage.ts:183-197`, `transcript.ts:46-69, 108-159`, `call.ts:138-143, 375-426, 467-486`):** An unconditional `10 Hz` interval iterates every word from minute 0 (`~112,500` binary searches + `~225,000` allocs/s on a 5-min call) and writes `textContent`/`progress.value`/`aria-valuetext` even when unchanged; every interim STT update (~5–10 Hz) instantiates 3 fresh `new Line()`s, runs DOM-walking `list.contains(span)` across the entire call, and re-runs Unicode `NFKD` + regex `align()` on every word from call start. Target: **O(1) active words** overlapping `[playhead, bufferEnd]` or unacknowledged mic speech, **0 full-call re-alignments** on interim suffix edits, and **0 no-op DOM writes**.
- **Unbounded `CallLog`/`Timeline` (`voice/src/call.ts:87-92, 115-135, 154-166, 171-196, 276-278`):** `Timeline.#applied` stringifies and retains every `voice.json` record forever; `CallLog` uses O(N) `splice`, scans all `reply` frames linearly on barge-in `retire`, and allocates + runs O(R²) `calculateBufferLead` on every tick/update. Target: bounded `Timeline.#applied` (or producer epoch), per-track indexed `reply` frames for O(track) `retire`, and zero-alloc single-pass O(R) `calculateBufferLead`.
- **Cat lip-sync (`voice/src/cat.ts:48, 106-197`, `mouth.ts:24-34`):** Mouth shapes step every `83 ms` (on twos), yet `syncLoop()` runs `60–120 Hz` RAF for the entire call (including while AI is silent) and whenever `<moq-cat babble>` is mounted off-screen, running `510` `10 ** (spectrum[i] / 20)` calls per RAF (`30,600–61,200` `pow()`/s) and discarding 80–90% of results. Target: **0 Hz** off-screen or while AI audio is silent (`open < REST`), FFT/centroid evaluated only on due mouth steps using `Math.exp(v * (Math.LN10 / 20))`.
- **Double `getUserMedia` (`voice/src/session.ts:75-83, 212-215, 360`):** `probeMicrophone()` opens the mic and stops all tracks before Turnstile, then `Publish.Source.Microphone` opens it a second time (`100–500 ms` latency, dual Bluetooth HFP/A2DP switches, duplicate Firefox/Safari prompts). Target: **1 `getUserMedia` open per call** while still refusing denied mics before Turnstile.

Implementation guidance:
- Add a `firstUnsettled` cursor per `Line` in `voice/src/transcript.ts` (skipping tokens whose packets are terminal and behind playhead/retire); preserve existing `Line` instances and aligned prefix across interim suffix edits (popping only truncated tail tokens); gate DOM writes in `stage.ts` and `transcript.ts` on changed values.
- Bound `Timeline.#applied` below the window floor (or track producer epoch instead of `JSON.stringify`), index active `reply` frames by track for `retire`, and keep buffer ranges sorted on update so `calculateBufferLead` is single-pass O(R) with zero allocation.
- In `voice/src/cat.ts` / `mouth.ts`: add `IntersectionObserver` to suspend RAF and blink timers off-screen; run `getFloatFrequencyData`/`centroid` (with `Math.exp`) on the `83 ms` mouth step, updating `bright`/`usual` running averages (`cat.ts:193-199`) using elapsed time since the previous mouth step (`dt_mouth`) so mouth-shape adaptation matches the current time constant; park RAF when AI audio is stalled/silent and `open < REST`.
- In `voice/src/session.ts`: query `navigator.permissions.query({ name: "microphone" })` first (fail fast on `"denied"` before Turnstile), and replace `probeMicrophone()` with a single `Publish.Source.Microphone` opened pre-Turnstile (waiting for `out.state` and reusing that same `Microphone` instance inside `#publish`, closing it only on abort/failure).
- **Measurement & hillclimb gate:** Benchmark a synthetic 10-minute transcript (`1,500` words + `10 Hz` interim updates + barge-ins) and measure `<moq-cat>` RAF/CPU during speech, silence, and off-screen scroll before and after. Keep only measured gains; revert anything without a measurable win.

Verification when executing:
- Run `just ci`, `just check-pack-consumer`, and `just voice-smoke`.

## Related

- [Shrink Voice AI ReplyForwarder proxy via @moq/net Broadcast.Producer.requests()](/quest/m2/voice-shrink-freeze-proxy.md) - touches `voice/src/session.ts` (`#listen` / `subscribeWhenReady`)
- [Re-enable capped caller publish grants in Voice AI](/quest/m2/voice-publish-rate-cap.md) - touches `voice/worker/voice.ts`
