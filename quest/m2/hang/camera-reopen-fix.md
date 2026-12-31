# [S] Adopt the upstream fix for reopened cameras delivering no frames

## Goal

Turning the camera off and on in `hang.live` reliably restores the picture on supported browsers including pre-160 Chromium: bump `@moq/publish` to the published npm version carrying the camera-read drain fix from [moq-dev/moq#14690](https://github.com/moq-dev/moq/pull/14690) (closing [moq-dev/moq#14628](https://github.com/moq-dev/moq/issues/14628)) and prove it with repeated on/off cycles.

## Plan

Migrated from `moq-dev/hang.live/quest/m2/camera-reopen-no-frame-diagnosis.md` (updated for published `@moq/publish` in `moq-dev/demos`).

Proven root cause (do not re-diagnose):
- Chromium before 160 drops a `VideoFrame` without closing it when a camera track stops or its reader cancels while a frame is being delivered ([crbug 586747255](https://crbug.com/586747255)); once a few pile up, it withholds frames until GC while the track stays `live`. Chrome 160.0.8195.19 does not exhibit this.
- `@moq/publish` triggered it by stopping the track with a read outstanding; `hang/app/src/` is not involved. Upstream fixed it on `main` in [moq-dev/moq#14690](https://github.com/moq-dev/moq/pull/14690) (`fix(publish): drain camera reads before stopping native capture`), which is not yet published (`0.22.2` only backported `#14991`; `#14690` ships in `0.23.0`).

Implementation guidance:
1. Bump `@moq/publish` in `hang/app/package.json` once a version carrying the camera-read drain fix (`>= 0.23.0`) publishes on npm. Add no retry, timeout, or reload hack in Hang.
2. Delete the workaround from the browser tests: `collect()` and its calls in `hang/app/test/room.tsx`, and `--js-flags=--expose-gc` in `hang/app/test/media.browser.ts`. It collects garbage before each reopen, so it would hide a missing fix.
3. Verify 100 camera on/off cycles in `hang/app/test/room.html` with two peers on pre-160 Chromium.
4. Run `just ci`, then delete this quest.

## Waiting

- moq-dev/moq: `@moq/publish` `>= 0.23.0` carrying the camera-read drain fix (`moq-dev/moq#14690`, not included in `0.22.2`) is published on npm. Check: `npm view @moq/publish version` reports `>= 0.23.0` and the published package's changelog/source includes the camera-read drain fix before stopping native capture.

## Related

- [moq-dev/hang.live#295](https://github.com/moq-dev/hang.live/issues/295) - original issue tracking reopened camera frames in archived hang.live repo
