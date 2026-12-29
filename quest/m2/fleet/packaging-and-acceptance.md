# [S] Pin fleet Nix/container packaging and run dual-GPU 16-agent acceptance

## Goal

Reproducibly package the Godot 4 fleet simulator (pinned Nix flake inputs + clean headless container recipe + `just fleet` dev/service recipes), verify the asset license manifest, and run the identical deterministic 16-agent, 32-camera acceptance benchmark on both AMD RADV (`desktop`) and NVIDIA NVENC, publishing the measured FPS, VRAM, capture-to-MoQ latency, and encoder-capacity limits in `fleet/README.md` before promoting `fleet/` as a CARLA replacement.

## Plan

Implementation guidance:
- Pin the patched Godot 4 build from `fleet/build/`, Weston/headless Vulkan runtime, and bridge build dependencies in `flake.nix` (or a clean reproducible Containerfile) so a fresh checkout builds and passes a clean headless smoke test without relying on ambient host packages or unpatched stock Godot.
- Audit `fleet/sim/ASSETS.md` to confirm every bundled or fetched 3D model and texture has an explicit, compatible open license (CC0 / MIT / CC-BY with attribution).
- Run the exact same 16-agent (cars + drones + wheeled robots), 32 on-demand camera deterministic scenario end-to-end through `shared/gpu-bridge` + `fleet/sim` + `fleet/worker` + local `moq-relay` on both:
  1. AMD RADV / VA-API (`desktop`), and
  2. NVIDIA Vulkan / NVENC (recording any shared-host VRAM caveat honestly).
- Verify live end-to-end teleoperation through the real `fleet/sim` ↔ `fleet/worker` NDJSON IPC socket and `@moq/demo-fleet` for each agent kind (`car`, `robot`, `drone`): exclusive takeover, command mapping and `cmd_seq` RTT echo, 1 s watchdog handback, worker-disconnect auto-release back to autonomy, `estop`, `respawn`, and zero-viewer park/wake.
- Publish measured steady-state FPS (p50/p95/p99), CPU%, GPU%, VRAM, glass-to-glass / capture-to-MoQ latency, idle power/CPU (0 subscribers), and measured encoder saturation / graceful fallback behavior in `fleet/README.md` and link `fleet/` from root `README.md`.

## Hosts

- linux - requires Linux Vulkan GPU hosts (AMD RADV and NVIDIA NVENC) for dual-GPU acceptance measurements

## Required

- [Build realistic Godot 4 PBR fleet scene with 16+ cars, drones, and robots](/quest/m2/fleet/scene.md) - provides the realistic 16-agent PBR scene and asset manifest
- [Build Rust fleet teleop relay worker](/quest/m2/fleet/worker.md) - provides the MoQ relay worker exercised in acceptance
- [Build embeddable @moq/demo-fleet web player](/quest/m2/fleet/web.md) - provides the `@moq/demo-fleet` browser player exercised in acceptance

## Closes

- [#21](https://github.com/moq-dev/demos/issues/21)
