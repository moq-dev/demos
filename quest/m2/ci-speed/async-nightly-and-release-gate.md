# [S] Move expensive proofs, Nix builds, fuzzing, Miri, and multi-peer media tests to async nightly and release-gate

## Goal

Move every expensive or high-CPU verification check out of `main` merges into async `nightly` and `release-gate` workflows backed by `quest.toml`, so `main` merges stay well under 10 minutes even as `m5` adds more Rattle crates—while expensive checks run automatically every night and block `release` cuts.

## Plan

- **Remove slow/heavy jobs from `.github/workflows/check.yml`:**
  - Remove `boy-package` (`nix build .#moq-boy`, 11.5–15.0m uncached Nix release build + release test recompile—which alone breaks the 10-minute merge ceiling and violates Quest's Nix rule against cold Nix Rust builds on PR/queue gates).
  - Remove `smoke-hang-media` (`just hang-test-media`, 129s on its own runner). `hang-smoke` (path-scoped on `gate`) plus `deploy-hang.yml`'s preview-URL canary continue gating `hang.live` on `main`.
- **Add `.github/workflows/nightly.yml` (`schedule` daily + `workflow_dispatch`):**
  - Run `quest test --tier nightly --all` (which automatically executes every `gate` task plus every `nightly` task—do **not** add a separate monolithic `just smoke` task that would run the 7 per-demo smokes twice).
  - Ensure the `nightly` tier in `quest.toml` covers:
    - **Uncached Rattle proving:** `snek prove --check --no-cache` across all crates (true uncached re-verification, not `--recheck`, which still reuses step cache).
    - **Nix release package builds:** `nix build --no-link --print-build-logs .#moq-boy`, `.#fleet-headless`, and `.#stage-headless` (explicitly pinned to `platforms = ["linux/x86_64"]` for `.#stage-headless` because `stage/build/default.nix` currently fetches a `manylinux_2_28_x86_64.whl`).
    - **Heavy multi-peer SwiftShader browser tests:** `just hang-test-media`.
    - **Large-budget wire fuzzing:** `just fuzz-wire` (`cases=10000`).
    - **Pure-Rust FFI UB checking:** `just gpu-bridge-miri`.
  - Add `Nightly` to `.github/workflows/alert.yml`'s `workflows:` list so nightly failures raise alerts automatically.
- **Wire `release-gate` for releases (`release` branch / `release-js.yml`):**
  - Define an explicit `release-gate` check on `release` pushes (or as a gating job ahead of npm publish in `.github/workflows/release-js.yml` / `release-gate.yml` using `quest test --tier release-gate --all`), ensuring no npm or Nix release ships while any `nightly` / `release-gate` check (`snek prove --check --no-cache`, `hang-test-media`, `fuzz-wire`, `gpu-bridge-miri`, `check-pack-consumer`, Nix builds) is red.
  - Note: start `nightly.yml` on `ubuntu-latest` (or split Nix/media jobs cleanly across runners) until [`/quest/m2/ci-speed/kixel-quest-merge-queue.md`](/quest/m2/ci-speed/kixel-quest-merge-queue.md) switches it onto `[self-hosted, public-async]` once `kixel-ai/dotfiles` allowlists it.
- **Verification:** Run `quest check`, `quest test --tier nightly --json`, `quest test --tier release-gate --json`, and verify `check.yml` no longer runs `boy-package` or `smoke-hang-media` on `main`.

## Required

- [Define path- and workspace-scoped quest.toml task graph](/quest/m2/ci-speed/quest-toml-task-graph.md) - `nightly.yml` and `release-gate` dispatch the `nightly` / `release-gate` tasks declared in `quest.toml`

## Related

- [Retire CARLA, delete v1 FFI shim, and merge shared/gpu-bridge into root workspace](/quest/m2/retire-carla.md) - keeps `gpu-bridge-miri` in `nightly` / `release-gate` instead of `check.yml`
- [Switch moq-dev/demos onto Kixel Quest's self-hosted merge queue](/quest/m2/ci-speed/kixel-quest-merge-queue.md) - moves `nightly.yml` onto `[self-hosted, public-async]` once allowlisted in `kixel-ai/dotfiles`
