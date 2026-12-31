# [S] Drop Hang @moq/room, @moq/watch, and @moq/net workaround shims

## Goal

Once published `@moq/room`, `@moq/watch`, and `@moq/net` packages ship the upstream APIs tracked in `moq-dev/moq#14880` and `moq-dev/moq#14881`, bump those dependencies in `hang/app/package.json` and delete Hang's double-instantiated `Watch.Player` wrapper (`member.player.close()` + `#follow(...)` signal proxies in `hang/app/src/room/watch.ts`), duplicate screen `Metadata.serve` (`hang/app/src/room/local.ts`), datagram route-upgrade `origin.request` workaround, and manual `Json.Window.Decoder` loop (`hang/app/src/room/metadata.ts`).

## Plan

Decided 2026-12-28 (maintainer, `/quest-plan` interview):
- ✅ Follow `hang/VISION.md` ("fix ugly glue upstream in `@moq/*` and delete Hang's copy"): file the missing `@moq/room`/`@moq/watch` (`moq-dev/moq#14880`) and `@moq/net` (`moq-dev/moq#14881`) capabilities upstream and delete Hang's ~300+ LoC of workaround glue once published.

Implementation guidance:
- **`hang/app/src/room/watch.ts` (195 LoC):**
  - Remove `member.player.close()` (`watch.ts:51`), the second headless `Watch.Player`, the duplicate `Metadata.consume` (`watch.ts:78`), and the `#follow(...)` computed-signal proxy matrix by driving `member.player` directly with upstream headless `visible`/`target` signals and `retry()`.
  - Wire `WatchBroadcast.#pan` (`watch.ts:38,129`, currently a dead signal never connected to Web Audio) into upstream `member.audio.pan` (passing `undefined` in Grid/Speaker mode so Web Audio bypasses the -3 dB equal-power panner, and the clamped spatial pan value in Spatial mode), and add a test asserting panning reaches `member.audio.pan` / the audio emitter rather than only checking `source.audio.pan.peek()`.
- **`hang/app/src/room/local.ts`:**
  - Remove the manual `Metadata.serve(this.core.screen.broadcast, ...)` (`local.ts:98`) once `@moq/room` `Local` serves screen-share user metadata directly.
- **`hang/app/src/room/metadata.ts` (646 LoC):**
  - Remove the `origin.request(active.path, { identity: active.identity })` datagram resubscribe workaround (`metadata.ts:426`) once `@moq/net` publishes the `DatagramFront` route-replacement fix ([moq-dev/moq#14549](https://github.com/moq-dev/moq/pull/14549), closing `#14881` as a duplicate of `#14468`; merged on `main` 2026-12-27, not yet in published `0.22.3`).
  - Replace the 65-line manual `Json.Window.Decoder` loop (`metadata.ts:594-646`) with `@moq/room` `Chat.Consumer`'s latest-only reader.
- Keep `hang/app/src/room/` on `@moq/clock` rather than wall-clock globals (`AGENTS.md`), update unit tests (`watch.test.ts`, `local.test.ts`, `metadata.test.ts`), and verify `just ci`.

## Waiting

- moq-dev/moq: [moq-dev/moq#14880](https://github.com/moq-dev/moq/issues/14880) lands and is published in `@moq/room` and `@moq/watch` on npm (`Player.retry()` / `Member.retry()`, `Room`/`Remote` default video/audio forwarding, screen `user` metadata, latest-only `Chat.Consumer`; `connection` forwarding and `Member` video options are already on `main` for `0.23.0`). Check: `gh issue view 14880 --repo moq-dev/moq` is closed and published npm declarations expose those APIs.
- moq-dev/moq: `@moq/net` `> 0.22.3` carrying the `DatagramFront` broadcast route-upgrade fix merged on `main` is published on npm. Check: `npm view @moq/net version` reports `> 0.22.3` and the published package's `DatagramFront` implementation/changelog includes route-replacement re-attachment.

## Related

- [Adopt upstream @moq/watch player state and quality in the Inspect MoQ HUD](/quest/m2/hang/adopt-moq-ui-health-hud.md) - companion upstream-gated cleanup for `room/debug.ts` and `room/health.ts`
