# [S] Design fail-closed v2 gpu_bridge.h C ABI for Godot Fleet while keeping CARLA v1 compat

## Goal

Add a fail-closed, misuse-unrepresentable v2 C ABI header (`shared/gpu-bridge/include/gpu_bridge.h`) and Rust FFI implementation in `shared/gpu-bridge/` for Godot 4 Fleet (`bridge-gate.md`) and future producers—fixing duplicate-FD double-close UB, half-imported sources, raw slot-index confusion, optional ABI-version checks, leaking process-global bridge state, unvalidated zero UUIDs, stale TLS errors, post-`fail` submissions, ambiguous `wanted` booleans, and panicking >64 KiB protocol error strings—while keeping `carla/include/carla_bridge.h` and its `carla_bridge_*` v1 symbols ABI-compatible through a thin compat module so CARLA stays healthy in appliance mode with zero UE4.26 Shipping rebuild.

## Plan

Decided 2026-12-29 (afk, `/quest-afk`):
- ✅ Introduce a clean breaking v2 C ABI (`gpu_bridge.h`) in `shared/gpu-bridge/` before `bridge-gate.md` writes the Godot 4 C++ module, while preserving a thin `carla_bridge_*` v1 compatibility shim inside `shared/gpu-bridge/` that inherits the internal safety fixes without touching `carla/include/carla_bridge.h` or `MoqBridgeCamera.cpp` (rejected: breaking `carla_bridge.h` and rebuilding CARLA's 60 GB UE4.26 Shipping image, which violates `VISION.md`'s "No CARLA / UE4.26 over-hardening" anti-goal; forcing Godot Fleet onto CARLA's v1 C ABI warts and leaking global singleton). Why: Godot Fleet already needs explicit backend and `Admission` capacity configuration on the C ABI, and landing v2 now eliminates entire classes of Vulkan FFI UB before any Godot C++ code exists, while leaving CARLA untouched in appliance mode until retirement.
- ✅ Split this v2 C ABI design into its own offline `[S]` quest after `shared-gpu-bridge.md` and before `bridge-gate.md` rather than folding it into `shared-gpu-bridge.md` (rejected: expanding `shared-gpu-bridge.md` into an `[L]` PR mixing bullseye container builds, dual-GPU RADV/NVENC bring-up, and a full C ABI redesign). Why: keeps `shared-gpu-bridge.md` low-risk on GPU/bullseye bring-up and lets this quest run purely offline on any Linux host with C11 `_Static_assert` + FFI unit tests.

Implementation guidance:
- **Explicit bridge handle & mandatory ABI/struct versioning (`shared/gpu-bridge/include/gpu_bridge.h`):**
  - Replace the leaking process-global `BRIDGE` singleton (`carla/bridge/src/ffi.rs:22,150-156`) and optional prose-only `abi_version()` check (`carla/include/carla_bridge.h:58-65`) with an explicit `GpuBridge *gpu_bridge_open(uint32_t abi_version, const GpuBridgeConfig *config)` + `void gpu_bridge_close(GpuBridge *bridge)`.
  - `GpuBridgeConfig` carries `uint32_t struct_size`, `const char *socket`, backend selector (`GPU_BRIDGE_BACKEND_AUTO | NVENC | VULKAN`), and optional explicit `Admission` capacity limits (defaulting to unbounded when zeroed/unset), with a `GPU_BRIDGE_CONFIG_INIT` macro so version/size mismatches fail closed on the first call.
- **Atomic source creation & FD ownership safety:**
  - Replace two-phase `source_open` + N×`source_import` (which currently attaches to `Stream` before any slots are imported, letting 0-imported or half-imported sources silently drop 100% of frames as "busy" in `source.rs:146-225`) with one atomic `GpuBridgeSource *gpu_bridge_source_open(GpuBridge *bridge, const GpuBridgeSourceConfig *config, GpuBridgeSlotImport *slots, uint32_t slot_count)`.
  - Validate `slot_count > 0`, non-zero 16-byte `device_uuid` and `driver_uuid` (currently unchecked in `ffi.rs:137-143`, failing only later on viewer demand), even non-zero dimensions, and distinct valid FDs (`memory_fd >= 0`, `timeline_fd >= 0`, `memory_fd != timeline_fd`, and no duplicate FD across slots in the batch—closing the `OwnedFd::from_raw_fd` double-close UB in `ffi.rs:179-181`).
  - Take `int memory_fd` and `int timeline_fd` inside mutable `GpuBridgeSlotImport` entries and immediately set each consumed field to `-1` (whatever the return value) so a C++ caller cannot accidentally double-close an already-transferred FD on error. Attach to `Stream` only after every slot imports cleanly.
- **Linear acquisition lease & fail-closed lifecycle:**
  - Return a `GpuBridgeLease { uint64_t token; uint32_t slot; uint32_t previous; uint64_t wait; uint64_t ready; }` from `gpu_bridge_source_acquire(source, &lease)` where `token` is a non-zero monotonic per-acquisition nonce.
  - `gpu_bridge_source_submit(source, GpuBridgeLease *lease, uint64_t frame, uint64_t timestamp_us)` and `gpu_bridge_source_cancel(source, GpuBridgeLease *lease)` reject NULL/`token == 0`/mismatched `(slot, token)` and set `lease->token = 0` upon consumption—making stale-slot, wrong-slot, and double-submit unrepresentable.
  - Refuse `acquire`, `submit`, and `cancel` once `source_fail` has been called on a source (fixing `source.rs:212-292`, where post-`fail` calls currently succeed and silently return `Skipped`).
  - Make `int gpu_bridge_source_wanted(const GpuBridgeSource *source)` tri-state (`1` wanted, `0` not wanted, `-1` invalid/NULL/failed) instead of conflating NULL/panic with `false` (`ffi.rs:195`).
  - Clear thread-local `ERROR` at the start of every `guard(...)` invocation so a successful call never leaves a stale error string in `gpu_bridge_error()` (`ffi.rs:69`).
  - Log/error cleanly on `gpu_bridge_source_close` if any slot is still `State::Acquired` (rather than silently dropping an in-use slot in `Drop for Source`).
  - Fix `protocol.rs:287`'s `Message::string` panic (`expect("protocol string longer than 64 KiB")`) so oversized error/stream messages truncate safely for `Event::Error` or return an `io::Error` instead of panicking the writer thread.
- **CARLA v1 compatibility shim (zero UE4.26 rebuild):**
  - Keep `carla/include/carla_bridge.h` verbatim (deleting only the stale pre-monorepo "two identical copies" comment if desired—never changing any symbol/struct/version that would alter `carla_inputs` unless explicitly intended; prefer leaving `carla/include/carla_bridge.h` untouched so `carla/build/build.sh --bridge-only` never triggers a UE4.26 rebuild!).
  - Route the `carla_bridge_*` v1 symbols in `shared/gpu-bridge` through the hardened internal `Source` / `Bridge` / `protocol` core so CARLA also inherits the `memory_fd == timeline_fd` double-close guard, non-zero UUID validation (updating `ffi/test.rs`'s zero-UUID fixture), TLS error clearing, post-`fail` refusal, and safe `Event::Error` encoding.
- **Offline verification:**
  - Add C11 `_Static_assert` layout tests for `GpuBridgeConfig`, `GpuBridgeSourceConfig`, `GpuBridgeSlotImport`, and `GpuBridgeLease` plus Rust FFI unit tests covering: ABI/size mismatch rejection, duplicate-FD rejection (`memory_fd == timeline_fd` and cross-slot duplicate) with `*fd == -1` zeroing, zero-UUID rejection, atomic rollback on partial slot import failure, lease-token reuse/mismatch rejection, post-`fail` `acquire`/`submit` refusal, tri-state `wanted(NULL) == -1`, TLS error clearing after success, and >64 KiB error-message encoding without panic. Run `just gpu-bridge-check` and `just ci`.

## Hosts

- linux - `shared/gpu-bridge` is Linux-only (`#![cfg(target_os = "linux")]`), though all tests here are offline and require no GPU hardware

## Required

- [Unify CARLA and Fleet Vulkan bridges into one shared GPU bridge crate](/quest/m2/fleet/shared-gpu-bridge.md) - establishes the `shared/gpu-bridge/` workspace and core backend/admission types this v2 C ABI exposes

## Related

- [Prove Godot 4 SubViewport zero-copy handoff to published moq-video](/quest/m2/fleet/bridge-gate.md) - links Godot's thin C++ engine module directly against `shared/gpu-bridge/include/gpu_bridge.h`
- [Bump carla/bridge and fleet/bridge to moq-video 0.23 and audit unsafe Vulkan slots](/quest/m2/bump-moq-video-023.md) - audits the underlying `moq-video` 0.23 unsafe Vulkan slot calls inside `shared/gpu-bridge`
