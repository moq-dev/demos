# [M] Bridge Godot Vulkan frames into published moq-video

## Goal

Prove that a Godot `SubViewport` frame can reach the public `moq-video` Vulkan or DMA-BUF surface contract without CPU pixel readback, then publish an on-demand SD and HD H.264 ladder with correct lifetime and synchronization handling.

## Plan

- Start with the public `frame::vulkan::Slot` contract and a dedicated single-mip UNORM export slot using the required usage flags.
- Copy each Godot render target into the slot on the GPU, export allocation and timeline semaphore handles, release to the external queue family, reacquire before reuse, and keep the producer slot alive until completion.
- Select the RADV `vulkan` backend on AMD and the published `nvenc` backend on NVIDIA. Add a DMA-BUF path for VA-API when the Godot device cannot share Vulkan handles.
- Reuse and generalise the existing `carla/bridge` slot ring, C ABI, demand parking, and SD/HD publisher instead of creating a second GPU bridge. Limit new code to the Godot-side copy and handle export plus backend selection.
- Fail the quest with recorded evidence if Godot cannot expose the required synchronization. Do not copy private `moq-video` code into the demo.
- Measure one frame, then the maximum concurrent encoder budget beside the
  spike's generated stand-in yard or the completed 16-agent scene. Define a
  shared-camera, lower-rendition, or spectator fallback when NVIDIA demand
  exceeds the host's encoder budget.

## Hosts

- linux - Godot Vulkan and `moq-video` bridge
- x86_64 - Vulkan external-memory ABI checks

## Related

- [Fleet engine spike decision](/docs/fleet-engine-spike.md)
- [CARLA GPU bridge and demand model](/carla/README.md)
