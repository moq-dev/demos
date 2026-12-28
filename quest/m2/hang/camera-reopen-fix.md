# [S] Adopt the upstream fix for reopened cameras delivering no frames

## Goal

Turning the camera off and on in `hang.live` reliably restores the picture on the browsers upstream supports: bump `@moq/publish` to the published npm version fixing [moq-dev/moq#14628](https://github.com/moq-dev/moq/issues/14628) (covering pre-160 Chromium if upstream ships a workaround, or verifying on pinned Chromium 160+ and dropping this quest if upstream closes the issue as Chrome-160-fixed) and prove it with repeated on/off cycles.

## Plan

Migrated from `moq-dev/hang.live/quest/m2/camera-reopen-no-frame-diagnosis.md` (updated for published `@moq/publish` in `moq-dev/demos`).

Proven root cause (do not re-diagnose):
- Chromium before 160 drops a `VideoFrame` without closing it when a camera track stops or its reader cancels while a frame is being delivered ([crbug 586747255](https://crbug.com/586747255)); once a few pile up, it withholds frames until GC while the track stays `live`. Chrome 160.0.8195.19 does not exhibit this.
- `@moq/publish` triggers it by stopping the track with a read outstanding; `hang/app/src/` is not involved.

Implementation guidance:
1. Bump `@moq/publish` in `hang/app/package.json` once published (or record relying on Chromium 160 if upstream declines a workaround). Add no retry, timeout, or reload hack in Hang.
2. Verify 100 camera on/off cycles in `hang/app/test/room.html` with two peers (on pre-160 Chromium if proving the upstream workaround, or pinned Chromium 160+ if upstream closes as Chrome-fixed).
3. Run `just ci`, then delete this quest.

## Waiting

- moq-dev/moq: [moq-dev/moq#14628](https://github.com/moq-dev/moq/issues/14628) is closed and any `@moq/publish` fix is published to npm (or upstream decides to rely on Chromium 160). Check: `gh issue view 14628 --repo moq-dev/moq`.

## Related

- [moq-dev/hang.live#295](https://github.com/moq-dev/hang.live/issues/295) - original issue tracking reopened camera frames in archived hang.live repo
