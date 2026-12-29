# [XS] Cap external publishers' bitrate in hang.live

## Goal

The publish token `POST /room/:room/external` mints in `hang/app/worker/room.ts` carries a `@moq/auth` bitrate cap (`publish: { path, rate }`), so an external tool (OBS, FFmpeg, `moq` CLI) streaming into a hang is paced by the relay.

## Plan

Migrated from `moq-dev/hang.live/quest/m2/external-rate-cap.md`.

Verified 2026-12-28 (unblocked during `/quest-plan` audit): `moq-dev/moq#12717` merged 2026-12-20, all 23 live v1 `cdn.moq.dev` relays rolled to `moq` `02ae9747cc` on 2026-12-25 with `websocket::pace::Paced` (`Pacer::Gateway`) enforcing both `publish` and `subscribe` bitrate caps on WebSocket connections (and all 15 `live-v2` edges run `f857bfc932`), and published `@moq/auth` `0.22.1` already supports `publish: { path, rate }`.

Implementation guidance:
- In `hang/app/worker/room.ts` `external`, grant `{ path: [path], rate }` instead of `[path]`, with `rate` around 10 Mbps (room for OBS at 1080p60), update the stale WebSocket-refusal comment at `hang/app/worker/room.ts:62`, and assert the cap in `hang/app/worker/room.test.ts`.
- Validate against `cdn.moq.dev` over both QUIC and WebSocket (UDP blocked) using `moq` CLI / OBS.
- Consider capping participants' join tokens the same way once verified, since capping external tokens alone leaves guest browser tokens uncapped.
