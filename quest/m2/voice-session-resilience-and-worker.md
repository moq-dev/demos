# [S] Harden VoiceSession error handling, Turnstile/Cat lifecycle, and /voice/token Worker

## Goal

Fix the silent transcript/barge-in death, `segment_id === undefined` drop, dial-error misclassification, negative `max_duration_secs` crash, Turnstile cache poisoning, idle 60 fps Cat RAF loop, and unhandled Turnstile upstream errors in `voice/`, and cover `VoiceSession` and `voice/worker/voice.ts` with deterministic `@moq/clock` (`Manual`) and failure-path tests.

## Plan

Settled decisions (2026-12-31, orchestrator `/quest-plan` bug hunt):
- ✅ Replace the continuous 60 fps `requestAnimationFrame` idle blink loop in `voice/src/cat.ts` with a scheduled blink timer (and gate `<moq-cat>` visibility using `whileLive()` in `voice/src/motion.ts` or delete `whileLive()` if unneeded) rather than waking at 60 Hz when idle (rejected: keeping a 60 Hz RAF loop on idle `<moq-voice full>` and `<moq-cat>` instances).
- ✅ Keep `voice/src/freeze.ts` and the publish rate cap untouched here, since those are tracked separately in `/quest/m2/voice-shrink-freeze-proxy.md` and `/quest/m2/voice-publish-rate-cap.md`.

Implementation guidance:
- **`VoiceSession` & `parseAgentStatus` (`voice/src/session.ts`, `voice/src/lib.ts`):**
  - In `session.ts:500-505`, only check/insert into `segments` when `data?.segment_id !== undefined` so AI turns without `segment_id` are never dropped after the first turn.
  - Guard both `TIMELINE_TRACK` and `RTVI_TRACK` `effect.spawn` loops (`session.ts:456-512`) with `try/catch`, validate parsed values are non-null objects before indexing (`value.seq` / `"push" in value`), and recover/surface fatal stream errors instead of leaking an unhandled rejection that silently breaks transcript, barge-in (`user-started-speaking`), and `session-ending`.
  - In `lib.ts:122-137`, normalize non-finite or `<= 0` `max_duration_secs` in `parseAgentStatus()` to `undefined` / `DEFAULT_MAX_DURATION_SECS` (keeping the rest of the valid status snapshot rather than returning `undefined` and marking a working agent with `max_duration_secs: 0` offline) so `Clock.Duration.secs(...)` cannot throw and `stage.ts:52` cannot display negative durations.
  - In `session.ts:285-303,352-356`, observe per-call `connection.error` inside `#dial()` so rejected JWTs / unreachable relays fail fast with an accurate error state instead of waiting 20 s (`PICKUP_TIMEOUT_MS`) and reporting `"no_pickup"`.
- **`<moq-voice>` & `<moq-cat>` (`voice/src/element.ts`, `voice/src/cat.ts`, `voice/src/motion.ts`):**
  - In `element.ts:38-78`, clear `turnstilePromise = undefined` and remove the `<script>` if `"load"` fires without defining `window.turnstile` (e.g. content blocker returning empty 200); race `loadTurnstile()` against `signal` in `verify()`; guard `api.remove(id)` against falsy/throwing widget IDs.
  - In `element.ts:96-114`, clean up `session.close()` and `container.remove()` if `mountStage(stage, session)` throws so neither `voice/status` on a borrowed connection nor the light-DOM `<div slot="challenge">` leaks.
  - In `cat.ts:223-234`, call `this.#dispose?.()` before overwriting `this.#dispose` in `connectedCallback()` (prevents listener/RAF leak on re-entry without disconnect), schedule idle blinks on a timer instead of a continuous 60 fps RAF loop (`cat.ts:103-177`), and either wire `whileLive()` (`motion.ts:13-41`) into `<moq-cat>` or delete the dead helper.
- **`/voice/token` Worker (`voice/worker/voice.ts`):**
  - Bound Turnstile `siteverify` fetch (`voice.ts:81-94`) with an explicit timeout (`AbortSignal.timeout` / `@moq/clock`), handle non-2xx, non-JSON, and network errors by returning structured JSON `502`/`503` with `Cache-Control: no-store`, trim/reject blank `challenge` strings (`voice.ts:79`), and add `Cache-Control: no-store` to the `405` response (`voice.ts:28`).
- **Mechanical proofs:**
  - Add deterministic `@moq/clock` (`Manual`) tests for `VoiceSession` covering `PICKUP_TIMEOUT_MS` (`announced` true vs false), per-call `connection.error` during dial, `RECONNECT_GRACE_MS` flicker vs drop, `time_up` vs `LIMIT_SLACK_SECS`, `status` backoff retry, token HTTP `403`/`429`/`503`/project-mismatch, `bot-output` without `segment_id`, malformed RTVI/timeline payloads, and `loadTurnstile()` blocked-script recovery.
  - Expand `voice/worker/voice.isolated.test.ts` and `voice.fuzz.isolated.test.ts` for Turnstile non-2xx/non-JSON/network/timeout failures, missing `CF-Connecting-IP`, blank challenges, and signing failures.

Verification when executing:
- Run `just ci` and `just voice-smoke`.

## Related

- [Shrink Voice freeze proxy onto @moq/net Broadcast.Producer.requests()](/quest/m2/voice-shrink-freeze-proxy.md) - upstream-gated `voice/src/freeze.ts` cleanup
- [Re-enable Voice AI 256 kbps caller publish rate cap](/quest/m2/voice-publish-rate-cap.md) - upstream-gated rate cap
