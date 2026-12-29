# [S] Drop workspace wrangler bloat and scope bun test isolation to DOM and mock tests

## Goal

Shrink `node_modules` by ~205 MB (~37% of the current 547 MB install) across every worktree and CI run by removing deploy-only `wrangler` from workspace `devDependencies`, and cut `just check-js` CPU/RAM overhead by restricting `bun test --isolate` and Happy-DOM/Solid-compiler preloads to tests that actually mutate DOM globals, render JSX, or call `mock.module`.

## Plan

Decided 2026-12-28 (from read-only resource/concurrency audit):
- ✅ Move deploy-only `wrangler` out of workspace `devDependencies` (providing a pinned Wrangler only at deploy time) and split pure unit tests from DOM/JSX/mock tests instead of running all 81 test files under `--isolate` (rejected: keeping `@cloudflare/workerd` 142 MB, `@img/sharp-libvips` 17 MB, `miniflare` 12 MB, `@esbuild` 10 MB, and duplicate `zod@4.6.6` 8.1 MB in every agent worktree and CI check run; weakening isolation on DOM or `mock.module` tests).

Implementation guidance:
- **Remove `wrangler` from workspace `devDependencies` (`hang/app/package.json:48`, `sites/package.json:29`, `bun.lock`):**
  - Delete `"wrangler"` from `hang/app/package.json` and `sites/package.json` and refresh `bun.lock` (`wrangler` is never used by `check`, `test`, or `build`; `hang/app/dev/room-tokens.ts` reads `wrangler.jsonc` directly with `Bun.JSONC.parse`).
  - Provide pinned Wrangler solely for deploy recipes (`justfile:176,209,228-229`: `boy-deploy`, `hang-deploy`, `sites-deploy`) and `.github/workflows/deploy.yml`—either via Nix (`pkgs.wrangler` in `devShells.web` when [`slim-nix-shell-and-ci-workflows.md`](/quest/m2/slim-nix-shell-and-ci-workflows.md) lands) or a single pinned `bunx wrangler@<exact-version>` helper in `justfile` (which also fixes `boy-deploy`, currently calling `bun wrangler deploy` without declaring `wrangler` in `boy/web/package.json`).
  - Verify `node_modules` drops by ~200 MB (`workerd`, `miniflare`, `sharp`, `esbuild`, and duplicate `zod@4.6.6` all disappear from `bun.lock`).
- **Scope `bun test --isolate` and Happy-DOM preloads to DOM/JSX/mock tests:**
  - Audit and separate pure unit tests from DOM/JSX/`mock.module` tests:
    - In `hang/app/package.json:10-13`, `test:app` currently runs `bun test --isolate --conditions=browser --preload ./test/setup.ts` across all 40 test files in `hang/app/src/`, even though 21 of 40 files never touch DOM globals or `mock.module` (19 touch DOM, 1 uses `mock.module`). Run pure logic tests in a shared Bun worker without `--isolate` or `--preload ./test/setup.ts`, and keep `--isolate --conditions=browser --preload ./test/setup.ts` only for the DOM/JSX/mock tests (e.g., by convention such as `*.dom.test.ts` / `*.test.tsx` or explicit script targets).
    - Apply the same split across `shared/ui`, `boy/web`, `carla/web`, `world/web`, `pointcloud/web`, and `voice` (currently 41 test files all running under `--isolate`, though only 6 import `@moq-demos/ui/test-dom` and 4 use `mock.module`).
  - Prove zero cross-test state leakage by running the non-isolated suites repeatedly and in randomized order (`bun test --randomize` or multiple back-to-back runs), keeping `--isolate` on any file that mutates globals or module mocks.
- **Validation:**
  - Record before/after `node_modules` size, `bun.lock` package count, and `just check-js` wall-clock time in PR `## Validation`, and verify `just ci` and deploy command resolution (`wrangler --version` via the pinned deploy path) succeed.

## Related

- [Rewrite @moq/demo-voice with headless VoiceSession and framework-free DOM element](/quest/m2/voice-rewrite.md) - removes another ~20+ MB of duplicate `solid-js@1.x` + `@babel/*` from `node_modules`
- [Remove Playwright Chromium from default nix develop and slim and cache GitHub Actions](/quest/m2/slim-nix-shell-and-ci-workflows.md) - shares the deploy-time `wrangler` invocation path in `deploy.yml` / `devShells.web`
- [Parallelize just ci checks and builds and avoid redundant pre-push reruns](/quest/m2/parallel-ci-and-smart-pre-push.md) - compounds with faster per-package test execution
