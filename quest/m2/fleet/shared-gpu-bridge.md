# [S] Unify CARLA and Fleet Vulkan bridges into one shared GPU bridge crate

## Goal

One standalone Rust workspace (`shared/gpu-bridge/`, with its own `Cargo.lock` excluded from root `Cargo.toml` so `carla/build/build.sh` can still compile it inside Debian bullseye) and one shared C ABI header provide the Vulkan external-image slot ring, selectable `moq-video` backend (`nvenc` on NVIDIA, `vulkan` / `vulkan-video` on AMD RADV), startup encoder-capacity `Admission`, and Unix-socket compressed-H.264 server—used by both CARLA (kept healthy in appliance mode) and the Godot 4 fleet simulator, with `fleet/bridge/`'s duplicated `protocol.rs`, `socket.rs`, `slots.rs`, `vulkan.rs`, and `fleet_bridge.h` retired.

## Plan

Decided 2026-12-28 (maintainer, `/quest-plan` interview):
- ✅ Unify `carla/bridge` (2,575 LoC, already Unreal-free) and `fleet/bridge` (1,606 LoC forked in PR #23) into **one shared Vulkan `gpu-bridge` crate + C ABI** keeping the out-of-process Unix-socket split, with selectable `nvenc`/`vulkan` backend and encoder-capacity `Admission` (rejected: dropping the Rust↔Rust Unix video socket for Fleet to publish MoQ in-process inside Godot; keeping `fleet/bridge` as a separate forked bridge workspace; running a separate comparison spike first). Why: eliminates ~1,100+ LoC of duplicated protocol/socket/slot code and halves `moq-video` unsafe Vulkan slot maintenance (`#24`) while preserving renderer crash isolation and CARLA appliance compatibility.

Implementation guidance:
- **Crate layout & CARLA bullseye compatibility (`shared/gpu-bridge/`):**
  - Move/generalize `carla/bridge/`'s tested `ffi.rs`, `protocol.rs`, `server.rs`, `source.rs`, and `stream.rs` into a standalone Cargo workspace at `shared/gpu-bridge/` (listed in root `Cargo.toml`'s `exclude` alongside `carla/bridge` removal, or keep a thin wrapper if `carla/build/` scripts expect the path—updating `carla/build/compile.sh`, `carla/build/sources.sh`, `carla/build/tests/plugin/`, `carla/bridge/gpu.sh`, and `justfile` cleanly).
  - Keep `carla/include/carla_bridge.h` working for CARLA's UE4.26 plugin (either sharing one canonical C header `shared/gpu-bridge/include/moq_gpu_bridge.h` with a thin compat header at `carla/include/carla_bridge.h`, or generalizing the single C ABI cleanly so `carla/build/plugin.test.sh` continues to pass without UE4.26 over-hardening).
- **Fold Fleet's backend selection & capacity admission into the shared bridge:**
  - Replace the hardcoded `Backend::Named("nvenc")` in `stream.rs:642` with selectable hardware backend (`nvenc` via `nvidia` feature, `vulkan` via `vulkan-video` feature, auto-detected or configured per device/process).
  - Port `fleet/bridge/src/capacity.rs` (`EncoderCapacity`, `Admission`, deterministic HD→SD downgrade/refusal, and `Event::Status` reporting) and `fleet/bridge/src/backend.rs` (`probe`) into the shared bridge, keeping protocol v1 backwards-compatible with `carla/sim/moq_carla_sim/bridge.py` (only emitting status events when negotiated or bumping protocol cleanly with updated Python tests).
- **Retire `fleet/bridge/` duplication:**
  - Delete `fleet/bridge/src/protocol.rs`, `socket.rs`, `slots.rs`, `vulkan.rs`, `ffi.rs`, `godot.rs`, `fleet/bridge/include/fleet_bridge.h`, and `fleet/bridge/Cargo.toml`, preserving `fleet/bridge/godot-probe/` and `fleet/bridge/godot-probe.sh` (moved under `fleet/probe/` or `fleet/`).
  - Wire `just gpu-bridge-check` (and keep `just carla-build-check` + `just carla-sim-check` green) into `just ci`, with offline unit tests covering protocol round-trips, slot lifecycle, backend selection, and negative-capacity admission.

## Related

- [Prove Godot 4 SubViewport zero-copy handoff to published moq-video](/quest/m2/fleet/bridge-gate.md) - consumes this shared GPU bridge C ABI from Godot's thin C++ module
- [Bump carla/bridge and fleet/bridge to moq-video 0.23 and audit unsafe Vulkan slots](/quest/m2/bump-moq-video-023.md) - halves to a single shared bridge workspace once this lands
- [moq-dev/demos#21](https://github.com/moq-dev/demos/issues/21) - fleet simulator implementation plan
