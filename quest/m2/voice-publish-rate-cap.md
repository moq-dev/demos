# [XS] Re-enable Voice AI 256 kbps caller publish rate cap

## Goal

Restore the 256,000 bit/s caller publish rate cap (`publish: { path: [Voice.caller(id)], rate: 256_000 }`) in `voice/worker/voice.ts` and its unit tests, and verify live Voice AI calls authorize and stream cleanly over both QUIC/WebTransport and WebSocket against `cdn.moq.dev`.

## Plan

Decided 2026-12-29 (maintainer, `/quest-plan` audit):
- ✅ Track [issue #65](https://github.com/moq-dev/demos/issues/65) as a dedicated waiting `[XS]` quest alongside [`quest/m2/hang/external-rate-cap.md`](/quest/m2/hang/external-rate-cap.md) until live `cdn.moq.dev` accepts rate-capped publish JWTs ([moq-dev/moq.pro#7971](https://github.com/moq-dev/moq.pro/issues/7971)).

Context:
- [PR #49](https://github.com/moq-dev/demos/pull/49) removed the 256 kbps caller publish cap from `voice/worker/voice.ts` because live `cdn.moq.dev` currently rejects `publish: { path, rate }` grants with `unauthorized` on both QUIC and WebSocket (documented in [PR #52](https://github.com/moq-dev/demos/pull/52) and filed upstream in [moq-dev/moq.pro#7971](https://github.com/moq-dev/moq.pro/issues/7971)).

Implementation guidance:
- In `voice/worker/voice.ts`, mint caller publish claims with `{ path: [Voice.caller(id)], rate: 256_000 }` (using the documented constant) and assert the cap in `voice/worker/voice.test.ts`.
- Verify a live Voice AI call against `cdn.moq.dev` over both WebTransport and WebSocket once [moq-dev/moq.pro#7971](https://github.com/moq-dev/moq.pro/issues/7971) is resolved, then run `just ci`.

## Waiting

- moq-dev/moq.pro: [moq-dev/moq.pro#7971](https://github.com/moq-dev/moq.pro/issues/7971) is resolved and live `cdn.moq.dev` accepts rate-capped publish JWTs (`publish: { path, rate }`) over both QUIC/WebTransport and WebSocket without returning `unauthorized`. Check: issue #7971 is closed and a 256 kbps capped publish token connects and sends media on `cdn.moq.dev` over both transports.

## Closes

- [#65](https://github.com/moq-dev/demos/issues/65)

## Related

- [Cap external publishers' bitrate in hang.live](/quest/m2/hang/external-rate-cap.md) - blocked on the same `cdn.moq.dev` capped-publish authorization bug
