# [S] Unify CARLA and Fleet Vulkan bridges into one shared GPU bridge crate

## Goal

One standalone Rust workspace (`shared/gpu-bridge/`, with its own `Cargo.lock` excluded from root `Cargo.toml` so `carla/build/build.sh` can still compile it inside Debian bullseye) provides the Vulkan external-image slot ring, selectable `moq-video` backend (`nvenc` on NVIDIA, `vulkan` / `vulkan-video` on AMD RADV), startup encoder-capacity `Admission`, and Unix-socket compressed-H.264 server—preserving `carla/include/carla_bridge.h` v1 compatibility for CARLA (kept healthy in appliance mode) so [`gpu-bridge-v2-abi.md`](/quest/m2/fleet/gpu-bridge-v2-abi.md) can layer the fail-closed v2 `gpu_bridge.h` C ABI for the Godot 4 fleet simulator on top of the same crate, with `fleet/bridge/`'s duplicated `protocol.rs`, `socket.rs`, `slots.rs`, `vulkan.rs`, and `fleet_bridge.h` retired.

## Plan

Decided 2026-12-28 (maintainer, `/quest-plan` interview):
- ✅ Unify `carla/bridge` (2,575 LoC, already Unreal-free) and `fleet/bridge` (1,606 LoC forked in PR #23) into **one shared Vulkan `gpu-bridge` crate + C ABI** keeping the out-of-process Unix-socket split, with selectable `nvenc`/`vulkan` backend and encoder-capacity `Admission` (rejected: dropping the Rust↔Rust Unix video socket for Fleet to publish MoQ in-process inside Godot; keeping `fleet/bridge` as a separate forked bridge workspace; running a separate comparison spike first). Why: eliminates ~1,100+ LoC of duplicated protocol/socket/slot code and halves `moq-video` unsafe Vulkan slot maintenance (`#24`) while preserving renderer crash isolation and CARLA appliance compatibility.

Decided 2026-12-29 (afk, `/quest-afk`):
- ✅ Keep `carla/include/carla_bridge.h` frozen at ABI v1 in this quest (avoiding a 60 GB UE4.26 Shipping rebuild per `VISION.md`) and add the fail-closed v2 `shared/gpu-bridge/include/gpu_bridge.h` C ABI for Godot 4 Fleet in [`gpu-bridge-v2-abi.md`](/quest/m2/fleet/gpu-bridge-v2-abi.md) directly atop this unified crate (rejected: keeping one shared v1 header for Godot Fleet; breaking `carla_bridge.h` and rebuilding UE4.26). Why: preserves one shared Rust bridge crate while preventing Godot Fleet from inheriting v1's process-global singleton and raw slot-index ABI.

Implementation guidance:
- **Crate layout & CARLA bullseye compatibility (`shared/gpu-bridge/`):**
  - Move/generalize `carla/bridge/`'s tested `ffi.rs`, `protocol.rs`, `server.rs`, `source.rs`, and `stream.rs` into a standalone Cargo workspace at `shared/gpu-bridge/` (updating root `Cargo.toml`'s `exclude`, `AGENTS.md:5-6`, and `.github/dependabot.yml:12`).
  - Update all CARLA build and test scripts that reference `carla/bridge` or `carla_bridge.h`: `carla/build/build.sh` (which currently mounts only `carla/` into the Debian bullseye container, builds `bridge/Cargo.toml`, and copies `libcarla_bridge.so`), `carla/build/compile.sh`, `carla/build/sources.sh`, `carla/build/tests/plugin/`, `carla/bridge/gpu.sh`, and `justfile`.
  - Keep `carla/include/carla_bridge.h` **self-contained in one file** and ABI-v1 compatible (never a thin `#include` wrapper, since `carla/build/compile.sh:80` copies only a single header file into the UE4 `MoqBridge/Private/` module, and `carla/build/build.sh:71` hashes it into `carla_inputs`) so `carla/build/plugin.test.sh` and the bullseye `--bridge-only` build keep passing without UE4.26 over-hardening; the new fail-closed v2 `shared/gpu-bridge/include/gpu_bridge.h` header for Godot 4 Fleet lands next in [`gpu-bridge-v2-abi.md`](/quest/m2/fleet/gpu-bridge-v2-abi.md) atop this unified crate.
