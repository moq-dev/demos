# [S] Visualize Voice AI buffer-ahead lead and simulated network drop

## Goal

During a live Voice AI call in `voice/`, a visitor immediately sees MoQ's faster-than-real-time reply buffer filling seconds ahead of playback—and snapping to zero on barge-in—via a live buffer-ahead lead bar right below the cat, and can click a **"Freeze network 3s"** button to pause incoming reads for 3 seconds while hearing the cat keep speaking uninterrupted from the MoQ buffer.

## Plan

Decided 2026-12-27 (maintainer, `/quest-plan`):
- ✅ Add a live buffer-ahead lead bar plus a client-side **"Freeze network 3s"** button while keeping Voice AI single-user (rejected: live buffer bar without a network-freeze test; multiplayer Voice AI rooms, which are awkward for anonymous solo evaluators).

Implementation guidance:
- Keep the existing per-word packet underlines and legend in `voice/src/transcript.tsx`; they remain the detailed per-turn view.
- Add a focused buffer-ahead visualizer component mounted right beneath `<Cat />` in `voice/src/voice-demo.tsx`, driven from `CallLog` (`el.audio.out.timestamp` playhead vs `el.audio.out.buffered` ranges already wired into `voice/src/call.ts`):
  - Show current buffered lead in seconds (e.g. `+4.2s buffered ahead`) on a horizontal progress/lead track scaled sensibly up to the lookahead window, visibly draining as the cat speaks and snapping cleanly to `0.0s` when `user-started-speaking` triggers `el.reset()`.
  - Keep it compact enough to read clearly in front-page embeds as well as on `moq.dev/voice`.
- Add a client-side **"Freeze network 3s"** toggle (enabled only while the agent is speaking with buffered audio > 0) that temporarily pauses/holds incoming reply playback updates or transport reads for 3 seconds (clearly indicating the simulated drop countdown while the local MoQ audio buffer keeps playing cleanly, without dropping the call or tripping `RECONNECT_GRACE_MS`), proving why faster-than-real-time delivery beats WebRTC on flaky mobile/wireless links.
- Cover buffer-lead calculation (including barge-in reset and disjoint ranges) and the freeze timer/cleanup state machine with unit tests in `voice/src/`.

## Related

- [Standardize embeddable front-page demo surfaces](/quest/m1/front-page-embeds.md)
