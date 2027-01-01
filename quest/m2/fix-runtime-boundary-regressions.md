# [S] Bound ViewerFollower finished tasks, fix Boy audio stall re-anchor, and close Voice on clean RTVI end

## Goal

Fix the three verified runtime correctness and DoS regressions introduced by [#147](https://github.com/moq-dev/demos/pull/147), [#151](https://github.com/moq-dev/demos/pull/151)/[#167](https://github.com/moq-dev/demos/pull/167), and [#153](https://github.com/moq-dev/demos/pull/153) across `shared/rs`, `boy/`, and `voice/`.

## Plan

Decided 2027-01-01 (maintainer, `/quest-plan` 35h audit):
- ✅ Fix all three verified runtime bugs in one focused `[S]` quest alongside separate quests for idle-rAF/touch and CI/release hardening (rejected: dropping any of these runtime regressions).

Implementation guidance:
- **Bound `ViewerFollower` `finished` watchers & fix fairness (`shared/rs/src/viewer.rs`):**
  - Currently `max_viewers` only bounds `readers.len()`, leaving `finished` (`viewer.rs:62-86`) as an unbounded `HashMap<Path, Reader>` holding live spawned tasks and `origin.follow()` subscriptions when peers announce paths whose control tracks close/idle. Cap total active + finished watchers under `max_viewers` (evicting oldest finished watchers or bounding `finished` strictly so task/subscription count is O(`max_viewers`)).
  - Replace lexicographical `BTreeSet::pop_first()` in `waiting` (`viewer.rs:116`) with FIFO arrival ordering (`VecDeque` + membership set) so lexicographically early paths cannot starve others under churn.
  - Ensure `old.stop(&handler, reason)` cannot stall the announcement loop indefinitely under backpressure.
  - Prove the `finished` task cap and FIFO fairness with deterministic tests in `shared/rs/tests/follower.rs`.
- **Fix Boy audio stall off-by-one & missing `discontinuity()` (`boy/rs/src/playback.rs`, `boy/rs/src/main.rs`) + Boy web `#runStatus` retry (`boy/web/src/game.ts`):**
  - In `boy/rs/src/playback.rs:34-52`, `Frames::tick()` compares consecutive *scheduled* instants (`scheduled.duration_since(last) > period`), which detects stalls one frame late (as shown by `playback.rs:144-146`) after `elapsed` in `main.rs:221` has already jumped. Detect elapsed gaps on the overdue tick itself (comparing `clock::Instant::now()` / actual elapsed gap against `period`), so `skipped` fires on the overdue frame itself.
  - In `boy/rs/src/main.rs:212-214`, call `audio_encoder.discontinuity()` (handling errors with warn like `Track::Stop`) before `audio_encoder.reanchor()` on `Track::Playing if skipped`, matching `boy/rs/src/audio.rs:47-50`. Update `a_stall_reports_skipped_frames_once` to assert immediate detection on the overdue frame.
  - In `boy/web/src/game.ts:370-388`, add `try/catch` + exponential backoff retry to `#runStatus` (matching `voice/src/session.ts:183-216`) so a single transient rejection or malformed frame does not permanently kill status updates or emit an unhandled rejection.
- **Close Voice call on clean RTVI track end (`voice/src/session.ts:514-563`):**
  - When `transcript.json.z`'s `for await` exits cleanly without a `session-ending` message and without `effect.abort.aborted`, call `this.#finish("dropped")` and close `messages` in `finally` so a silently closed RTVI track never leaves the call stuck `"live"` with dead barge-in/transcripts.
  - Add a deterministic test proving clean RTVI stream EOF transitions the session to `"dropped"`.

Verification when executing:
- Run `just ci`, `just boy-smoke`, and `just voice-smoke`.
