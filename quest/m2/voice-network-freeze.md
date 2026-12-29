# [XS] Add simulated 3s network drop test to Voice AI

## Goal

During a live Voice AI call in `voice/`, once the reply buffer holds at least 3 seconds ahead of the playhead (or the rest of the reply is already buffered), an evaluator can click a **"Freeze network 3s"** button that pauses forwarding incoming remote broadcast groups/frames into `VoiceSession`'s local `Watch.Player` for 3 seconds while the cat continues speaking smoothly from the local MoQ buffer without dropping the call or tripping `RECONNECT_GRACE_MS`.

## Plan

Decided 2026-12-27 (maintainer, `/quest-plan`):
- ✅ Split out from the shipped Voice AI buffer-ahead lead meter (`CallLog.bufferLead` in `voice/src/call.ts`) rather than faking a drop in UI state.

Decided 2026-12-28 (maintainer, `/quest-plan` interview, after upstream closed [moq-dev/moq#14709](https://github.com/moq-dev/moq/issues/14709) as `NOT_PLANNED` / out of layer for `@moq/watch`):
- ✅ Unblock via a demo-local `Moq.Broadcast.Consumer` → `Moq.Broadcast.Producer` forwarding pump on published `@moq/net` + `@moq/watch` `Watch.Player` after [`voice-rewrite.md`](/quest/m2/voice-rewrite.md) lands (rejected: dropping the 3s network freeze button; implementing throwaway `Watch.Player` wiring in `voice-demo.tsx` before `voice-rewrite.md` deletes it). Why: published `@moq/net` `0.22.3` (`Moq.Origin.Producer`, `Moq.Broadcast.Producer`) and `@moq/watch` `0.22.1` (`Watch.Player`'s `origin` input) already support pausing forwarded media with zero private `@moq/*` shims, and landing after `voice-rewrite.md` plugs straight into `VoiceSession`'s direct `Watch.Player` cleanly.

Implementation guidance:
- Add a focused forwarding pump helper (e.g., `voice/src/freeze.ts`) wired into `VoiceSession` (`voice/src/session.ts`): subscribe to the remote agent broadcast on the real `Moq.Connection.origin`, mirror its catalog and active media tracks into a local `Moq.Origin.Producer` / `Moq.Broadcast.Producer` using only published `@moq/net` APIs (creating each local track from the remote track's `Info` so `maxAge`, `timescale`, and `priority` are preserved rather than defaulting `maxAge` to `0` live-edge-only), and feed that local `Origin.Reader` to `Watch.Player`.
- Expose a `freeze(durationMs = 3000)` control on `VoiceSession` that pauses forwarding new incoming groups/frames from the remote broadcast into the local producer for 3 seconds while leaving the connection alive and letting `Watch.Player` drain already-buffered audio smoothly without tripping `RECONNECT_GRACE_MS` or closing the decoder.
- Enable the **"Freeze network 3s"** button in `<moq-voice>` only while the agent is speaking and the measured buffered lead is `>= 3.0s` (or the current reply track has finished into the buffer), so clicking it right as a sentence starts never causes an artificial silence that contradicts the demo.
- Show a 3 s countdown while incoming forwarding is paused, resume forwarding automatically at 0 s (or immediately on barge-in / Stop / unmount), clean up all timers and pump tasks on teardown, and add unit tests covering the `>= 3.0s` enable gate, track `Info` retention (`maxAge`/`timescale`/`priority`), paused forwarding and clean resume delivering the groups held during the pause without track teardown, and timer/barge-in cleanup.

## Required

- [Rewrite @moq/demo-voice with headless VoiceSession and framework-free DOM element](/quest/m2/voice-rewrite.md) - introduces direct `Watch.Player` (accepting an `Origin.Reader`) inside `VoiceSession` and removes the hidden `<moq-watch>` DOM element
