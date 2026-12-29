# [XS] Revert PR #64 simulated network freeze from Voice AI

## Goal

Revert [PR #64](https://github.com/moq-dev/demos/pull/64) (`8115421`, `voice/src/freeze.ts` and its wiring in `voice/src/session.ts`, `voice/src/call.ts`, `voice/src/stage.ts`, and `voice/src/freeze.test.ts`) cleanly so `main` is immediately safe for `moq.dev` to bump its `demos` submodule ([moq-dev/moq.dev#447](https://github.com/moq-dev/moq.dev/issues/447)) without putting a broken `ReplyForwarder` on every live Voice AI call.

## Plan

Decided 2026-12-29 (maintainer, `/quest-plan` audit of 2026-12-28/29 PRs):
- ✅ Revert [PR #64](https://github.com/moq-dev/demos/pull/64) first and re-implement the simulated 3s freeze cleanly in [`voice-network-freeze.md`](/quest/m2/voice-network-freeze.md) (rejected: keeping `#64` broken on `main` while fixing in place; dropping the simulated 3s freeze feature). Why: `ReplyForwarder` is unconditionally active in `VoiceSession.#dial` and breaks non-`moq-lite-07` sessions (`remote.tracks()` throws with no fallback, hanging calls until the 20 s `no_pickup` timeout), pauses `catalog.json` during freeze, leaves half-open `output` groups stalling `Watch.Player` on read errors, and leaks open groups on abort while paused. Reverting unblocks `moq.dev` immediately and gives the rework a clean base.

Implementation guidance:
- Revert the code changes from [PR #64](https://github.com/moq-dev/demos/pull/64) (`8115421`) in `voice/src/freeze.ts`, `voice/src/freeze.test.ts`, `voice/src/session.ts`, `voice/src/call.ts`, and `voice/src/stage.ts` (do **not** revert quest files).
- Verify `just ci` passes and confirm `VoiceSession` plays directly from `connection.origin` (or caller-supplied `replyOrigin`) again.
- Record `quest pr caused-by 64` in the PR description.

## Related

- [Add simulated 3s network drop test to Voice AI](/quest/m2/voice-network-freeze.md) - re-implements the feature cleanly on top of this revert
- [moq-dev/moq.dev#447](https://github.com/moq-dev/moq.dev/issues/447) - downstream `moq.dev` submodule update unblocked by this revert
