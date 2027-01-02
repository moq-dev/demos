# [S] Retire Rust workspace, Cargo, and mir2rs after native Rattle cutover

## Goal

Once all four surviving native components (`gpu-bridge`, `fleet/worker`, `stage/godot`, `boy`) plus shared `rattle/demos_runtime` (`DemandGate` + CLI) run on native Rattle and the retiring `carla/` demo is gone, delete the remaining `shared/rs/` Rust shell, root `Cargo.toml`, `Cargo.lock`, `.rustfmt.toml`, `rust-toolchain.toml`, transitional `[rs]` `mir2rs` outputs, and every Rust/Cargo/Miri build and CI hook—leaving `moq-dev/demos` completely off Rust.

## Plan

Implementation guidance:
- **Delete remaining Rust workspace files:**
  - Delete `shared/rs/` (`DemandGate`, `cli.rs`, `lease.rs`, `viewer.rs` wrappers and Rust tests), root `Cargo.toml`, `Cargo.lock`, `.rustfmt.toml`, and `rust-toolchain.toml`.
  - Remove transitional `[rs]` `mir2rs` sections and any generated Rust output directories from `rattle/*/snek.toml` (none of `moq-dev/demos`'s crates publish to crates.io), refreshing `mir/sources.sha256` where needed.
- **Prune Rust/Cargo/Miri from Nix, justfile, invariants, and CI:**
  - Remove `rust = { tools = true }`, `rustToolchain`, and `devShells.miri` from `flake.nix`.
  - Remove `check-rs`, `cargo fmt` in `fix`, and `gpu-bridge-miri` from `justfile`, ensuring `just check` and `just fuzz-wire` run cleanly over `just check-rattle`, JS/TS, Python, and Godot checks.
  - Remove Cargo/Rust checks, tasks, and caches (`rs-check`, `rust-fmt`, `moq-boy-bin`, `gpu-bridge-miri`) from `quest.toml`, `.github/workflows/` (`check.yml`/`queue-build.yml`/`nightly.yml`), `.github/dependabot.yml`, and `shared/invariants/published.ts` (keeping `snek.toml`, npm, Python, and submodule invariants active).
- **Update repository docs & guidelines (with maintainer agreement on `AGENTS.md`/`VISION.md` at cutover time):**
  - Update `README.md`, `AGENTS.md`, and `VISION.md` to reflect the completed Rust-free Rattle + TypeScript + Python/Godot architecture (removing crates.io / `cargo` / Miri references).

Verification when executing:
- Confirm `find . -name '*.rs' -o -name 'Cargo.toml' -o -name 'Cargo.lock'` returns zero files.
- Run `just ci`, `just check-pack-consumer`, `just smoke`, and (on a Linux GPU host) `just fleet-bridge-gpu` and `just fleet-smoke`.

## Hosts

- linux - verifies the Rust-free Nix flake, `just ci`, `just smoke`, and native Rattle binaries/staticlib

## Required

- [Retire CARLA, delete v1 FFI shim, and merge shared/gpu-bridge into root workspace](/quest/m2/retire-carla.md) - retires `carla/` and its Rust bridge split
- [Port shared DemandGate and CLI/env startup helpers to native Rattle](/quest/m5/demos-runtime-rattle-helpers.md) - ports `shared/rs/src/{demand,cli}.rs` before deleting `shared/rs/`
- [Rewrite gpu-bridge as a native Rattle staticlib for Godot](/quest/m5/gpu-bridge-native-rattle-staticlib.md) - retires `shared/gpu-bridge` Rust code
- [Rewrite Fleet worker as a standalone native Rattle binary](/quest/m5/fleet-worker-native-rattle-bin.md) - retires `fleet/worker` Rust code
- [Rewrite Stage Godot producer as a standalone native Rattle binary](/quest/m5/stage-godot-native-rattle-bin.md) - retires `stage/godot/rs` Rust code
- [Rewrite MoQ Boy as a standalone native Rattle binary with C emulator cores](/quest/m5/boy-native-rattle-bin.md) - retires `boy/rs` Rust code
