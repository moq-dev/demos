# [S] Shrink moq.watch OBS recovery loops onto upstream @moq/watch and @moq/net primitives

## Goal

Replace the hand-rolled connection backoff (`waitOnline`), auth error classification, GPU canvas/renderer rebuild (`rebuild("renderer")`), and WebCodecs decoder teardown loops in `sites/watch/src/obs.ts` (~402 LoC) with published `@moq/watch` and `@moq/net` unattended recovery primitives once `moq-dev/moq#15021` (building on `#14880`) publishes, shrinking `obs.ts` to a thin URL-config and transparent-canvas entrypoint comparable to `sites/watch/src/main.ts`.

## Plan

Decided 2026-12-30 (maintainer, `/quest-plan` 24h audit):
- ✅ Keep PR #77's isolated `?obs=1` mode working while upstreaming unattended playback recovery in [moq-dev/moq#15021](https://github.com/moq-dev/moq/issues/15021), then delete the duplicate recovery loops in `sites/watch/src/obs.ts` once published (rejected: leaving 545 LoC of manual reconnect/GPU/decoder recovery permanently duplicated in a demo page).

Implementation guidance:
- Bump `@moq/watch` and `@moq/net` in `sites/package.json` once [moq-dev/moq#15021](https://github.com/moq-dev/moq/issues/15021) publishes on npm.
- Delete the manual `waitOnline`, `retry`, `rebuild("renderer" | "decoder")`, and session-error classification shims in `sites/watch/src/obs.ts` and `sites/watch/src/obs-runtime.ts` in favor of `@moq/watch` `Player` unattended recovery and `@moq/net` `Connection` online-aware reconnect.
- Preserve every OBS Browser Source contract: `?obs=1` transparent background until first frame, `#jwt=` fragment-only auth (failing closed on `?jwt=`), try-token renewal before expiry, and zero UI chrome. Do not preserve `obs.ts:301`'s 30–60 Hz direct subscription to `current.renderer.out.timestamp` (derive a 1-bit `hasFrame` boolean signal and guard DOM writes so visibility flips once per session instead of 3,600×/min).
- Recover from a silent start too. In two Check runs on 2027-01-01 ([53163754838](https://github.com/moq-dev/demos/actions/runs/53163754838), [53210112418](https://github.com/moq-dev/demos/actions/runs/53210112418)) the OBS page connected, received the catalog and subscribed to both tracks, but drew no frame for 30 s. Its canvas stayed hidden and no error was reported, so none of today's recovery paths ran, and a stuck OBS source would stay blank. The cause is unknown: 160 fresh page loads and four full smokes did not reproduce it. Confirm that upstream recovery covers subscribed video that never paints, or add it there, and test it with a fake player that stays live without a timestamp.
- Verify with `bun run --cwd sites test`, `just ci`, and `just sites-smoke`.

## Waiting

- moq-dev/moq: Published npm releases of `@moq/watch` (`>= 0.23.0`) and `@moq/net` (`>= 0.23.0`) ship the unattended playback recovery and startup reconnect primitives tracked in `moq-dev/moq`'s `quest/0.23.x/watch-unattended-recovery.md` and `quest/0.23.x/reconnect-retry-from-startup.md` (imported from closed [moq-dev/moq#15021](https://github.com/moq-dev/moq/issues/15021) via [moq-dev/moq#15037](https://github.com/moq-dev/moq/pull/15037), building on [moq-dev/moq#14880](https://github.com/moq-dev/moq/issues/14880)). Check: `npm view @moq/watch version` and `npm view @moq/net version` report `>= 0.23.0` and their published `.d.ts` declarations expose unattended renderer/decoder recovery and startup/online-aware reconnect options.
