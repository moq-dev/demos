# [S] Visualize Voice AI buffer-ahead lead

## Goal

During a live Voice AI call in `voice/`, a visitor immediately sees MoQ's faster-than-real-time reply buffer filling seconds ahead of playback—and snapping to zero on barge-in—via a live buffer-ahead lead bar right below the cat.

## Plan

Decided 2026-12-27 (maintainer, `/quest-plan`):
- ✅ Add a live buffer-ahead lead bar while keeping Voice AI single-user, and track the simulated 3 s network-drop toggle separately in `/quest/m2/voice-network-freeze.md` behind upstream `@moq/watch` read-pause support ([moq-dev/moq#14709](https://github.com/moq-dev/moq/issues/14709)) so the demo never fakes a network freeze in UI state (rejected: faking a freeze by pausing UI updates while the network still delivers; multiplayer Voice AI rooms).

Implementation guidance:
- Keep the existing per-word packet underlines and legend in `voice/src/transcript.tsx`; they remain the detailed per-turn view.
- Add a focused buffer-ahead visualizer component mounted right beneath `<Cat />` in `voice/src/voice-demo.tsx`, driven from `CallLog` (`el.audio.out.timestamp` playhead vs `el.audio.out.buffered` ranges already wired into `voice/src/call.ts`):
  - Compute live buffered lead in seconds (end of the contiguous buffered range covering the playhead minus playhead, `0.0s` when idle or stalled) and display e.g. `+4.2s buffered ahead` on a horizontal progress/lead track scaled sensibly against the lookahead window.
  - Visibly drain as the cat speaks and snap cleanly to `0.0s` when `user-started-speaking` triggers `el.reset()`.
  - Keep it compact enough to read clearly in front-page embeds as well as on `moq.dev/voice`.
- Cover buffer-lead calculation (empty/idle, contiguous ranges, disjoint ranges, barge-in reset) with unit tests in `voice/src/`.

## Related

- [Standardize embeddable front-page demo surfaces](/quest/m1/front-page-embeds.md)
- [Add simulated 3s network drop test to Voice AI](/quest/m2/voice-network-freeze.md)