- **Fold Fleet's backend selection & capacity admission without breaking CARLA:**
  - Replace the hardcoded `Backend::Named("nvenc")` in `stream.rs:642` with selectable hardware backend (`nvenc` via `nvidia` feature, `vulkan` via `vulkan-video` feature, auto-detected or configured per device/process).
  - **Fix `vulkan` SPS/PPS probing (`stream.rs:566,651`):** CARLA's current `probe()` feeds a synthetic CPU `Surface::I420` gray frame to extract Annex-B SPS/PPS, which `moq-video` 0.22.11's `vulkan` (RADV) backend rejects (`"this encoder requires an external Vulkan image"`). Replace or adapt that probe for the `vulkan` backend (e.g., extracting SPS/PPS from an external Vulkan probe image or deferring `Event::Config` to the first real external-Vulkan IDR) and verify live on an AMD RADV host (`desktop`).
  - **Keep CARLA ungated by default:** Port `fleet/bridge/src/capacity.rs` (`EncoderCapacity`, `Admission`, deterministic HD→SD downgrade/refusal, and `Event::Status`) and `fleet/bridge/src/backend.rs` (`probe`) into the shared bridge, but default `Admission` to **unbounded/ungated** when no explicit capacity or startup probe is configured (never `0 HD / 0 SD`, which would silently refuse every CARLA stream before `bridge-gate.md` wires Fleet's startup probe). Keep protocol v1 backwards-compatible with `carla/sim/moq_carla_sim/bridge.py`.
- **Retire `fleet/bridge/` duplication & update all dependents:**
  - Delete `fleet/bridge/src/protocol.rs`, `socket.rs`, `slots.rs`, `vulkan.rs`, `ffi.rs`, `godot.rs`, `fleet/bridge/include/fleet_bridge.h`, and `fleet/bridge/Cargo.toml`, moving/retaining `fleet/bridge/godot-probe/`, `fleet/bridge/godot-probe.sh`, `fleet/bridge/tests/gpu.rs`, and `fleet/bridge/examples/smoke.rs` under `fleet/probe/` or `shared/gpu-bridge/` cleanly.
  - Update `justfile` (`carla-bridge-check`, `carla-bridge-gpu`, `fleet-bridge-check`, `fleet-bridge-gpu` → unified `gpu-bridge-check` / `gpu-bridge-gpu`, keeping `fleet-bridge-gpu` wired to the probe or updating `bridge-gate.md` in sync) so `just ci`, `just carla-build-check`, and `just carla-sim-check` stay green.
- **Live GPU & bullseye validation:**
  - Run offline unit tests (`just ci`) covering protocol round-trips, slot lifecycle, backend selection, and admission.
  - Verify live on Linux GPU hosts: `just carla-bridge-gpu` (or `gpu-bridge-gpu`) on NVIDIA NVENC, the `vulkan` external-image probe + encode path on AMD RADV (`desktop`), and the Debian bullseye bridge build (`carla/build/build.sh` bridge stage).

## Hosts

- linux - requires Linux GPU hosts (NVIDIA NVENC + AMD RADV) to verify live bridge GPU tests, `vulkan` SPS/PPS probing, and the Debian bullseye bridge container build

## Related

- [Design fail-closed v2 gpu_bridge.h C ABI for Godot Fleet while keeping CARLA v1 compat](/quest/m2/fleet/gpu-bridge-v2-abi.md) - introduces the misuse-resistant v2 C ABI on top of this shared crate before `bridge-gate.md` links Godot C++
- [Prove Godot 4 SubViewport zero-copy handoff to published moq-video](/quest/m2/fleet/bridge-gate.md) - consumes this shared GPU bridge C ABI from Godot's thin C++ module
- [Bump carla/bridge and fleet/bridge to moq-video 0.23 and audit unsafe Vulkan slots](/quest/m2/bump-moq-video-023.md) - halves to a single shared bridge workspace once this lands
- [moq-dev/demos#21](https://github.com/moq-dev/demos/issues/21) - fleet simulator implementation plan
