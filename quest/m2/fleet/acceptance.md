# [M] Validate fleet packaging and cross-GPU acceptance

## Goal

Ship a clean Nix and container smoke path for the fleet and record a reproducible 16-agent acceptance run on both the AMD VA-API desktop and the NVIDIA NVENC host.

## Plan

- Pin Godot, Weston, Mesa, Vulkan tools, and the bridge build inputs in the repository's reproducible development path.
- Include the PBR asset license manifest and reject an asset bundle that cannot be rebuilt from the documented inputs.
- Run 16 agents with 32 on-demand cameras, 30 Hz fixed physics, the complete H.264 ladder, and the measured encoder budget. Record frame pacing, CPU, GPU, VRAM, encode latency, dropped frames, and the fallback when encoder demand exceeds that budget.
- Exercise RADV plus the `vulkan` backend and NVIDIA plus `nvenc` separately. Treat VA-API as a zero-copy path only when DMA-BUF import is proven and no CPU fallback occurs. Include the Godot Vulkan handoff and a PipeWire or DMA-BUF capture-to-MoQ latency measurement.
- Keep the acceptance run read-only and delete all throwaway artifacts after the results are recorded.

## Hosts

- linux - AMD Radeon RX 9070 and VA-API acceptance
- x86_64 - NVIDIA RTX 3070 Ti and NVENC acceptance
- nix - reproducible build and container checks

## Waiting

- moq-dev/demos: `/quest/m2/fleet/bridge.md`, `/quest/m2/fleet/scene.md`, and
  `/quest/m2/fleet/teleop.md` - the handoff, final scene, and demand path must be
  complete before this cross-GPU acceptance run. Check all three quests'
  recorded evidence.

## Related

- [Fleet engine spike decision](/docs/fleet-engine-spike.md)
