# [S] Delete Voice AI ReplyForwarder proxy once @moq/net exposes receive throttle or track interceptor

## Goal

Remove the 399-line `ReplyForwarder` in-browser broadcast mirror and hand-rolled JSON Merge Patch catalog parser (`voice/src/freeze.ts`) plus `subscribeWhenReady` polling in `voice/src/session.ts` once upstream publishes the `@moq/net` primitive requested in `moq-dev/moq#15020`, restoring direct call-connection playback in `VoiceSession` while preserving the 3-second simulated network drop demo control.

## Plan

Decided 2026-12-30 (maintainer, `/quest-plan` 24h audit):
- ✅ Keep PR #81 working for now, track the clean `@moq/net` primitive upstream in [moq-dev/moq#15020](https://github.com/moq-dev/moq/issues/15020) (following up on closed `#14709`), and delete `voice/src/freeze.ts` once published (rejected: reverting PR #81 immediately; leaving a 400-line broadcast proxy permanently in the live call path).

Context:
- [PR #81](https://github.com/moq-dev/demos/pull/81) routed every live Voice AI call through `voice/src/freeze.ts` (399 LoC + 780 LoC of tests) solely to pause incoming media for 3 seconds, duplicating catalog merge-patch parsing and track discovery because `@moq/net` currently lacks a connection receive throttle or pass-through `Broadcast.Consumer` track wrapper.

Implementation guidance:
- Bump `@moq/net` (and sibling `@moq/*` packages) in `voice/package.json` once [moq-dev/moq#15020](https://github.com/moq-dev/moq/issues/15020) publishes to npm.
- Replace `ReplyForwarder` in `voice/src/session.ts` with direct playback from the call connection gated by the published `@moq/net` receive throttle or thin track interceptor during `freeze(durationMs)`.
- Delete `voice/src/freeze.ts` (or reduce it to a tiny countdown controller) and delete `subscribeWhenReady` in `voice/src/session.ts`.
- Keep deterministic `@moq/clock` (`Manual`) coverage for the 3 s freeze countdown, buffered-audio drain, barge-in reset, and uninterrupted transcript/timeline control tracks, and run `just ci` + `just voice-smoke`.

## Waiting

- moq-dev/moq: [moq-dev/moq#15020](https://github.com/moq-dev/moq/issues/15020) is resolved and published on npm in `@moq/net`, exposing a connection receive throttle or pass-through `Broadcast.Consumer` track interceptor. Check: `gh issue view 15020 --repo moq-dev/moq` reports `CLOSED` and published `@moq/net` declarations expose the throttle/interceptor API.
