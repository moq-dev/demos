# [XS] Cap external publishers' bitrate in hang.live

## Goal

The publish token `POST /room/:room/external` mints in `hang/app/worker/room.ts` carries a `@moq/auth` bitrate cap (`publish: { path, rate }`), so an external tool (OBS, FFmpeg, `moq` CLI) streaming into a hang is paced by the relay.

## Plan

Migrated from `moq-dev/hang.live/quest/m2/external-rate-cap.md`.

Re-parked 2026-12-29 (maintainer, `/quest-plan` audit of PR #37, PR #49, and draft [PR #52](https://github.com/moq-dev/demos/pull/52)):
- ✅ Move back to `## Waiting` on [moq-dev/moq.pro#7971](https://github.com/moq-dev/moq.pro/issues/7971). Although local `moq-relay` 0.22.7 accepts `publish: { path, rate }` JWTs and paces ~10 Mbps over both QUIC and WebSocket, the previous live relay rejected capped publish JWTs with `unauthorized` on both transports (while accepting identical uncapped tokens for the same room/key). Draft [PR #52](https://github.com/moq-dev/demos/pull/52) already implements and locally verifies the Hang worker change and waits only on live relay support.

Decided 2026-12-30 (orchestrator, `/quest-run`):
- ✅ Keep parked on [moq-dev/moq.pro#7971](https://github.com/moq-dev/moq.pro/issues/7971) (still open) and fold the `cdn.kixel.ai` QUIC/WebSocket capped-publisher disconnect check into the `moq-dev/moq.pro` wait and Plan validation steps instead of a redundant `Maintainer:` wait (rejected: keeping a duplicate `Maintainer:` wait that cannot be verified until `#7971` lands on `cdn.kixel.ai`).

Implementation guidance:
- In `hang/app/worker/room.ts` `external`, grant `{ path: [path], rate }` instead of `[path]`, with `rate` around 10 Mbps (room for OBS at 1080p60), update the stale WebSocket-refusal comment at `hang/app/worker/room.ts:62`, and assert the cap in `hang/app/worker/room.test.ts` (implemented in draft [PR #52](https://github.com/moq-dev/demos/pull/52)).
- Validate against `cdn.kixel.ai` over both QUIC and WebSocket (UDP blocked) using `moq` CLI / OBS once [moq-dev/moq.pro#7971](https://github.com/moq-dev/moq.pro/issues/7971) is fixed, confirming a 14 Mbps source delivers ~10 Mbps without the capped Hang publisher disconnect seen on the previous relay.
- Consider capping participants' join tokens the same way once verified, since capping external tokens alone leaves guest browser tokens uncapped.

Parked: parked/m2/hang/external-rate-cap @ 5fd585a04a1eddc38580dd9e36d987b08581aefc (https://github.com/moq-dev/demos/pull/52)

## Waiting

- moq-dev/moq.pro: [moq-dev/moq.pro#7971](https://github.com/moq-dev/moq.pro/issues/7971) is resolved and live `cdn.kixel.ai` accepts `publish: { path, rate }` JWTs over both QUIC/WebTransport and WebSocket without returning `unauthorized` or disconnecting the capped Hang publisher. Check: issue #7971 is closed and a 14 Mbps test source using the 10 Mbps external token delivers ~10 Mbps without disconnecting on `cdn.kixel.ai` over both QUIC/WebTransport and WebSocket.

## Related

- [Re-enable Voice AI 256 kbps caller publish rate cap](/quest/m2/voice-publish-rate-cap.md) - waiting on the same capped-publish verification
