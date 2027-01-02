# [S] Trim slow and flaky smokes and speed up heavy JS DOM tests

## Goal

Cut redundant test loops, hard-coded sleeps, and flaky browser smoke failures (which caused 6 of the last 10 `Check` failures on `main`) so fast per-demo smokes are genuinely fast and reliable enough to gate the merge queue without evicting innocent PRs.

## Plan

- **Trim `fleet/web/layout.ts` from 48.2s down to ≤12s:**
  - Keep all 12 distinct `(touch × compact × width)` layout geometries (`touch`: `320/390/700`, `mouse`: `390/700/1080`, each `full` and `compact`) so no overlap/clipping regression can slip through, while rotating the 3 agent kinds (`car`, `robot`, `drone`) across those 12 layouts (cutting 36 mounts to 12, 3× faster) and running the repeated interaction checks (`drive`, `radarVisible`, `layers`, `network-panel`, Safari MouseEvent touch assist) on a representative subset covering every interaction and kind instead of repeating all of them 18–36×.
  - Replace the ~8 seconds of hard-coded `waitForTimeout(200/350/400)` and `setTimeout(300)` sleeps in `inputs()` and `meters()` with a controlled clock (`@moq/clock` / Playwright fake clock advanced past the 1 Hz meter interval for the "closed popover must not meter" check) and explicit state/DOM readiness waits—do **not** use page-side `requestAnimationFrame` barriers inside `inputs()`, which counts `window.requestAnimationFrame` calls directly.
- **Diagnose and fix `sites-smoke` and `hang-smoke` CI flakes:**
  - Reproduce and fix the root cause of the `sites/smoke.ts` failure at step `"start"` (seen on `main` runs `53328680240` and `53247802507`, where `obs` showed blank/empty after subscribe updates under SwiftShader load).
  - Reproduce and fix the root cause of the `hang/app/test/smoke.ts` watch-token confinement / prejoin click timeout flake (seen on `main` runs `53211777984`, `53210264858`, and `53210112418`).
  - No retries, sleeps, or weakened assertions—fix the underlying race/synchronization bug and prove stability with repeated consecutive runs (e.g., 10× back-to-back under constrained CPU/JOBS).
- **Move misplaced pure unit tests out of `hang/app/test/media.browser.ts` and optimize nightly media wall time:**
  - Move the 3 pure unit tests at lines 20–56 of `hang/app/test/media.browser.ts` (`relayAddress` ANSI stripping, Chromium Linux socket path 107-byte limit, Wayland env drop) into `shared/test/` (where `relayAddress` and `chromiumEnvironment` live) so they run in ~5ms during `check-js` instead of inside the 63s Playwright browser file.
  - Check whether independent tests in `media.browser.ts` can run across 2–4 concurrent browser contexts/workers to cut nightly wall time without starving SwiftShader.
- **Speed up the two slowest JS unit suites (`hang/app` `.dom.test.` 14–16s and `fleet/web/src/element.isolated.test.ts` 8–11s):**
  - Profile `hang/app`'s 24 `.dom.test.` files (currently spawning 24 separate `--isolate` Bun+Happy DOM+SolidJS VMs) and `fleet/web/src/element.isolated.test.ts` (1,878 LOC, 47 tests).
  - Cut real-time waits, redundant Happy DOM / SolidJS / custom-element bootstrap overhead, or unnecessary per-file process isolation where tests reset DOM state cleanly (keeping `shared/invariants/hygiene.ts` happy and preserving full isolation for `mock.module` / global-state tests).
- **Verification:** Measure before/after timings for `just fleet-layout-smoke`, `just sites-smoke`, `just hang-smoke`, `hang/app` `.dom.test.`, and `fleet/web` tests; run 10 consecutive iterations of `sites-smoke` and `hang-smoke` with zero failures; run `just ci`.

## Related

- [Switch moq-dev/demos onto Kixel Quest's self-hosted merge queue](/quest/m2/ci-speed/kixel-quest-merge-queue.md) - requires flake-free smokes before gating the merge queue on them
