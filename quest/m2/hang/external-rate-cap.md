# [XS] Cap external publishers' bitrate in hang.live

## Goal

The publish token `POST /room/:room/external` mints in `hang/app/worker/room.ts` carries a `@moq/auth` bitrate cap (`publish: { path, rate }`), so an external tool (OBS, FFmpeg, `moq` CLI) streaming into a hang is paced by the relay.

## Plan

Migrated from `moq-dev/hang.live/quest/m2/external-rate-cap.md`.

Implementation guidance:
- In `hang/app/worker/room.ts` `external`, grant `{ path: [path], rate }` instead of `[path]`, with `rate` around 10 Mbps (room for OBS at 1080p60), and assert the cap in `hang/app/worker/room.test.ts`.
- Validate against `cdn.moq.dev` over both QUIC and WebSocket (UDP blocked) using `moq` CLI / OBS.
- Consider capping participants' join tokens the same way once verified, since capping external tokens alone leaves guest browser tokens uncapped.

## Waiting

- moq-dev/moq: `cdn.moq.dev` runs a relay accepting capped grants over both QUIC and WebSocket ([moq-dev/moq#12717](https://github.com/moq-dev/moq/pull/12717) lifts the WebSocket refusal in `moq-relay` 0.22.0). Check: `cdn.moq.dev` admits a publisher whose token carries `publish: { path, rate }` over each transport.
