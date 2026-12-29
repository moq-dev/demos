# [M] Prove Godot 4 SubViewport zero-copy handoff to published moq-video

## Goal

A thin Godot 4 C++ engine module + minimal reproducible engine patch (mirroring `carla/build/plugin/MoqBridge` and linking the fail-closed v2 `gpu_bridge.h` C ABI from [`gpu-bridge-v2-abi.md`](/quest/m2/fleet/gpu-bridge-v2-abi.md)) allocates exportable Vulkan slots on Godot's device, copies a headless Godot 4 Forward+ `SubViewport` Vulkan render target on Godot's rendering queue into the bridge's published `moq-video` `frame::vulkan::Slot` with **zero CPU pixel readback**, encodes H.264 (`sd` 426×240 and `hd` 1280×720) through published `moq-video`, probes hardware encoder capacity at startup, proves real frames decode over a local `moq-relay`, and records pinned versions plus capture-to-MoQ latency in `fleet/README.md`.

## Plan

Hard first gate for the Godot 4 fleet simulator (from `docs/fleet-engine-spike.md` and [issue #21](https://github.com/moq-dev/demos/issues/21)).

Decided 2026-12-28 (maintainer, `/quest-back`):
- ✅ Build a thin Godot 4 C++ engine module + minimal Vulkan sync patch (mirroring `carla/build/plugin/MoqBridge`) rather than waiting on Godot upstream GDExtension APIs or pivoting to Rust Vulkan/wgpu / Bevy (rejected: waiting on Godot upstream; pivoting to Bevy/custom wgpu; faking zero-copy via CPU `get_image()` readback). Why: PR #23's probe proved stock Godot 4.7.2 GDExtension lacks external-semaphore export and main-device `submit()`/`sync()`, while Godot 4 Forward+ already hits 60 fps at 16 agents / 32 cameras in 960 MiB VRAM.

Already landed on `main` (PR #23):
- `fleet/bridge/` Rust crate with placeholder C ABI header (`include/fleet_bridge.h`: version/availability/error stubs only), Unix-socket demand/packet server, bounded slot ring, deterministic negative-capacity `Admission` logic, offline unit tests wired into `just ci`, and the baseline RX 9070 probe (`fleet/bridge/godot-probe.sh`).

Remaining work to close this gate:
- **Thin Godot 4 C++ module + reproducible build (`fleet/build/`):**
  - Link directly against the unified `shared/gpu-bridge` v2 C ABI (`gpu_bridge_open`, `gpu_bridge_source_open` with atomic slot imports, tri-state `gpu_bridge_source_wanted`, linear-lease `gpu_bridge_source_acquire`/`submit`/`cancel`, `gpu_bridge_source_close`, `gpu_bridge_close`) from [`gpu-bridge-v2-abi.md`](/quest/m2/fleet/gpu-bridge-v2-abi.md)—do not re-introduce a separate `fleet_bridge.h`, link legacy `carla_bridge_*` v1 symbols, or duplicate the FFI/socket layer.
  - Keep the patch/module minimal and auditable against pinned Godot 4.7.2 source (reproducible via Nix derivation or Containerfile, far smaller and faster than UE4.26 CARLA).
  - Verify whether pinned Godot enables `VK_KHR_external_memory_fd`, `VK_KHR_external_semaphore_fd`, and `timelineSemaphore` during Vulkan device creation, and patch device creation if any are missing.
  - Allocate the dedicated single-mip UNORM exportable images (`TRANSFER_DST | SAMPLED | STORAGE`) and timeline semaphores inside the Godot C++ module on Godot's Vulkan device and export them to `shared/gpu-bridge`.
  - Assert `TRANSFER_SRC` (copy-from) usage when a bridge `SubViewport` target is registered (patching usage only if the pinned source lacks it), copy each demanded camera's render target on Godot's graphics queue into its exportable slot, transition to `GENERAL`, release to `VK_QUEUE_FAMILY_EXTERNAL` with timeline-semaphore signaling, and acquire back only after the bridge signals completion from published `moq-video`.
  - Keep zero CPU readback strictly enforced (no `get_image()` or staging-buffer download on the hot path). Stop and report evidence if the minimal patch cannot cleanly expose this boundary on published `moq-video`.
- **Live zero-copy encode, startup capacity probe, and relay decode proof:**
  - Wire startup encoder-capacity probing into `shared/gpu-bridge`'s `Admission` (so the bridge does not stay at `0/0` without env overrides or overshoot NVENC VRAM), then exercise saturation / negative-capacity fallback cleanly without crashing.
  - Drive published `moq-video` (`vulkan` / `vulkan-video` on AMD RADV, `nvenc` selected on NVIDIA) and stream Annex-B H.264 packets over the bridge's Unix socket to a standalone MoQ test publisher into a local `moq-relay`, verifying frames decode cleanly with `@moq/watch` or `moq` CLI.
  - Update `fleet/README.md` to remove the old upstream-stop prose and record pinned Godot/Mesa/Vulkan/`moq-video` versions, reproducible build instructions, and measured p50/p95/p99 capture-to-encode-to-MoQ latency on AMD RADV (`desktop`) plus NVIDIA NVENC notes.
- Keep offline checks (`just gpu-bridge-check`, patch/build preflight scripts) passing in `just ci` on non-GPU hosts, and gate the live Vulkan encode/decode check behind `just fleet-bridge-gpu`.

## Hosts

- linux - requires a Linux Vulkan GPU host (AMD RADV `desktop` or NVIDIA) to build the Godot module and prove headless zero-copy `SubViewport` to `moq-video` encoding

## Required

- [Design fail-closed v2 gpu_bridge.h C ABI for Godot Fleet while keeping CARLA v1 compat](/quest/m2/fleet/gpu-bridge-v2-abi.md) - provides the explicit `GpuBridge*` handle, atomic slot-import open, and linear-lease v2 C ABI (on top of `shared-gpu-bridge.md`) that Godot's C++ module links against

## Related

- [Unify CARLA and Fleet Vulkan bridges into one shared GPU bridge crate](/quest/m2/fleet/shared-gpu-bridge.md) - underlying shared GPU bridge crate, selectable `nvenc`/`vulkan` backend, and `Admission` layer
- [moq-dev/demos#21](https://github.com/moq-dev/demos/issues/21) - fleet simulator implementation plan
