# [M] Prove Godot 4 SubViewport zero-copy handoff to published moq-video

## Goal

A thin Godot 4 C++ engine module + minimal reproducible engine patch (mirroring `carla/build/plugin/MoqBridge` and sharing `fleet/bridge/include/fleet_bridge.h`) copies a headless Godot 4 Forward+ `SubViewport` Vulkan render target on Godot's rendering queue into `fleet/bridge`'s exportable `moq-video` `frame::vulkan::Slot` with **zero CPU pixel readback**, encodes H.264 (`sd` 426×240 and `hd` 1280×720) through published `moq-video`, proves real frames decode over a local `moq-relay`, and records pinned versions plus capture-to-MoQ latency in `fleet/README.md`.

## Plan

Hard first gate for the Godot 4 fleet simulator (from `docs/fleet-engine-spike.md` and [issue #21](https://github.com/moq-dev/demos/issues/21)).

Decided 2026-12-28 (maintainer, `/quest-back`):
- ✅ Build a thin Godot 4 C++ engine module + minimal Vulkan sync patch (mirroring `carla/build/plugin/MoqBridge`) rather than waiting on Godot upstream GDExtension APIs or pivoting to Rust Vulkan/wgpu / Bevy (rejected: waiting on Godot upstream; pivoting to Bevy/custom wgpu; faking zero-copy via CPU `get_image()` readback). Why: PR #23's probe proved stock Godot 4.7.2 GDExtension lacks external-semaphore export and main-device `submit()`/`sync()`, while Godot 4 Forward+ already hits 60 fps at 16 agents / 32 cameras in 960 MiB VRAM.

Already landed on `main` (PR #23):
- `fleet/bridge/` Rust crate with C ABI header (`include/fleet_bridge.h`), Unix-socket demand/packet server, bounded slot ring, deterministic negative-capacity admission/fallback, offline unit tests wired into `just ci`, and the baseline RX 9070 probe (`fleet/bridge/godot-probe.sh`).

Remaining work to close this gate:
- **Thin Godot 4 C++ module + reproducible build (`fleet/build/`):**
  - Keep the patch/module minimal and auditable against pinned Godot 4.7.2 source (reproducible via Nix derivation or Containerfile, far smaller and faster than UE4.26 CARLA).
  - Inside Godot's Vulkan renderer (`RenderingDeviceDriverVulkan` / `RendererSceneRenderRD`), declare `TRANSFER_SRC` (or copy-safe usage) for registered bridge `SubViewport` targets, copy each demanded camera's render target on Godot's graphics queue into `fleet/bridge`'s dedicated single-mip UNORM exportable image (`TRANSFER_DST | SAMPLED | STORAGE`), transition to `GENERAL`, release to `VK_QUEUE_FAMILY_EXTERNAL` with timeline-semaphore signaling, and acquire back only after `fleet/bridge` signals completion from published `moq-video`.
  - Keep zero CPU readback strictly enforced (no `get_image()` or staging-buffer download on the hot path).
- **Live zero-copy encode + relay decode proof:**
  - Wire `fleet/bridge` to drive published `moq-video` (`vulkan` / `vulkan-video` on AMD RADV, `nvenc` selected on NVIDIA) and stream Annex-B H.264 packets over `fleet/bridge`'s Unix socket to a standalone MoQ test publisher (`fleet/bridge/examples/smoke.rs` or small publisher binary) into a local `moq-relay`, verifying frames decode cleanly with `@moq/watch` or `moq` CLI.
  - Exercise encoder saturation / negative-capacity fallback cleanly without crashing.
  - Update `fleet/README.md` with pinned Godot/Mesa/Vulkan/`moq-video` versions, reproducible build instructions, and measured p50/p95/p99 capture-to-encode-to-MoQ latency on AMD RADV (`desktop`) plus NVIDIA NVENC notes.
- Keep offline checks (`just fleet-bridge-check`, patch/build preflight scripts) passing in `just ci` on non-GPU hosts, and gate the live Vulkan encode/decode check behind `just fleet-bridge-gpu`.

## Hosts

- linux - requires a Linux Vulkan GPU host (AMD RADV `desktop` or NVIDIA) to build the Godot module and prove headless zero-copy `SubViewport` to `moq-video` encoding

## Related

- [moq-dev/demos#21](https://github.com/moq-dev/demos/issues/21) - fleet simulator implementation plan
