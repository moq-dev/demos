# [S] Adopt the upstream fix for reopened cameras delivering no frames

## Goal

Once published npm releases of `@moq/publish` (`>= 0.23.0` carrying [moq-dev/moq#14690](https://github.com/moq-dev/moq/pull/14690) and [moq-dev/moq#15125](https://github.com/moq-dev/moq/pull/15125)), `@moq/room` (`>= 0.23.0` depending on `@moq/publish >= 0.23.0` and exposing `camera.error` via [moq-dev/moq#13505](https://github.com/moq-dev/moq/pull/13505)), and `@moq/watch` (`> 0.22.1` carrying [moq-dev/moq#14460](https://github.com/moq-dev/moq/pull/14460)) ship, bump Hang's dependencies, delete the pre-160 Chromium GC test workaround, surface and assert camera/broadcast encoder errors in `hang/app/test/room.tsx` / `media.browser.ts` diagnostics, and prove camera on/off cycles, device switches, and repeated 4-CPU `just hang-test-media` runs pass with zero stale frames, zero open `VideoFrame`s, and zero encoder errors.

## Plan

Decided 2026-12-31 (maintainer, `/quest-run`):
- ✅ Land the media-test deflake before the upstream fix ships and keep [#120](https://github.com/moq-dev/demos/issues/120) open for this quest to close (rejected: holding it until `@moq/watch` with `moq-dev/moq#14460` is on npm).

Decided 2027-01-01 (orchestrator, `/quest-import`):
- ✅ Fold [#156](https://github.com/moq-dev/demos/issues/156) into this quest rather than opening a separate quest, adding a local Hang shim, closing `#156` as a duplicate of `#120`, or filing a premature upstream issue for device-switch signature `D` before adopting [moq-dev/moq#15125](https://github.com/moq-dev/moq/pull/15125). Surface `local.core.camera.error` / `broadcast.out.error` ([moq-dev/moq#13505](https://github.com/moq-dev/moq/pull/13505)) in `hang/app/test/room.tsx` on `0.23.0` and expand verification to repeated device switches without adding mocked WebCodecs microtask-sweep tests in `hang/app`.

Migrated from `moq-dev/hang.live/quest/m2/camera-reopen-no-frame-diagnosis.md` (updated for published `@moq/publish` in `moq-dev/demos`).

Proven root causes (do not re-diagnose):
- **Pre-160 Chromium capture starvation:** Chromium before 160 drops a `VideoFrame` without closing it when a camera track stops or its reader cancels while a frame is being delivered ([crbug 586747255](https://crbug.com/586747255)); once a few pile up, it withholds frames until GC while the track stays `live`. Chrome 160.0.8195.19 does not exhibit this. `@moq/publish` triggered it by stopping the track with a read outstanding; upstream fixed it on `main` in [moq-dev/moq#14690](https://github.com/moq-dev/moq/pull/14690) (closing [moq-dev/moq#14628](https://github.com/moq-dev/moq/issues/14628)), awaiting `0.23.0` (`0.22.2` only backported `#14991`).
- **`#156` failure signatures (`S`/`G`, `K`, `D`):** `hang/app/src/room/` delegates directly to `@moq/watch` and `@moq/room`/`@moq/publish` with no custom encoder or timestamp logic; all three failure signatures in [#156](https://github.com/moq-dev/demos/issues/156) trace to published `@moq/watch@0.22.1` and `@moq/publish@0.22.2` bugs already fixed on `moq-dev/moq` `main`:
  - `S`/`G` (stale remote picture after camera-off or WebGL context loss): fixed in [moq-dev/moq#14460](https://github.com/moq-dev/moq/pull/14460) (closing [moq-dev/moq#14448](https://github.com/moq-dev/moq/issues/14448)).
  - `K` (uncaught legacy `Producer.encode` keyframe error) and `D` (device-switch timeout where capture delivers frames while both renditions become `enabled: false` and `encoded` stops after non-monotonic `frame.timestamp <= lastOutput` triggers `#abort` and `#runCatalog` disables both renditions): fixed in [moq-dev/moq#15125](https://github.com/moq-dev/moq/pull/15125) (closing [moq-dev/moq#15085](https://github.com/moq-dev/moq/issues/15085)).

Implementation guidance:
1. Bump `@moq/publish` (`>= 0.23.0` carrying `#14690` and `#15125`), `@moq/room` (`>= 0.23.0` depending on `@moq/publish >= 0.23.0` and carrying `#13505`), and `@moq/watch` (`> 0.22.1` carrying `#14460`) in `hang/app/package.json` once published on npm, and verify `hang/app` and its `@moq/room` resolve the same `@moq/publish` (`>= 0.23.0`) in `bun.lock` (other workspaces may stay on `0.22`) so `@moq/room`'s `Local` camera uses it. Add no retry, timeout, or reload hack in Hang, and do not add a mocked WebCodecs microtask-sweep test in `hang/app` (upstream `moq-dev/moq` already tests `decoder.test.ts` and `encoder.test.ts` deterministically, and `drop-room-watch-shims.md` plans to delete `WatchBroadcast`'s wrapper player on `0.23.0`).
2. Delete the workaround from the browser tests: `collect()` and its calls in `hang/app/test/room.tsx`, and `--js-flags=--expose-gc` in `hang/app/test/media.browser.ts`. It collects garbage before each reopen, so it would hide a missing fix.
3. Surface `local.core.camera.error` / `broadcast.out.error` (exposed in `0.23.0` via [moq-dev/moq#13505](https://github.com/moq-dev/moq/pull/13505)) in `hang/app/test/room.tsx`'s `camera()` diagnostic snapshot and assert both are `undefined` in `hang/app/test/media.browser.ts` after camera cycles and device switches, so any `#abort` (even on a single rendition) fails the test with its exact error string. File a new upstream issue only if signature `D` still recurs post-`#15125`.
4. Verify 100 camera on/off cycles and 100 device switches (`devices[2] -> devices[0] -> devices[2]`) in `hang/app/test/room.html` with two peers on pre-160 Chromium, with zero `S`/`G`/`K`/`D` signatures, zero open `VideoFrame`s, and zero page or encoder errors.
5. Run `just hang-test-media` 10 times in a row on 4 CPUs with zero failures (zero `S`/`G`/`K`/`D` signatures, zero open `VideoFrame`s, and zero page/encoder errors). Before the bump, `room closes every video frame…` failed in 3 of 20 suite runs on 4 ARM64 CPUs: 8 of 9 recorded failures were the stale picture (`#14460`), and 1 was the publisher error in [moq-dev/moq#15085](https://github.com/moq-dev/moq/issues/15085) (fixed in [moq-dev/moq#15125](https://github.com/moq-dev/moq/pull/15125)).
6. Run `just ci`, then delete this quest.

## Waiting

- moq-dev/moq: `@moq/publish` `>= 0.23.0` carrying `moq-dev/moq#14690` (camera-read drain fix) and `moq-dev/moq#15125` (closing `moq-dev/moq#15085` for signatures `K` and `D`) is published on npm. Check: `npm view @moq/publish version` reports `>= 0.23.0` and the published package's changelog/source includes both `#14690` and `#15125`.
- moq-dev/moq: `@moq/room` `>= 0.23.0` depending on `@moq/publish >= 0.23.0` and exposing `camera.error` (`moq-dev/moq#13505`) is published on npm. Check: `npm view @moq/room version` reports `>= 0.23.0` and `npm view @moq/room dependencies.@moq/publish` matches `>= 0.23.0`.
- moq-dev/moq: `@moq/watch` carrying `moq-dev/moq#14460` is published on npm. Check: `npm view @moq/watch version` reports `> 0.22.1` and the published package's changelog/source includes that fix.

## Closes

- [#120](https://github.com/moq-dev/demos/issues/120)
- [#156](https://github.com/moq-dev/demos/issues/156)

## Related

- [moq-dev/hang.live#295](https://github.com/moq-dev/hang.live/issues/295) - original issue tracking reopened camera frames in archived hang.live repo
