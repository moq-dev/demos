# [S] Spike Godot 4 vs Bevy+Rapier for the CARLA fleet replacement

## Goal

Produce an evidence-backed engine decision—Godot 4 (headless Vulkan) vs Bevy + Rapier3D (pure Rust)—for a realistic, high-performance multi-robot, drone, and vehicle fleet teleoperation simulator that replaces CARLA/UE4.26, and file the settled `m2` implementation quests once the winner is clear.

## Plan

Decided 2026-12-27 (maintainer, `/quest-plan`):
- ✅ Run a short `[S]` benchmark and prototype spike comparing Godot 4 vs Bevy+Rapier before committing the full fleet simulator epic (rejected: committing immediately to Godot 4 or Bevy without measuring GPU encode integration, PBR realism, and multi-agent performance).
- Target vision from `VISION.md` and `moq.pro`: realistic-looking 3D environment with **many** simultaneously simulated autonomous/teleoperable agents (wheeled robots, drones, and vehicles) that anonymous visitors can monitor on a live fleet map/grid and take over remotely from `moq.pro` / `moq.dev` / `kixel.ai` ("Fly a drone in Tokyo from São Paulo"), keeping CARLA in appliance mode until replaced.

Spike rubric (build small throwaway headless prototypes in `.tmp/` or a throwaway branch and measure on the NVIDIA workstation):
1. **Multi-agent performance:** 16+ simultaneous active agents (mix of cars, quadcopter drones, and ground robots) with physics + autonomous patrol/navigation + on-demand multi-camera rendering (idle cameras render 0 frames, active agents render `sd` 240p + `hd` 720p). Record CPU%, GPU%, VRAM, and steady frame pacing at 30–60 fps.
2. **Zero-copy GPU encode via `moq-video`:** Verify clean Vulkan/DMABUF or CUDA interop into published `moq-video` without CPU readback, measuring capture-to-publish latency.
3. **Visual realism & asset pipeline:** Test open-licensed PBR glTF/3D city + warehouse environments and lighting/shadows so the result looks credibly realistic (comparable to CARLA, not untextured primitives).
4. **Packaging & developer ergonomics:** Measure clean headless build time, Nix/container reproducibility, and how cleanly it integrates with published Rust `moq-net`/`moq-video`/`moq-json` (and whether a GDExtension/C bridge is needed vs direct Rust).

Deliverable:
- Record benchmark numbers and recommendation in the PR; if one option clearly dominates, file the split `m2/fleet/` implementation quests in the follow-up plan (or leave a concise `Maintainer:` decision if tradeoffs are close).

## Hosts

- linux - requires an NVIDIA Vulkan host to benchmark headless GPU rendering and zero-copy `moq-video` encoding

## Related

- [Standardize embeddable front-page demo surfaces](/quest/m1/front-page-embeds.md)
- [Build `moq-pointcloud` dynamic LiDAR/RGB-D spatial-tile producer](/quest/m2/pointcloud/producer.md)
