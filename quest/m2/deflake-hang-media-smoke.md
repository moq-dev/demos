# [S] Deflake smoke-hang-media and skip full CI on doc-only pushes

## Goal

Eliminate the intermittent timeouts in `smoke-hang-media` on `main` (6 of 14 runs failed after PR `#105` across four distinct tests in `hang/app/test/media.browser.ts`) so post-merge `Check` and `Alert` signal stays trustworthy, and gate `.github/workflows/check.yml` so pushes touching only `quest/**` or `**/*.md` run only a lightweight `quest check` job instead of full Nix, Cargo, and Chromium smoke jobs.

Non-goals: weakening code/workflow test coverage, adding blind retries around failing browser tests, or changing `hang.live` production runtime behavior unless a real decoder/renderer stall is uncovered.

## Plan

Decided 2026-12-30 (maintainer, `/quest-plan` 24h audit):
- ✅ Reopen `smoke-hang-media` deflake (`Closes #120`) and skip full `check` / `smoke` / `smoke-hang-media` jobs on doc-only (`quest/**`, `**/*.md`) pushes in `.github/workflows/check.yml` (rejected: leaving full CI on every doc push; dropping both CI fixes).

Context:
- [PR #105](https://github.com/moq-dev/demos/pull/105) split `just hang-test-media` into a dedicated `smoke-hang-media` job on `ubuntu-latest` and closed the prior deflake quest. Since `#105`, `check` and `smoke` (`just smoke-fast`, all 7 other browser/relay suites) are 14/14 green (100%), while `smoke-hang-media` failed 6/14 runs (43%): `#105`, `#119`, `#118`, `#116`, `#122`, and `#125`.
- All six failures were `TimeoutError` (`10_000ms` or `15_000ms`) across four different tests (`room tiles draw each peer through WebGL and again after a lost context` ×3, `room closes every video frame as cameras, peers, and the GL context come and go` ×1, `viewers label a screen share with its owner's name` ×1, `a tile says when its video froze or failed, and a retry plays it again` ×1).
- Run `52850901735` logs show both peers running in one shared Chromium GPU process under software SwiftShader while publishing 1280×720 HD+SD simulcast (`video/hd: true`, `video/sd: true`) against `10_000ms`/`15_000ms` wait timeouts on a 4-vCPU hosted runner.
- Seven of 18 PRs merged in the last 24h touched only `quest/` or `README.md`, each running all three Nix/Cargo/Chromium jobs and triggering false-positive `#120` alerts when `smoke-hang-media` flaked.

Implementation guidance:
- **Root-cause and fix `hang/app/test/media.browser.ts` (`hang/app/test/room.tsx`):**
  - Reproduce under CPU-constrained headless Chromium (`--use-angle=swiftshader`) and inspect whether the timeouts come from dual-peer 720p HD+SD software encode/decode starving SwiftShader in a single shared browser process, or from a real decode/upload stall in `hang/app/src/room/`.
  - Fix the real cause: e.g., if SwiftShader + dual-peer 720p simulcast saturates a 4-vCPU runner, reduce unnecessary test-harness encode load (without weakening the WebGL draw, context-loss, frame-leak, freeze/retry, or screen-share assertions) or isolate/reset heavy browser contexts cleanly; if a real `hang/app` stall is found, fix it directly with a targeted regression check.
  - Prove stability before marking ready: run `just hang-test-media` at least 10 consecutive times cleanly (under constrained CPU if testing on a high-core host) with zero timeouts.
- **Gate `.github/workflows/check.yml` for doc-only pushes:**
  - Keep `Check` running on `push` to `main` so `alert.yml` and status reporting stay coherent, using a lightweight path-detection job (mirroring `.githooks/pre-push`'s `docs_only` rule, plus `fleet/sim/ASSETS.md` which `fleet/sim/tests/contract_test.py` parses under `just ci`: treat package READMEs `shared/ui/README.md`, `(boy|fleet|stage)/web/README.md`, `voice/README.md`, and `fleet/sim/ASSETS.md` as code-affecting, with a safe fallback for initial/force pushes) so commits touching *only* `quest/**`, `docs/**`, or non-input `**/*.md` run only `quest check` and skip `check`, `smoke`, and `smoke-hang-media`.
  - Also add `fleet/sim/ASSETS.md` to `.githooks/pre-push`'s `docs_only` exclusion list and `.githooks/pre-push.test.sh` so the local hook and `check.yml` share the exact same Markdown-input boundary.
  - Any push touching code, tests, package READMEs, `fleet/sim/ASSETS.md`, Nix/Cargo/JS manifests, `justfile`, or `.github/workflows/**` must still run the full `check`, `smoke`, and `smoke-hang-media` matrix unchanged.
  - Validate with `actionlint .github/workflows/check.yml`, `.githooks/pre-push.test.sh`, and `just ci`.

## Closes

- [#120](https://github.com/moq-dev/demos/issues/120)
