# [M] Prove Godot 4 SubViewport zero-copy handoff to published moq-video

## Goal

A minimal, clean-checkout Godot 4 GDExtension + Rust bridge (`fleet/bridge`) copies a headless Godot 4 Forward+ `SubViewport` Vulkan render target into an exportable `moq-video` `frame::vulkan::Slot` with **zero CPU pixel readback**, encodes H.264 (`sd` 426×240 and `hd` 1280×720) through published `moq-video`, measures end-to-end capture-to-MoQ latency on AMD RADV (`vulkan-video`) and documents the NVIDIA NVENC path, and proves graceful negative-capacity fallback when encoder sessions saturate.

## Plan

Hard first gate for the Godot 4 fleet simulator (from `docs/fleet-engine-spike.md` and [issue #21](https://github.com/moq-dev/demos/issues/21)).

Implementation guidance:
- Reuse the architectural pattern of `carla/bridge` (single C ABI header or clean Rust/C GDExtension boundary, bounded slot ring, demand-driven camera park/resume) while depending strictly on published `moq-video` / `moq-net` crates—never copying internal `moq-video` implementations.
- **Zero-copy Vulkan handoff proof:**
  - Copy each active Godot `SubViewport` color texture on Godot's Vulkan rendering queue into a dedicated single-mip UNORM exportable image (`TRANSFER_DST | SAMPLED | STORAGE`) with a timeline semaphore, transition to `GENERAL` and release to `VK_QUEUE_FAMILY_EXTERNAL`, hand the `frame::vulkan::Slot` to published `moq-video` (`vulkan` / `vulkan-video` on RADV, `nvenc` on NVIDIA), and acquire back only after the returned completion fires.
  - Prove zero CPU readback (no `get_image()` / staging buffer download on the hot path) and verify frames decode cleanly over a real local `moq-relay` with `@moq/watch` or `moq` CLI.
  - Record exact pinned Godot, driver, Mesa/Vulkan, and `moq-video` versions plus measured p50/p95/p99 capture-to-encode-to-publish latency in `fleet/README.md`.
- **Negative-capacity / saturation behavior:**
  - Probe available hardware encoder session budget at startup (remembering the RTX 3070 Ti spike hit OOM after 5 concurrent 720p NVENC sessions under shared load) and implement deterministic fallback when demand exceeds capacity (downgrade additional active streams to `sd`, share camera renditions, or deny extra HD streams cleanly with status reporting instead of crashing).
- **Fallback stop condition:** If Godot 4 cannot expose the required Vulkan image/semaphore synchronization cleanly without an upstream Godot patch or private `moq-video` fork, stop, document the exact blocker and measurements, and return the evidence rather than faking zero-copy via CPU readback.
- Add offline unit tests (protocol, slot ring lifecycle, negative-capacity admission/fallback, demand wake/park) wired into `just ci` (skipping hardware GPU tests cleanly on non-GPU hosts, mirroring `carla/bridge`).

## Hosts

- linux - requires a Linux Vulkan GPU host (AMD RADV `desktop` or NVIDIA) to prove the headless Godot SubViewport to `moq-video` zero-copy handoff

## Waiting

- Godot upstream: expose a supported GDExtension synchronization boundary for a Forward+ `SubViewport` image, including declared transfer usage and renderer completion before an external queue-family release. Verify by rerunning `fleet/bridge/godot-probe.sh` and completing the published `moq-video` encode and relay decode smoke path without CPU readback.

## Related

- [moq-dev/demos#21](https://github.com/moq-dev/demos/issues/21) - fleet simulator implementation plan
