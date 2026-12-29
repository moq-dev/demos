# [M] Wire unified just smoke and post-merge Chromium/real-relay CI

## Goal

Add a parallel `just smoke` recipe and a dedicated post-merge `smoke` job in `.github/workflows/check.yml` (using `nix develop .#smoke`) while keeping `just ci` offline-fast—running the existing `world-smoke`, `stage-smoke`, `hang-smoke`, and `hang-test-media` suites plus minimal headless-Chromium + real-`moq-relay` smokes for `voice/`, `boy/`, `pointcloud/`, and `sites/`.

## Plan

Decided 2026-12-29 (maintainer, `/quest-plan` vision/verification audit):
- ✅ Keep `just ci` offline-fast on every host, and run `just smoke` in a parallel post-merge `smoke` job in `.github/workflows/check.yml` plus on-demand locally when touching browser/relay/Worker code (rejected: folding Chromium smokes into `just ci` and slowing every local push).

Implementation guidance:
- **New real-relay Chromium smokes** (each spawning its own private `moq-relay` on an ephemeral dual TCP/UDP port via `freePort()` as in `world/web/smoke.ts`, launching Chromium via `shared/test/chromium.ts`, cleaning up child processes on exit/error, and asserting zero `pageerror`s):
  - **`voice/smoke.ts` (`just voice-smoke`):** Run a local `moq-relay`, a mock `/voice/token` endpoint + Vite dev server, and a minimal synthetic agent publishing `voice/status` and `voice/{id}.hang` (audio + RTVI `transcript.json.z` + `voice.json`) over the real relay into `<moq-voice>` / `VoiceSession`—verifying call pickup, playback/buffer-ahead telemetry, and clean teardown (the exact real-relay class of regression that slipped past offline unit tests in PR #64).
  - **`pointcloud/smoke.ts` (`just pointcloud-smoke`):** Build `moq-pointcloud`, start it against a private local `moq-relay`, open `<moq-pointcloud>` in headless Chromium (`--enable-unsafe-swiftshader`), verify manifest load, coarse/fine tile subscription, non-zero HUD point/rate stats, and non-blank WebGL2 canvas rendering.
  - **`boy/smoke.ts` (`just boy-smoke`):** Build `moq-boy` (`--features openh264`), start it with a tiny checked-in/generated public-domain or minimal homebrew test ROM fixture (valid GBC/NES header + simple frame loop so zero copyrighted ROMs are needed) against a private local `moq-relay`, open `<moq-boy>` in Chromium, verify live video frames decode and keyboard input round-trips through `status`.
  - **`sites/local-smoke.ts` (`just sites-smoke`):** Mirror `hang/app/test/local.ts` by starting a private local `moq-relay` plus `moq.pub` and `moq.watch` Vite/Worker dev servers and invoking `sites/smoke.ts` (owned by `preview-canary-deploys.md`) against those local origins—publishing a fake-camera stream from `moq.pub` over WebTransport/WS to the local relay, playing it in `moq.watch`, and verifying `/assets/` worklet serving under CSP with zero page/console errors.
- **Unified `just smoke` recipe (`justfile` & `AGENTS.md`):**
  - Build required Rust producers (`moq-world`, `moq-pointcloud`, `moq-boy`) once before entering `.#smoke`, then fan out `world-smoke`, `stage-smoke`, `hang-smoke`, `hang-test-media`, `voice-smoke`, `pointcloud-smoke`, `boy-smoke`, and `sites-smoke` using `shared/jobs.sh` (respecting `JOBS`).
  - Update `AGENTS.md` to reference `just smoke` alongside the per-demo smoke recipes.
- **Post-merge CI job (`.github/workflows/check.yml`):**
  - Add a parallel `smoke` job on `ubuntu-latest` (caching Cargo + Bun + Nix as in `check`) that runs `just smoke` on pushes to `main` so `.github/workflows/alert.yml` alerts immediately on any live browser/relay regression.
- **Verification:** Run `just ci` and `just smoke` end-to-end cleanly on a fresh run (with parallel `JOBS`), confirming zero port collisions or leaked child processes.

## Required

- [Restore preview-URL canary deploys for hang.live and moq.pub/moq.watch](/quest/m2/preview-canary-deploys.md) - owns `sites/smoke.ts` so `sites/local-smoke.ts` wraps it without file conflicts

## Related

- [Add simulated 3s network drop test to Voice AI](/quest/m2/voice-network-freeze.md) - benefits directly from the real-relay `voice-smoke` harness
- [Add transparent, control-free OBS Browser Source mode to moq.watch](/quest/m2/moq-watch-obs-source.md) - touches `sites/watch` and can extend `sites/smoke.ts`
