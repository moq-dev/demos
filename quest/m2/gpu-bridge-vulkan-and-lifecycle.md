# [M] Fix gpu-bridge v2 lifecycle and Godot Vulkan synchronization hazards

## Goal

Fix the Vulkan external-copy acquire barrier stage hazard and `Camera` / `CommandBufferInfo` lifetime bugs in `fleet/build/`, fix the `gpu-bridge` v2 encoder-leak, thread-join, stream-reap, and unsolicited-status bugs in `shared/gpu-bridge/`, and verify them with state-machine property tests and Linux GPU validation with Vulkan SyncVal enabled.

## Plan

Settled decisions (2026-12-31, orchestrator `/quest-plan` bug hunt):
- ✅ Keep `carla/include/carla_bridge.h`, `shared/gpu-bridge/src/ffi/carla.rs`, and the standalone `shared/gpu-bridge` Cargo workspace untouched per the temporary CARLA freeze (`shared/gpu-bridge/AGENTS.md`), scoping all FFI/Vulkan fixes strictly to v2 (`gpu_bridge.h`, `shared/gpu-bridge/src/{lib,server,stream}.rs`, and `fleet/build/`) (rejected: touching frozen CARLA v1 before `quest/m2/retire-carla.md`).
- ✅ Tag or distinguish `Demand` replies from unsolicited `Readmit` / `Detach` status events (or serialize status transitions cleanly) while keeping protocol version `1` decodable by CARLA (`carla/sim/moq_carla_sim/bridge.py:226`) and emitting `Event::Status` only when `state.limited()` so CARLA's unlimited Python client (`bridge.py:177-178`) never receives an unknown event (rejected: bumping `Hello(1)` or emitting `Status` on unlimited bridges before `quest/m2/retire-carla.md`).

Implementation guidance:
- **Godot C++ module & Vulkan patch (`fleet/build/module/`, `fleet/build/patches/godot-4.7.2-vulkan-bridge.patch`):**
  - Change the acquire `vkCmdPipelineBarrier` in `fleet/build/module/fleet_bridge.cpp:178-179` from `VK_PIPELINE_STAGE_TOP_OF_PIPE_BIT` to `VK_PIPELINE_STAGE_ALL_COMMANDS_BIT` so it chains with `vkQueueSubmit`'s `VK_PIPELINE_STAGE_ALL_COMMANDS_BIT` timeline wait (`godot-4.7.2-vulkan-bridge.patch:74`), matching `shared/gpu-bridge/tests/standin/mod.rs:342-350`.
  - In `fleet/build/module/register_types.cpp:85-90`, drain/synchronize `RenderingDevice` (or wait for pending `ExternalCopy` callbacks) in `FleetBridge::shutdown()` before deleting `Camera*` instances so queued `Camera::record` / `Camera::submitted` callbacks cannot UAF.
  - In `fleet/build/module/fleet_bridge.cpp:148-166` and `godot_gpu_bridge_module.h:25`, guard `Camera::draw()` against overwriting an in-flight `lease` (`lease.token != 0`, or hold a bounded queue of pending leases).
  - In `fleet/build/patches/godot-4.7.2-vulkan-bridge.patch:45-62,116-127`, clear and invoke failure notifications (`submitted(false)`) for stale `CommandBufferInfo::copies` in `command_buffer_begin` and `command_buffer_free` so unsubmitted or re-begun command buffers cannot leak leases or fire stale `userdata`.
- **`shared/gpu-bridge` v2 (`shared/gpu-bridge/src/{lib,server,stream,protocol}.rs`):**
  - In `stream.rs:265-296,381-405`, check whether an attached source actually covers each demanded rendition before reserving capacity permits or opening a hardware encoder session (do not reserve/open an HD encoder when only an SD source is attached).
  - Emit `Event::Status { sd: false, hd: false, ... }` when the last camera detaches (`stream.rs:197-209`) **only when `state.limited()`** (preserving CARLA's unlimited bridge compatibility), and separate demand-reply vs unsolicited status handling while keeping protocol version `1` decodable by CARLA (updating `fleet/worker/src/admission.rs:41-46` in lockstep).
  - Track and join `gpu-bridge:read` and `gpu-bridge:write` thread `JoinHandle`s in `Bridge::drop` (`lib.rs:173-188`, `server.rs:195-225`), and tear down the writer thread cleanly if spawning `gpu-bridge:read` fails (`server.rs:206`).
  - Reap idle/camera-less entries in `Shared::streams` (`lib.rs:196-205`, `server.rs:272`) or reject `Request::Open` for unknown streams so ephemeral stream names cannot leak permanent OS threads.
- **Mechanical proofs:**
  - Add Rust property/model tests in `shared/gpu-bridge/` asserting that across arbitrary interleavings of `Open`/`Demand`/`Close`/`Attach`/`Detach`/`Fail`/`Readmit`/reconnect with partial-resolution camera sets, held permits and open encoders never exceed capacity and only cover attached resolutions; extend `ffi/model.rs` to test `Bridge::drop` with an active connected worker verifying all FDs close and threads join.
  - Enable Vulkan Validation + SyncVal in `shared/gpu-bridge/godot-probe.sh` (or a dedicated GPU test step) and add a shutdown-under-load / `vkQueueSubmit`-failure test for `fleet/build/`.

## Hosts

- linux - requires Linux GPU host for `just gpu-bridge-gpu` and `just fleet-bridge-gpu` with Vulkan Validation / SyncVal

## Related

- [Harden Fleet video admission, failure recovery, and teleop](/quest/m2/fleet-video-admission-and-teleop.md) - worker-side `Admission` consumer
- [Bump shared/gpu-bridge to moq-video 0.23 and audit unsafe Vulkan slots](/quest/m2/bump-moq-video-023.md) - separate upstream `moq-video` 0.23 `unsafe` Slot bump
- [Retire CARLA, delete v1 FFI shim, and merge shared/gpu-bridge into root workspace](/quest/m2/retire-carla.md) - deletes frozen CARLA v1 shim and merges `shared/gpu-bridge` into root workspace later
