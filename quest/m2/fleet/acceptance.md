# [M] Validate fleet packaging and cross-GPU acceptance

## Goal

Ship a clean Nix and container smoke path for the fleet and record a reproducible 16-agent acceptance run on both the AMD VA-API desktop and the NVIDIA NVENC host.

## Plan

- Pin Godot, Weston, Mesa, Vulkan tools, and the bridge build inputs in the repository's reproducible development path.
- Include the PBR asset license manifest and reject an asset bundle that cannot be rebuilt from the documented inputs.
- Run 16 agents with 32 on-demand cameras, 30 Hz fixed physics, the complete H.264 ladder, and concurrent encoders. Record frame pacing, CPU, GPU, VRAM, encode latency, and dropped frames.
- Exercise RADV plus VA-API and NVIDIA plus NVENC separately. Include the Godot Vulkan handoff and a PipeWire or DMA-BUF capture-to-MoQ latency measurement.
- Keep the acceptance run read-only and delete all throwaway artifacts after the results are recorded.

## Hosts

- linux - AMD Radeon RX 9070 and VA-API acceptance
- x86_64 - NVIDIA RTX 3070 Ti and NVENC acceptance
- nix - reproducible build and container checks

## Related

- [Fleet engine spike decision](/docs/fleet-engine-spike.md)
