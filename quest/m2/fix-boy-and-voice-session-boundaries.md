# [S] Fix Boy and Voice clean-EOF status recovery, Voice hangup/token bounds, and Boy audio error handling

## Goal

Fix the session-boundary bugs surfaced in Boy and Voice AI after PRs `#177` and `#197`—recovering from clean status-track EOF while broadcasts remain active, bounding Voice's `/voice/token` mint fetch and `segments` set, fixing Voice's WAN `session-ending` flush race against synchronous `connection.close()`, and fixing Boy's stall discontinuity, 60 Hz audio error log flood, and disconnected button state.

## Plan

Implementation guidance:
- **Clean status-track EOF recovery (`boy/web/src/game.ts:378-383`, `voice/src/session.ts:195`):**
  - In `boy/web/src/game.ts:378-383`: when `consumer.latest()` returns `undefined` (clean track end) while `broadcast.out.active` is still truthy and `!effect.abort.aborted`, clear stale `status`/`controlMs` and back off + retry instead of permanently exiting the status loop. Add a regression test in `boy/web/src/game.isolated.test.ts`.
  - In `voice/src/session.ts:195`: when `next` is `undefined` while the status broadcast remains active, clear `#agent` and retry with backoff instead of permanently exiting the status loop. Add a regression test in `voice/src/freeze-control.isolated.test.ts` (or a sibling Voice session test).
- **Voice `/voice/token` timeout, `segments` bound, and WAN hangup race (`voice/src/session.ts:251-258, 290, 372, 398-406, 419, 484-487`):**
  - Compose `timeoutSignal(Duration.secs(10), { signal: call.abort })` on `/voice/token` `fetch()` so a stalled Worker/TCP connection never leaves the UI stuck in `"minting"` indefinitely.
  - Bound `segments` (`Set<unknown>`) in `voice/src/session.ts:419, 484-487` (evicting retired/settled segments alongside [`voice-transcript-cat-and-mic-hot-path.md`](/quest/m2/voice-transcript-cat-and-mic-hot-path.md)'s bounded call history).
  - Resolve `voice/src/session.ts:398-406`'s synchronous `producer.append("session-ending"); producer.finish(); producer.close()` → `broadcast.close()` → `connection.close()` WAN race: transition the UI immediately to idle, and either give `RTVI_TRACK` finish a brief bounded flush window before `connection.close()` (without blocking a new call start) or verify and document broadcast withdrawal as the authoritative WAN hangup signal under packet loss.
- **Boy audio stall/error & disconnected input state (`boy/rs/src/main.rs:197, 235-238`, `boy/web/src/game.ts:300-305`):**
  - Emit `discontinuity()` when `audio_encoder.reanchor()` runs on `Track::Playing && skipped` (`boy/rs/src/main.rs:197`, matching `boy/rs/src/audio.rs:48-51`), and stop the audio track on terminal encode failure instead of logging errors at 60 Hz forever (`main.rs:235-238`, matching `boy/rs/src/video.rs:172-176`).
  - Gate `sendCommand` on `this.active.peek()` and clear `heldButtons`/`localButtons` when disconnected (`boy/web/src/game.ts:300-305`).

Verification when executing:
- Run `just ci`, `just check-pack-consumer`, `just boy-smoke`, and `just voice-smoke`.

## Related

- [Fix MoQ Boy A/V clock drift at the source sample rate and frame period](/quest/m2/boy-fix-av-clock-drift.md) - sibling `boy/rs/src/audio.rs` / `main.rs` quest
- [Make Voice AI transcript O(1), eliminate dead Cat FFT work, and stop double getUserMedia](/quest/m2/voice-transcript-cat-and-mic-hot-path.md) - sibling `voice/src/session.ts` quest
