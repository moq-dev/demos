# [XS] Add simulated 3s network drop test to Voice AI

## Goal

During a live Voice AI call in `voice/`, once the reply buffer holds at least 3 seconds ahead of the playhead (or the rest of the reply is already buffered), an evaluator can click a **"Freeze network 3s"** button that pauses incoming `@moq/watch` reads for 3 seconds while the cat continues speaking smoothly from the local MoQ buffer without dropping the call or tripping `RECONNECT_GRACE_MS`.

## Plan

Decided 2026-12-27 (maintainer, `/quest-plan`):
- ✅ Split out from the shipped Voice AI buffer-ahead lead meter (`CallLog.bufferLead` in `voice/src/call.ts`) because `@moq/watch` 0.22.1 has no public API to pause incoming reads while buffered audio continues playing, and `AGENTS.md` forbids local `@moq/*` shims or faking a drop in UI state.

Implementation guidance:
- Bump `@moq/watch` to the published npm version exposing the read-pause API from [moq-dev/moq#14709](https://github.com/moq-dev/moq/issues/14709).
- Enable **"Freeze network 3s"** only while the agent is speaking and the measured buffered lead is `>= 3.0s` (or the current reply track has finished into the buffer), so clicking it right as a sentence starts never causes an artificial silence that contradicts the demo.
- Show a 3 s countdown while incoming reads are paused, resume reads automatically at 0 s (or immediately on barge-in / Stop / unmount), and add unit tests covering the `>= 3.0s` enable gate and timer cleanup.

## Waiting

- moq-dev/moq: [moq-dev/moq#14709](https://github.com/moq-dev/moq/issues/14709) lands and is published in `@moq/watch` on npm with a public API to pause incoming reads while already-buffered audio plays out. Check: `gh issue view 14709 --repo moq-dev/moq` and verify the published `@moq/watch` declarations.

## Related

- [Rewrite @moq/demo-voice with headless VoiceSession and framework-free DOM element](/quest/m2/voice-rewrite.md) - if landed first, wire the 3s read-pause button directly into `VoiceSession` and the plain-DOM `<moq-voice>` stage
