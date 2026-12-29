# [S] Trim Rust dev debuginfo, unused moq-video features, and lockfile drift for mbx reuse

## Goal

Cut per-worktree Rust build disk usage (currently 2.3 GB on macOS across `debug/` and `check/`, and 4–5 GB across three workspaces on Linux), lower linker RAM spikes during concurrent agent runs, and restore `mbx` cross-workspace rlib cache hits by trimming external dependency debuginfo, stripping unused hardware/platform `moq-video` features from software-only demos, and aligning shared transitive versions across workspace `Cargo.lock` files.

## Plan

Decided 2026-12-28 (from read-only resource/concurrency audit):
- ✅ Trim `[profile.dev.package."*"]` debuginfo, disable unused `moq-video` default/hardware features on `boy/rs` and `world/rs`, and align shared lockfile versions across workspaces while keeping `just ci` verifying full `moq-boy` and `moq-world` binary builds with `openh264` (rejected: disabling debuginfo for first-party workspace crates; skipping `openh264` binary compile checks in `just ci`).

Implementation guidance:
- **Trim external dependency debuginfo (`Cargo.toml`, bridge `Cargo.toml`):**
  - Add `[profile.dev.package."*"]` with `debug = false` (or `debug = "line-tables-only"` if backtraces on external crates are preferred—measure both and pick the leaner option that preserves clean panic traces) in root `Cargo.toml` and any standalone bridge workspace (`carla/bridge/Cargo.toml` / `fleet/bridge/Cargo.toml` or `shared/gpu-bridge/Cargo.toml` if [`shared-gpu-bridge.md`](/quest/m2/fleet/shared-gpu-bridge.md) has landed). Keep first-party workspace crates debuggable so local debugging and test backtraces remain clear.
  - Current baseline measured in a populated worktree: `1.6 GB` in `debug/` (`libmoq_net.rlib` 106 MB, `libobjc2_foundation` `.rlib`+`.rmeta` 112 MB, `libobjc2_av_foundation` 76 MB, `libmoq_mux.rlib` 57 MB, `moq_world` test bin 57 MB, `moq_boy` 44 MB) + `637 MB` in `check/`.
- **Drop unused `moq-video` default and hardware features (`boy/rs/Cargo.toml:40`, `world/rs/Cargo.toml:33`):**
  - Both `boy/rs/src/video.rs:64` and `world/rs/src/stream.rs:117` hardcode `config.backend = moq_video::encode::Backend::Software` (OpenH264), yet `boy/rs/Cargo.toml:40` enables `moq-video = { version = "0.22.11", features = ["nvidia", "vaapi"] }` with `default-features = true` and `world/rs/Cargo.toml:33` leaves `default-features = true`.
  - Switch both to `moq-video = { version = "0.22.11", default-features = false }` (enabling only `openh264` via the `openh264` feature, matching `carla/bridge/Cargo.toml:31` and `fleet/bridge/Cargo.toml:21`'s `default-features = false` pattern) and verify compilation on both macOS (eliminating the ~188 MB `objc2-*` dependency graph) and Linux (eliminating unused `ash`/`cudarc`/`kodecs-nvenc`/`kodecs-vaapi`/`kodecs-v4l`). If `moq-video` requires a minimal software/core feature with `default-features = false`, enable only that feature and document it.
- **Align workspace `Cargo.lock` files & Dependabot coverage (`Cargo.toml`, `carla/bridge/Cargo.lock`, `fleet/bridge/Cargo.lock`, `.github/dependabot.yml`):**
  - Currently the three lockfiles share 227–242 crates with 24–55 version mismatches across foundational crates (`libc`, `syn`, `cc`, `thiserror`, `getrandom`, `indexmap`, `flate2`), causing `mbx` cache misses across workspaces on Linux.
  - Ensure every standalone bridge workspace is listed in root `Cargo.toml` `exclude` and `.github/dependabot.yml` (add `fleet/bridge` unless [`shared-gpu-bridge.md`](/quest/m2/fleet/shared-gpu-bridge.md) has already replaced it with `shared/gpu-bridge`).
  - Run targeted `cargo update` across the remaining standalone bridge workspace(s) so shared foundational crates match root `Cargo.lock` versions and maximize `mbx` rlib reuse.
- **Optional inner-loop `openh264` ergonomics (`boy/rs`, `world/rs`):**
  - Evaluate whether extracting pure-Rust logic (`emulator`, `status`, `scene`, `world`, `input`) into `src/lib.rs` cleanly lets developers run `cargo test --lib` without compiling vendored C++ `openh264` + `wide` (59 MB), while keeping `just check-rs` compiling and testing `--features openh264` so full binary coverage never regresses.
- **Validation:**
  - Record before/after `target/` sizes (`debug/` + `check/`), dependency crate counts, and lockfile mismatch counts in PR `## Validation`, and verify `just check-rs` and `just ci` pass.

## Related

- [Unify CARLA and Fleet Vulkan bridges into one shared GPU bridge crate](/quest/m2/fleet/shared-gpu-bridge.md) - eliminates the third standalone Rust workspace before or alongside lockfile alignment
- [Bump carla/bridge and fleet/bridge to moq-video 0.23 and audit unsafe Vulkan slots](/quest/m2/bump-moq-video-023.md) - touches the same `moq-video` dependency pins once 0.23 publishes
