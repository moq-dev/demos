# [S] Adopt upstream @moq/watch player state and quality in the Inspect MoQ HUD

## Goal

Drive Hang's remote-tile **Inspect MoQ** telemetry and playback-error/autoplay states from `@moq/watch`'s canonical `player.out.quality` (`verdict`, `evidence`, rates, delay, counters) and `player.out.state` (`audioBlocked`, buffering, codec/decoder failures) once upstream publishes them, removing duplicate viewer health polling and rate math while keeping Hang's Tailwind tile overlay, `NetworkDebug`, and local publisher health grading in `hang/app/`.

## Plan

Migrated from `moq-dev/hang.live/quest/m2/adopt-moq-ui-health-hud.md` (updated for published `@moq/watch` npm packages in `moq-dev/demos`).

Decided 2026-12-24 / superseded 2026-12-25 (maintainer, [moq-dev/moq#13844](https://github.com/moq-dev/moq/issues/13844)):
- ✅ Fold viewer health `verdict` and `evidence` into `@moq/watch` `player.out.quality` (alongside `player.out.state`) and keep Hang's Tailwind tile HUD and publisher health grading in `hang/app/` rather than moving Tailwind UI into private `@moq/ui` (rejected: leaving 915 LoC of generic viewer health math in Hang; moving Tailwind overlays into `@moq/ui`).

Implementation guidance:
- `moq-dev/moq#13844` landed on upstream `main` via [moq-dev/moq#14814](https://github.com/moq-dev/moq/pull/14814) (a breaking `0.23` change; published `@moq/watch` is still `0.22.1`).
- Bump `@moq/watch` (and sibling `@moq/*` packages) in `hang/app/package.json` to the published npm `0.23+` version containing `player.out.state` and `player.out.quality`.
- Wire `connection` into `Watch.Player` (`hang/app/src/room/watch.ts` if running before [`drop-room-watch-shims.md`](/quest/m2/hang/drop-room-watch-shims.md), or through `@moq/room`'s `Room`/`Member` `connection` input once `drop-room-watch-shims.md` lands), replace Hang's viewer health poller (`hang/app/src/room/health.ts` viewer branch) and manual bitrate/FPS/stall rate polling in `hang/app/src/room/debug.ts` with `player.out.quality`, and drive remote-tile buffering/error/autoplay-blocked UI from `player.out.state`.
- Keep Hang's Tailwind tile overlay positioning (`Broadcast.overlay()`), local publisher grading (`Health.publisher`), and `NetworkDebug`.

## Waiting

- moq-dev/moq: `@moq/watch` `>= 0.23.0` is published on npm exposing `player.out.state` and `player.out.quality` with viewer `verdict` and `evidence` (merged on `main`, not yet in published `0.22.1`). Check: `npm view @moq/watch version` reports `>= 0.23.0` and its `player.d.ts` exposes `out.state` and `out.quality`.

## Required

- [Adopt the upstream fix for reopened cameras delivering no frames](/quest/m2/hang/camera-reopen-fix.md) - lands Hang's `@moq/*` `0.23.0` dependency bump and CI flake fix first so both quests do not race on `hang/app/package.json` and `bun.lock`
