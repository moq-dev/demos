# [S] Bound ViewerFollower finished tasks, fix Boy audio stall re-anchor, and close Voice on clean RTVI end

## Goal

Fix the three verified runtime correctness and DoS regressions introduced by [#147](https://github.com/moq-dev/demos/pull/147), [#151](https://github.com/moq-dev/demos/pull/151)/[#167](https://github.com/moq-dev/demos/pull/167), and [#153](https://github.com/moq-dev/demos/pull/153) across `shared/rs`, `boy/`, and `voice/`.

## Plan

Decided 2027-01-01 (maintainer, `/quest-plan` 35h audit):
- ✅ Fix all three verified runtime bugs in one focused `[S]` quest alongside separate quests for idle-rAF/touch and CI/release hardening (rejected: dropping any of these runtime regressions).

Implementation guidance:
- **Watch `ViewerFollower` `finished` paths without unbounded tasks & fix fairness (`shared/rs/src/viewer.rs`):**
  - Currently `max_viewers` only bounds `readers.len()`, leaving `finished` (`viewer.rs:62-86`) as an unbounded `HashMap<Path, Reader>` spawning one Tokio task per finished path. Do **not** evict `finished` watchers (a takeover beneath a continuous announcement is visible only to that path's follow handle, and eviction would lock out returning viewers and violate `shared/rs/tests/follower.rs:190-195`). Instead, watch finished paths without a spawned task per path—for example multiplexing their follow futures inside a single `FuturesUnordered` / shared task driven by the follower loop—while preserving continuous-announcement takeover semantics.
  - Replace lexicographical `BTreeSet::pop_first()` in `waiting` (`viewer.rs:116`) with FIFO arrival ordering (`VecDeque` + membership set) so lexicographically early paths cannot starve others under churn.
  - Ensure `old.stop(&handler, reason)` cannot stall the announcement loop indefinitely under backpressure.
  - Prove zero per-finished-path spawned tasks, continuous-announcement takeover preservation, and FIFO fairness with deterministic tests in `shared/rs/tests/follower.rs`.
- **Fix Boy audio stall off-by-one (`boy/rs/src/playback.rs`) + Boy web `#runStatus` retry (`boy/web/src/game.ts`):**
  - In `boy/rs/src/playback.rs:34-52`, `Frames::tick()` compares consecutive *scheduled* instants (`scheduled.duration_since(last) > period`), which detects stalls one frame late (as shown by `playback.rs:144-146`) after `elapsed` in `main.rs:221` has already jumped. Report `skipped` on the overdue tick itself only when it actually missed a later scheduled tick (i.e. `clock::Instant::now().saturating_duration_since(scheduled) >= period`, not `> period` against the prior tick, so ordinary sub-period timer jitter does not trigger spurious re-anchors). Keep `reanchor()` as-is (in `moq-audio 0.22.11`, `reanchor()` already emits a marker before the next packet without needing an extra `discontinuity()` call). Keep the existing 1.5-period `"late, with nothing skipped yet"` assertion and update the stall assertion in `a_stall_reports_skipped_frames_once` to prove immediate detection on the overdue frame.
  - In `boy/web/src/game.ts:370-388`, add `try/catch` + exponential backoff retry to `#runStatus` (matching `voice/src/session.ts:183-216`) so a single transient rejection or malformed frame does not permanently kill status updates or emit an unhandled rejection.
- **Close Voice call cleanly on RTVI track end (`voice/src/session.ts:514-563`):**
  - When `transcript.json.z`'s `for await` exits cleanly without a `session-ending` message and without `effect.abort.aborted`, call the existing `hangup()` helper (`voice/src/session.ts:460-463`, which already distinguishes `"time up"` from `"dropped"`) and close `messages` in `finally` so a silently closed RTVI track never leaves the call stuck `"live"` with dead barge-in/transcripts.
  - Add a deterministic test proving clean RTVI stream EOF exits `"live"` via `hangup()`.

Verification when executing:
- Run `just ci`, `just boy-smoke`, and `just voice-smoke`.
