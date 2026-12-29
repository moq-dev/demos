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
  - Remove `"carla/web"` from root `package.json`, `shared/build.sh`, `justfile` (`check-js`, `check-carla`, all `carla-*` recipes, and the `carla` job slot split in `check`), `biome.jsonc` (`!carla/build`), and the shared embed-contract matrix if `mechanical-guardrails.md` already landed.
  - Refresh `bun.lock` (`bun install`) after removing the `carla/web` workspace.
- **Collapse `shared/gpu-bridge` into the root Cargo workspace:**
  - Delete `shared/gpu-bridge/src/ffi/carla.rs` and remove `mod carla;` + any v1-only helpers (`Source::import`, `Source::acquire`, `Source::submit`, `Source::cancel` if unused outside v1/standin—update `tests/standin` to use the v2 lease API if needed) and remove `"cdylib"` from `shared/gpu-bridge/Cargo.toml`'s `crate-type` (keeping `["rlib", "staticlib"]` for Godot Fleet and Rust tests).
  - Remove `[workspace]` from `shared/gpu-bridge/Cargo.toml`, delete `shared/gpu-bridge/Cargo.lock`, move `"shared/gpu-bridge"` from `exclude` into `members` in root `Cargo.toml`, remove the obsolete `/shared/gpu-bridge` Cargo entry from `.github/dependabot.yml`, and update `.github/workflows/check.yml` (dropping `shared/gpu-bridge/target` cache path) and `justfile` (`check-rs` / `fix` no longer need separate `gpu-bridge` fmt/clippy/test calls once covered by `--workspace`).
- **Prune docs & guidelines:**
  - Update `AGENTS.md` (delete the temporary CARLA freeze bullet), `VISION.md` (remove `retiring carla/` and CARLA appliance note), `README.md`, `shared/README.md`, `shared/ui/EMBED.md`, `fleet/README.md:59-64` (updating the `libgpu_bridge.a` build path to root `target/release/libgpu_bridge.a`), and `flake.nix` (`description`).
- **Verification:** Run `just ci` and (on Linux GPU host) `just fleet-bridge-gpu` to confirm Godot Fleet's v2 bridge builds and passes cleanly from the unified workspace.

## Required

- [Pin fleet Nix/container packaging and run dual-GPU 16-agent acceptance](/quest/m2/fleet/packaging-and-acceptance.md) - proves `fleet/` passes dual-GPU 16-agent acceptance as the CARLA replacement

## Waiting

- moq-dev/moq.dev: [moq-dev/moq.dev#455](https://github.com/moq-dev/moq.dev/issues/455) is closed and `moq.dev` no longer mounts `@moq/demo-carla` from its `demos` submodule. Check: `gh issue view 455 --repo moq-dev/moq.dev` reports `CLOSED` and `moq.dev/package.json` has no `demos/carla/web` workspace entry.

## Related

- [Promote repo clock, dependency, and embed rules to mechanical checks in just ci](/quest/m2/mechanical-guardrails.md) - remove `carla/web` from the shared embed contract matrix if already landed
