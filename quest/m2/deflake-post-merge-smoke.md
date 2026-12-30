# [S] Deflake post-merge smoke CI by isolating hang-media from concurrent Chromium load

## Goal

Make the post-merge browser + relay smoke suite in `.github/workflows/check.yml` reliably green on `ubuntu-latest` without weakening any assertion or disabling `hang-media`: eliminate the CPU starvation that caused `hang-media` to time out on 2 of the first 3 `main` runs after PR #96.

## Plan

Decided 2026-12-30 (maintainer, `/quest-plan` 24h audit):
- ✅ Isolate/split `hang-media` from concurrent Chromium + Rust encoder load in post-merge `check.yml` (rejected: moving `hang-media` off push-to-main into a scheduled-only check).

Context & culprit:
- [PR #96](https://github.com/moq-dev/demos/pull/96) added a single `smoke` job to `.github/workflows/check.yml` running `JOBS=2 just smoke`, overlapping `hang-media` (14 multi-peer SwiftShader WebGL2 + video codec tests in `hang/app/test/media.browser.ts`) with 7 other headless Chromium + Rust producer smokes on a 4-vCPU `ubuntu-latest` runner.
- On the first 3 `main` runs, `Check` failed twice in `hang-media`: run `52643709528` (5 failures: 30 s drag timeout, screen-share label timeout) and run `52644449966` (1 failure: `frames-bob: 'no answer within 3 s'`), before passing on run `52645943819`.

Implementation guidance:
- Split `.github/workflows/check.yml` so `hang-media` runs in its own dedicated parallel job (`smoke-hang-media`, running `just hang-test-media` with all 4 runner vCPUs to itself and no Rust producer build), while the `smoke` job runs the remaining 7 lighter smokes (`world`, `stage`, `hang`, `voice`, `pointcloud`, `boy`, `sites`) at `JOBS=2` (or add a `just smoke-fast` / split recipe while keeping `just smoke` running all 8 locally).
- Audit `justfile`'s `_smoke-all` so local `just smoke` with low `JOBS` (e.g. `JOBS <= 2`) also avoids starving `hang-media` alongside software-encoded video smokes.
- Keep every frame-leak, timeout, drag, and screen-share assertion intact in `hang/app/test/media.browser.ts` (do not mask leaks with bloated timeouts or skipped tests).
- Verify locally with repeated `just hang-test-media` and `just smoke` runs plus `just ci`.

## Related

- [Restore CI alert workflow permissions for ci-alert.yml v0.39.35](/quest/m2/fix-ci-alert-permissions.md) - restores failure alerts on `Check` runs
