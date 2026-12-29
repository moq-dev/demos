# [S] Add simulated 3s network drop test to Voice AI

## Goal

During a live Voice AI call in `voice/`, once the reply buffer holds at least 3 seconds ahead of the playhead (or the rest of the reply is already buffered), an evaluator can click a **"Freeze network 3s"** button that pauses forwarding incoming media tracks into `VoiceSession`'s local `Watch.Player` for 3 seconds while the cat continues speaking smoothly from the local MoQ buffer—without breaking non-`moq-lite-07` sessions, dropping on-demand tracks, stalling `catalog.json`/control tracks, leaking or wedging groups on error/abort, or tripping `RECONNECT_GRACE_MS`.

## Plan

Decided 2026-12-27 (maintainer, `/quest-plan`):
- ✅ Split out from the shipped Voice AI buffer-ahead lead meter (`CallLog.bufferLead` in `voice/src/call.ts`) rather than faking a drop in UI state.

Decided 2026-12-28 (maintainer, `/quest-plan` interview, after upstream closed [moq-dev/moq#14709](https://github.com/moq-dev/moq/issues/14709) as `NOT_PLANNED` / out of layer for `@moq/watch`):
- ✅ Use a demo-local `Moq.Broadcast.Consumer` → `Moq.Broadcast.Producer` forwarding pump with published `@moq/net` and `@moq/watch`. Pass it to `VoiceSession` through `replyOrigin` to pause incoming media while the real player drains its buffer.

Decided 2026-12-29 (maintainer, `/quest-plan` audit; confirmed after [PR #72](https://github.com/moq-dev/demos/pull/72) completed the revert of [PR #64](https://github.com/moq-dev/demos/pull/64)):
- ✅ Keep this quest behind [`revert-voice-network-freeze.md`](/quest/m2/revert-voice-network-freeze.md) (already implemented in PR #72) so `main` stays safe for [moq-dev/moq.dev#447](https://github.com/moq-dev/moq.dev/issues/447) right away and this rework builds from a clean baseline with explicit resilience, cleanup, clock, and real-relay verification requirements.

Implementation guidance:
- **Resilient forwarding pump (`voice/src/freeze.ts`), wired via `replyOrigin`:**
  - Wire the forwarder through `VoiceSession`'s `replyOrigin` seam (so `voice/src/embed.isolated.test.ts` and headless callers stay decoupled and can test both direct and forwarded origins cleanly).
  - **Discover tracks from `catalog.json` + fixed control tracks regardless of `remote.tracks()`:** in `@moq/net@0.22.3`, `remote.tracks()` both rejects on `moq-lite-06` / `moq-transport` and omits on-demand tracks even when `moq-lite-07` listing succeeds. Always mirror `"catalog.json"`, `"transcript.json.z"`, `"voice.json"`, and the active media tracks named by `catalog.json` (in addition to—never gated behind—any `remote.tracks()` listing or fallback) so calls never hang until `PICKUP_TIMEOUT_MS` and never miss an on-demand track.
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
  - Cover: `freezeEnabled` gate; `Info` retention (`maxAge`/`timescale`/`priority`); media tracks pausing while `catalog.json`, `transcript.json.z`, and `voice.json` keep flowing; `VoiceSession.freeze()` countdown + automatic resume at 0 s; immediate resume on barge-in (`user-started-speaking`) and `stop()`/`close()`; track re-add and group read-error recovery without stalling subsequent groups; non-`lite-07` / failed `tracks()` and on-demand track mirroring; and `<moq-voice>` button visibility/enablement/countdown.
  - Exercise the forwarder against a real local `moq-relay` (available in `nix develop`) in addition to offline unit tests, and run `just ci`.

## Required

- [Revert PR #64 simulated network freeze from Voice AI](/quest/m2/revert-voice-network-freeze.md) - restores a clean `voice/` baseline (implemented in PR #72) before re-implementing the forwarder

## Related

- [moq-dev/moq.dev#447](https://github.com/moq-dev/moq.dev/issues/447) - downstream `moq.dev` submodule update (safe to bump once PR #72 reverts `#64`, and will pick up the fixed freeze control once this quest lands)
