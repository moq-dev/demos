# [XS] Cap external publishers' bitrate in hang.live

## Goal

The publish token `POST /room/:room/external` mints in `hang/app/worker/room.ts` carries a `@moq/auth` bitrate cap (`publish: { path, rate }`), so an external tool (OBS, FFmpeg, `moq` CLI) streaming into a hang is paced by the relay.

## Plan

Migrated from `moq-dev/hang.live/quest/m2/external-rate-cap.md`.

Re-parked 2026-12-29 (maintainer, `/quest-plan` audit of PR #37, PR #49, and draft [PR #52](https://github.com/moq-dev/demos/pull/52)):
- ✅ Move back to `## Waiting` on [moq-dev/moq.pro#7971](https://github.com/moq-dev/moq.pro/issues/7971). Although local `moq-relay` 0.22.7 accepts `publish: { path, rate }` JWTs and paces ~10 Mbps over both QUIC and WebSocket, live `cdn.moq.dev` currently rejects capped publish JWTs with `unauthorized` on both transports (while accepting identical uncapped tokens for the same room/key). Draft [PR #52](https://github.com/moq-dev/demos/pull/52) already implements and locally verifies the Hang worker change and waits only on live `cdn.moq.dev` support.

Implementation guidance:
- In `hang/app/worker/room.ts` `external`, grant `{ path: [path], rate }` instead of `[path]`, with `rate` around 10 Mbps (room for OBS at 1080p60), update the stale WebSocket-refusal comment at `hang/app/worker/room.ts:62`, and assert the cap in `hang/app/worker/room.test.ts` (implemented in draft [PR #52](https://github.com/moq-dev/demos/pull/52)).
- Validate against `cdn.moq.dev` over both QUIC and WebSocket (UDP blocked) using `moq` CLI / OBS once [moq-dev/moq.pro#7971](https://github.com/moq-dev/moq.pro/issues/7971) is fixed.
- Consider capping participants' join tokens the same way once verified, since capping external tokens alone leaves guest browser tokens uncapped.

Parked: parked/m2/hang/external-rate-cap @ 5fd585a04a1eddc38580dd9e36d987b08581aefc (https://github.com/moq-dev/demos/pull/52)

## Waiting

- moq-dev/moq.pro: [moq-dev/moq.pro#7971](https://github.com/moq-dev/moq.pro/issues/7971) is resolved and live `cdn.moq.dev` accepts `publish: { path, rate }` JWTs over both QUIC/WebTransport and WebSocket without returning `unauthorized`. Check: issue #7971 is closed and a 14 Mbps test source using the 10 Mbps external token delivers ~10 Mbps on `cdn.moq.dev` over both transports.
- Maintainer: cdn.moq.dev: Investigate the live relay closing capped Hang publishers with unauthorized after connection on both QUIC and WebSocket. Keep this draft until a 14 Mbps test source using the external token delivers media at about 10 Mbps on both transports. Uncapped production ingest works and the local relay enforces both caps. Code is pushed, just ci and local Quest review passed.

## Related

- [Re-enable Voice AI 256 kbps caller publish rate cap](/quest/m2/voice-publish-rate-cap.md) - blocked on the same `cdn.moq.dev` capped-publish authorization bug
