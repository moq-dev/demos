# [S] Add simulated 3s network drop test to Voice AI

## Goal

During a live Voice AI call in `voice/`, once the reply buffer holds at least 3 seconds ahead of the playhead (or the rest of the reply is already buffered), an evaluator can click a **"Freeze network 3s"** button that pauses forwarding incoming media tracks into `VoiceSession`'s local `Watch.Player` for 3 seconds while the cat continues speaking smoothly from the local MoQ buffer—without breaking non-`moq-lite-07` sessions, stalling `catalog.json`/control tracks, leaking groups on error/abort, or tripping `RECONNECT_GRACE_MS`.

## Plan

Decided 2026-12-27 (maintainer, `/quest-plan`):
- ✅ Split out from the shipped Voice AI buffer-ahead lead meter (`CallLog.bufferLead` in `voice/src/call.ts`) rather than faking a drop in UI state.

Decided 2026-12-28 (maintainer, `/quest-plan` interview, after upstream closed [moq-dev/moq#14709](https://github.com/moq-dev/moq/issues/14709) as `NOT_PLANNED` / out of layer for `@moq/watch`):
- ✅ Use a demo-local `Moq.Broadcast.Consumer` → `Moq.Broadcast.Producer` forwarding pump with published `@moq/net` and `@moq/watch`. Pass it to `VoiceSession` through `replyOrigin` to pause incoming media while the real player drains its buffer.

Decided 2026-12-29 (maintainer, `/quest-plan` audit after reverting [PR #64](https://github.com/moq-dev/demos/pull/64)):
- ✅ Re-open this quest behind [`revert-voice-network-freeze.md`](/quest/m2/revert-voice-network-freeze.md) with explicit resilience, cleanup, clock, and real-relay verification requirements so the live playback path is never degraded (rejected: patching PR #64 in place while `main` stays broken; dropping the freeze control).

Implementation guidance:
- **Resilient forwarding pump (`voice/src/freeze.ts`), wired via `replyOrigin`:**
  - Wire the forwarder through `VoiceSession`'s `replyOrigin` seam (so `voice/src/embed.isolated.test.ts` and headless callers stay decoupled and can test both direct and forwarded origins cleanly).
  - Do **not** assume `remote.tracks()` always succeeds: in `@moq/net@0.22.3`, `remote.tracks()` rejects on `moq-lite-06` and `moq-transport` and omits on-demand tracks. Either drive mirrored track discovery from `catalog.json` + the fixed control tracks (`transcript.json.z`, `voice.json`) or handle `remote.tracks()` rejection cleanly with a catalog-driven fallback so calls never stall until `PICKUP_TIMEOUT_MS`.
  - Preserve each mirrored track's `Info` (`maxAge`, `timescale`, `priority`, `compression`, `refresh`) when creating local tracks so `maxAge` never collapses to `0` (live-edge-only).
  - **Pause only media tracks during a freeze:** never pause `"catalog.json"`, `"transcript.json.z"`, or `"voice.json"`. Forward catalog updates and RTVI/timeline messages uninterrupted while media groups wait.
  - **Fail-safe group & track lifecycle:**
    - On any error inside `#forwardTrack` after `output` was created, call `output.abort(...)` (or close cleanly) and always close `group` in `finally`—never swallow a read error leaving a half-open `output` group that stalls `Watch.Player`'s ordered reader forever.
    - When `scope.abort.aborted` or `close()` wakes a paused track, unwind through `finally` so both `group` and any open `output` are closed cleanly.
    - Clean up `producers` entries on track `"removed"` / `"finished"` (removing/closing the local track as appropriate so a re-added track of the same name is never silently dropped), and reset `replyFinished` to `false` whenever the remote broadcast reconnects or starts a new reply media track.
  - **Deterministic clock & UI efficiency:**
    - Drive the 3 s freeze countdown and auto-resume with `@moq/clock` (`Effect.timer` / `Effect.interval` / `Clock.now`) instead of raw `setInterval` + `performance.now()`.
    - In `voice/src/stage.ts`, update only the freeze button's disabled/label state on the 100 ms buffer-lead tick (or derive it cleanly) instead of re-running the full `controls()` handler on every 100 ms tick.
    - Enable **"Freeze network 3s"** only while the agent is speaking and `bufferLead >= 3.0s` (or the current reply track has finished into the buffer with `bufferLead > 0`), show a live `3s -> 1s` countdown while frozen, and resume immediately at `0s`, on barge-in (`user-started-speaking`), on `stop()`, or on unmount/teardown.
- **Verification & tests (`voice/src/freeze.test.ts` + real local `moq-relay` check):**
  - Keep imports at top of file and use `@moq/clock/test` `Manual` (zero `setTimeout` timing races).
  - Cover: `freezeEnabled` gate; `Info` retention (`maxAge`/`timescale`/`priority`); media tracks pausing while `catalog.json`, `transcript.json.z`, and `voice.json` keep flowing; `VoiceSession.freeze()` countdown + automatic resume at 0 s; immediate resume on barge-in (`user-started-speaking`) and `stop()`/`close()`; track re-add and group read-error recovery without stalling subsequent groups; non-`lite-07` / failed `tracks()` fallback; and `<moq-voice>` button visibility/enablement/countdown.
  - Exercise the forwarder against a real local `moq-relay` (available in `nix develop`) in addition to offline unit tests, and run `just ci`.

## Required

- [Revert PR #64 simulated network freeze from Voice AI](/quest/m2/revert-voice-network-freeze.md) - restores a clean `voice/` baseline before re-implementing the forwarder
