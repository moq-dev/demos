# [M] Bridge Godot Vulkan frames into published moq-video

## Goal

Prove that a Godot `SubViewport` frame can reach the public `moq-video` Vulkan or DMA-BUF surface contract without CPU pixel readback, then publish an on-demand SD and HD H.264 ladder with correct lifetime and synchronization handling.

## Plan

- Start with the public `frame::vulkan::Slot` contract and a dedicated single-mip UNORM export slot using the required usage flags.
- Copy each Godot render target into the slot on the GPU, export allocation and timeline semaphore handles, release to the external queue family, reacquire before reuse, and keep the producer slot alive until completion.
- Select the RADV `vulkan` backend on AMD and the published `nvenc` backend on NVIDIA. Add a DMA-BUF path for VA-API when the Godot device cannot share Vulkan handles.
- Fail the quest with recorded evidence if Godot cannot expose the required synchronization. Do not copy private `moq-video` code into the demo.
- Measure one frame, then 32 concurrent camera encoders beside the 16-agent scene before declaring the bridge ready.

## Hosts

- linux - Godot Vulkan and `moq-video` bridge
- x86_64 - Vulkan external-memory ABI checks

## Related

- [Fleet engine spike decision](/docs/fleet-engine-spike.md)
