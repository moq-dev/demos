# [M] Rewrite gpu-bridge protocol, capacity, and slot-lifecycle cores in native Rattle

## Goal

After CARLA's v1 FFI shim retires and Fleet's `gpu-bridge` IPC cleanup settles the v2 protocol and explicit capacity limits, rewrite all pure state machines and binary codecs in `shared/gpu-bridge`—the Unix-socket framing codec (`protocol.rs`), explicit encoder capacity and permit accounting (`capacity.rs`), and the Vulkan capture-slot lifecycle / monotonic-timeline / lease-token state machine (`source.rs` + `ffi/model.rs`)—into a proven native Rattle crate (`rattle/gpu_bridge_core`) consumed by `shared/gpu-bridge` via transitional `mir2rs`.

## Plan

Decided 2027-01-01 (Orchestrator, `/quest-plan` Rattle/`snek` rewrite):
- ✅ Sequence this quest after [`/quest/m2/retire-carla.md`](/quest/m2/retire-carla.md) and [`/quest/m2/fleet-gpu-bridge-ipc-cleanup.md`](/quest/m2/fleet-gpu-bridge-ipc-cleanup.md) so we never port CARLA's throwaway v1 FFI shim (`ffi/carla.rs`), `Capacity::Probe`, or pre-cleanup IPC framing into Rattle (rejected: porting CARLA v1 compat code into Rattle only to delete it).

Implementation guidance:
- **Native Rattle `rattle/gpu_bridge_core` (`rattle/gpu_bridge_core/`):**
  - `protocol`: port the post-cleanup binary `Request`/`Event`/`Frame`/`Rendition` length-prefixed little-endian wire codec (`MAX_MESSAGE = 16 MiB`, `MAX_RENDITIONS = 8`, explicit limits/configs and permit-release notifications from `fleet-gpu-bridge-ipc-cleanup.md`) with zero-panic bounds-checked decoding and canonical encoding.
  - `capacity`: port `EncoderCapacity`, explicit `Capacity::{Unlimited, Limited}`, `Admission::validate` / `update`, HD→SD downgrade rules, permit grant/release accounting, and `fleet_profiles()`.
  - `slots` (upgrading `shared/gpu-bridge/src/source.rs` + `src/ffi/model.rs`): port the per-source Vulkan capture-slot state machine (`Idle -> Acquired -> Queued -> InFlight -> Idle | Failed`, monotonic per-slot timeline values, globally unique lease tokens, stream generation stamping, `Previous::{Fresh, Encoded, Skipped}`, terminal `fail`, and teardown drain checks) into pure native Rattle, paired with stream camera-selection logic (choosing the smallest attached source covering the largest demanded rendition).
- **Proof obligations (64-bit Rattle MIR, zero new axioms):**
  - Panic-freedom across all codec, admission, and slot-lifecycle operations (`#![never_panics]`).
  - Protocol round-trip and hostile-input rejection: every encoded message fits `<= MAX_MESSAGE`, round-trips identically through decode, and malformed/oversized/unknown-kind/trailing-byte frames fail cleanly.
  - Capacity conservation: granted HD and SD permits never exceed configured `EncoderCapacity`, unsupported/absent renditions never steal permits, and releasing a permit restores the exact count.
  - Slot-lifecycle safety (replacing Miri-only model checks in `ffi/model.rs` with formal proofs):
    - Each acquired slot yields a strictly larger timeline `ready` value than every prior use of that slot.
    - No slot can be acquired twice simultaneously, submitted/cancelled with a mismatched/reused/zero lease token, or reused after transitioning to `Failed`.
    - Teardown reports whether any slot remains `InFlight` (enforcing the bounded-wait leak-not-destroy safety invariant from `fleet-gpu-bridge-ipc-cleanup.md`).
- **Transitional `mir2rs` integration, Nix filesets, and verification gates:**
  - Before generating `rattle/gpu_bridge_core/generated/`, re-check [`kixel-ai/snek#994`](https://github.com/kixel-ai/snek/issues/994) (shared `rt.rs`/`simd.rs`) and [`kixel-ai/snek#998`](https://github.com/kixel-ai/snek/issues/998) (build-time/Nix `mir.rs` generation) to adopt them if shipped, and include `snek` MIR-interpreter `calls` / `interpreted` coverage without `no-interp-reason`.
  - Wire `shared/gpu-bridge/src/{protocol.rs,capacity.rs,source.rs,stream.rs}` to call `mir2rs`-generated `gpu_bridge_core`, keeping the Vulkan `moq-video` encoder, Unix socket server, threads, and C ABI shell unchanged until Wave 2's native Rattle staticlib cutover.
  - Update `fleet/build/default.nix` (`bridge` and `fleet-worker` filesets) so the generated `gpu_bridge_core` crate is available inside both Nix build sandboxes.
  - Update `shared/gpu-bridge/AGENTS.md` and `justfile` to cover `rattle/gpu_bridge_core`, and flag adding `rattle/gpu_bridge_core/` to root `AGENTS.md`'s `just gpu-bridge-gpu` / `just fleet-bridge-gpu` path trigger (requesting maintainer sign-off in that implementation PR) so edits under `rattle/gpu_bridge_core/` cannot bypass GPU verification gates.
  - Keep `shared/gpu-bridge/src/protocol/fuzz.rs`, `src/ffi/model.rs`, `src/ffi/test.rs`, `tests/godot.rs`, and `tests/gpu.rs` passing.

Verification when executing:
- Prove `rattle/gpu_bridge_core` cleanly (`snek prove --check`), refresh/upload MIR, run `just ci`, `just gpu-bridge-miri`, `nix build --no-link .#fleet-godot .#fleet-worker`, and on a Linux GPU host run `just gpu-bridge-gpu` and `just fleet-bridge-gpu`.

## Hosts

- linux - proves `rattle/gpu_bridge_core`, builds `.#fleet-godot` + `.#fleet-worker`, and runs Linux GPU verification (`just gpu-bridge-gpu`, `just fleet-bridge-gpu`)

## Required

- [Harden Wave 1 Rattle proofs, enable MIR interpreter cross-checks, and contain generated Rust](/quest/m5/harden-rattle-wave1-proofs-and-builds.md) - establishes the proof, MIR-interpreter, and `mir2rs` hygiene bar before expanding Wave 1
- [Retire CARLA, delete v1 FFI shim, and merge shared/gpu-bridge into root workspace](/quest/m2/retire-carla.md) - deletes CARLA `ffi/carla.rs` and merges `shared/gpu-bridge` into the root workspace first
- [Report encoder limits and configs from gpu-bridge and fix Fleet worker/Godot idle and teardown](/quest/m2/fleet-gpu-bridge-ipc-cleanup.md) - finalizes the post-CARLA IPC protocol, removes `Capacity::Probe`, and fixes teardown semantics before porting
- [Optimize Fleet gpu-bridge and worker media/IPC hot paths](/quest/m2/fleet-bridge-and-worker-hot-path.md) - settles lazy slots and zero-copy IPC protocol details before porting `gpu_bridge_core` to Rattle

## Related

- [Bump shared/gpu-bridge to moq-video 0.23 and audit unsafe Vulkan slots](/quest/m2/bump-moq-video-023.md) - touches `shared/gpu-bridge/src/source.rs` Vulkan `Slot` calls
- [Rewrite gpu-bridge as a native Rattle staticlib for Godot](/quest/m5/gpu-bridge-native-rattle-staticlib.md) - builds on `rattle/gpu_bridge_core` to eliminate the remaining Rust shell in `shared/gpu-bridge`
