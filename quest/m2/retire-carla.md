# [S] Retire CARLA, delete v1 FFI shim, and merge shared/gpu-bridge into root workspace

## Goal

Once `fleet/` passes dual-GPU acceptance and `moq.dev` switches from `<moq-carla>` to `<moq-fleet>`, delete `carla/` completely (UE4.26 source build/patches, Python sim, systemd units, `carla/include/carla_bridge.h`, and `@moq/demo-carla`), delete the frozen CARLA v1 FFI shim (`shared/gpu-bridge/src/ffi/carla.rs` and `cdylib` output), collapse `shared/gpu-bridge` into the root Cargo workspace (deleting its duplicate `Cargo.lock` and standalone CI step), and prune all remaining CARLA recipes, docs, and guidelines.

## Plan

Decided 2026-12-29 (maintainer, `/quest-plan` vision/verification audit):
- ✅ Retire CARLA outright once `fleet/` passes acceptance and `moq.dev` cuts over (`moq-dev/moq.dev#455`), collapsing `shared/gpu-bridge` into the root Cargo workspace and deleting the v1 compat shim rather than carrying CARLA in indefinite appliance mode.

Implementation guidance:
- **Delete `carla/` (while preserving shared script checks):**
  - Remove the entire `carla/` directory (`carla/build/`, `carla/include/carla_bridge.h`, `carla/sim/`, `carla/web/`).
  - Before deleting `check-carla` and `carla-sim-check` from `justfile`, move the shared-script checks that still apply after CARLA's removal—`shellcheck -x shared/python/*.sh shared/python/systemd/*.sh`, `shared/python/systemd/install-user-service.test.sh`, `shared/python/python.test.sh`, and `shared/gpu-bridge/gpu.test.sh`—into a surviving recipe run by `just check` (e.g., `check-shared` / `gpu-bridge-check`) so `stage-mujoco-venv` and `shared/gpu-bridge/gpu.sh` remain tested in `just ci`.
  - Remove `"carla/web"` from root `package.json`, `shared/build.sh`, `justfile` (`check-js`, `check-carla`, all `carla-*` recipes, and the `run_group carla just check-carla` dispatch in `check`), `biome.jsonc` (`!carla/build`), `shared/ui/EMBED.md`, and the `carla/web` mentions in `biome.jsonc` and `shared/invariants/clock.test.ts`.
  - Remove the temporary `directories.delete("carla")` exception in `gallery/src/demos.test.ts`, plus its entries on moq.dev/demo and kixel.ai.
  - Refresh `bun.lock` (`bun install`) after removing the `carla/web` workspace.
- **Collapse `shared/gpu-bridge` into the root Cargo workspace:**
  - Delete `shared/gpu-bridge/src/ffi/carla.rs` and remove `mod carla;` + any v1-only helpers (`Source::import`, `Source::acquire`, `Source::submit`, `Source::cancel` if unused outside v1/standin—update `tests/standin` to use the v2 lease API if needed) and remove `"cdylib"` from `shared/gpu-bridge/Cargo.toml`'s `crate-type` (keeping `["rlib", "staticlib"]` for Godot Fleet and Rust tests).
  - Remove `[workspace]` from `shared/gpu-bridge/Cargo.toml`, delete `shared/gpu-bridge/Cargo.lock`, move `"shared/gpu-bridge"` from `exclude` into `members` in root `Cargo.toml`, remove the obsolete `/shared/gpu-bridge` Cargo entry from `.github/dependabot.yml`, update `quest.toml` (deleting the standalone `carla` and `gpu-bridge` tasks and keeping `gpu-bridge-miri` in `nightly` / `release-gate`, never on `main` merges) and `.github/workflows/check.yml` (dropping `shared/gpu-bridge/target` cache path if still present), and update `justfile` (`check-rs` / `fix` no longer need separate `gpu-bridge` fmt/clippy/test calls once covered by `--workspace`).
- **Prune docs & guidelines:**
  - Delete the temporary CARLA freeze bullet from `shared/gpu-bridge/AGENTS.md` (keeping `shared/gpu-bridge/{AGENTS,CLAUDE}.md` for the `just gpu-bridge-miri` and Linux GPU verification guidance, updating recipe names if the workspace merge changes them; `carla/{AGENTS,CLAUDE}.md` are removed with `carla/`), and update `VISION.md` (remove `retiring carla/` and CARLA appliance note), `README.md`, `shared/README.md`, `shared/ui/EMBED.md`, `fleet/README.md` (CARLA caveats in the NVIDIA results), `flake.nix` (`description`), and `fleet/build/default.nix` (build `gpu-bridge` from the root workspace and `Cargo.lock`).
- **Solo NVIDIA measurement:** Over SSH on `nixos` (no agent sessions there), stop and disable `carla-sim.service` and `carla-worker.service`. Stop the live Fleet unit, run `just fleet acceptance` from the LiDAR revision `1b9dfe7` that `nixos` has run since 2027-01-02 (or current `main`, recording the exact measured revision in `fleet/README.md`), and restart Fleet afterwards. Record the result in `fleet/README.md`, and only then raise `FLEET_ENCODER_PAIRS` above `2` to the measured ceiling.
- **Verification:** Run `just ci` and (on Linux GPU host) `just fleet-bridge-gpu` to confirm Godot Fleet's v2 bridge builds and passes cleanly from the unified workspace.

## Waiting

- kixelated: the benchmark rehearsals that started on `nixos` on 2027-01-02 are finished, so stopping CARLA cannot skew them. Production already serves Fleet and redirects https://moq.dev/carla there. Check: ask kixelated. They should be done by 2027-01-05.

## Required

- [Move expensive proofs, Nix builds, fuzzing, Miri, and multi-peer media tests to async nightly and release-gate](/quest/m2/ci-speed/async-nightly-and-release-gate.md) - provides the `quest.toml` task graph and `nightly` / `release-gate` `gpu-bridge-miri` check before removing the standalone `carla` / `gpu-bridge` tasks

## Related

- [Report encoder limits and configs from gpu-bridge and fix Fleet worker/Godot idle and teardown](/quest/m2/fleet-gpu-bridge-ipc-cleanup.md) - sequenced after this quest so `gpu-bridge` cleanup needs no CARLA v1 compat framing
