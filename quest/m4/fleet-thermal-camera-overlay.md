# [M] Add on-demand Thermal IR camera track and RGB/Thermal overlay to Fleet

## Goal

Add a second hardware-encoded, on-demand MoQ video track (`fleet/{agentId}/thermal.hang`) to Fleet drones (and select cars) rendered with a lightweight FLIR-style false-color thermal look in Godot, and wire it into `<moq-fleet>`'s Track Layer Switcher with synchronized **Blend overlay**, **Split-screen wipe**, and **Thermal solo** modes—proving multi-track synchronized MoQ video delivery with zero GPU cost while unchecked.

## Plan

Settled decisions (2026-12-31, maintainer `/quest-plan` Fleet multi-sensor review; rescheduled 2027-01-01, maintainer `/quest-plan` vision backlog audit):
- ✅ Move Thermal IR to `m4` and require [retire-carla.md](/quest/m2/retire-carla.md) before starting—adding 7 dual-rendition (14 encoder-session) hardware-encoded thermal streams cannot be demonstrated on `nixos` while CARLA caps `FLEET_ENCODER_PAIRS=2` and belongs after solo NVIDIA headroom is measured (rejected: dropping Thermal IR entirely; keeping it in `m2` ahead of CARLA retirement).
- ✅ Publish Thermal IR as a separate on-demand `.hang` MoQ video track (`fleet/{agentId}/thermal.hang`) rather than swapping a shader inside `front.hang` (rejected: swapping shaders in-place cannot blend or split-screen wipe RGB and Thermal side-by-side, and misses showcasing MoQ's synchronized multi-track video delivery).
- ✅ Put `thermal` on all 5 drones (`drone-01`..`drone-05`) and two cars (`car-01`, `car-02`), gated strictly by `gpu-bridge` admission (`UPDATE_DISABLED` / zero encode until a viewer toggles Thermal on) and sharing the exact chase-camera transform and FOV of `front` so RGB and Thermal align pixel-for-pixel.

Implementation guidance:
- **Lightweight Thermal IR rendering (`fleet/sim/fleet_simulator.gd`, `fleet/sim/README.md`):**
  - Register a second `SubViewport` pair (`sd` + `hd`) named `{agentId}/thermal` with `FleetBridge` on thermal-equipped agents (`drone-01`..`drone-05`, `car-01`, `car-02`), declared in their per-agent `cameras: ["front", "thermal"]` list from `/quest/m2/fleet-sensor-tracks-and-lidar.md`.
  - Derive the default `--encoder-pairs` (`fleet/sim/fleet_simulator.gd:56-57`) from the total number of declared cameras (14 `front` + 7 `thermal` = 21) instead of `agents.size()` (16), and update `fleet/sim/README.md:28`.
  - Keep thermal viewports strictly `UPDATE_DISABLED` whenever `camera_wanted() == 0` or the world is parked.
  - Render a convincing, low-GPU ironbow / white-hot FLIR look: tag heat sources (vehicle engine hoods/exhausts, robot battery/motor decks, drone motors/chassis, yard lamp fixtures, warehouse HVAC/bay doors) using Godot visual layers / emissive heat-signature proxy meshes visible only on the thermal camera's `cull_mask` (plus a cheap post-process screen-space ironbow palette remap shader on the thermal camera, with shadows disabled on the thermal viewport so it stays far cheaper than the RGB pass).
  - Sync the thermal `Camera3D` to the exact same chase-camera transform and FOV as `front` every tick so RGB and Thermal register cleanly with zero parallax offset.
- **Worker & GPU admission priority (`fleet/worker/`):**
  - Route `{agentId}/thermal` through the agent's shared per-agent `Timebase` (established in `/quest/m2/fleet-sensor-tracks-and-lidar.md`) so `front.hang` and `thermal.hang` share one shifted capture-timestamp domain across park/wake cycles, and through `Camera` / `Admission` / `FLEET_ENCODER_PAIRS` **with explicit primary-camera priority**: because `shared/gpu-bridge/src/capacity.rs` allocates encoder permits FCFS, `fleet/worker` must withhold or drop optional `thermal` demand whenever any demanded `front` camera is downgraded (`sd_fallback`) or `unavailable` (reporting `thermal` as `unavailable` in `fleet/status` until all demanded `front` cameras are satisfied). This guarantees an optional Thermal overlay can never starve another viewer's primary `front` camera under tight `FLEET_ENCODER_PAIRS`.
- **Synchronized RGB + Thermal compositing (`fleet/web/`):**
  - Decode `fleet/{agentId}/thermal.hang` **only** when the viewer enables the `Thermal` layer on a thermal-equipped agent (borrowing the same `Moq.Connection`), unsubscribing immediately when toggled off, switching to a non-thermal agent, hiding/pausing, or closing.
  - For **Blend overlay** and **Split-screen wipe**, do not paint two independent `Watch.Player` `delay: "instant"` loops (which drift by several frames on moving drones): read decoded `VideoFrame`s from `Watch.Video.Decoder` (matching the pattern in `stage/web/src/video.ts`) and pair RGB + Thermal frames by capture timestamp before compositing onto the canvas.
  - Support three modes in the Track Layer Switcher when Thermal is enabled:
    - **Blend overlay** (default ~65% alpha over the RGB canvas with a compact opacity slider).
    - **Split-screen wipe** (draggable vertical divider comparing RGB left vs Thermal right in real time).
    - **Thermal solo** (100% Thermal view; automatically unsubscribes `front` RGB so RGB bitrate drops to `0 kbps` and frees an encoder pair!).
  - Display independent live `kbps`, rendition (`HD`/`SD`), and `unavailable` status for `RGB` and `Thermal` in the Track Layer Switcher. Keep the opacity/wipe control inside the `"Layers"` popover on 320–390 px compact touch layouts.
- **Visual, GPU & mechanical verification:**
  - Add a thermal capture (`drone_thermal_pov.svg`) to `--capture-dir` and `fleet/sim/VISUAL_REVIEW.md`.
  - Extend `fleet/sim/tests/sanity.gd`, `fleet/worker` unit tests, and `fleet/web` unit + layout tests to prove: zero thermal render/subscription while toggled off; primary `front` camera arriving after `thermal` preempts/reclaims encoder capacity cleanly; timestamp-paired compositing stays aligned when one track is delayed; solo Thermal unsubscribes RGB; clean teardown on agent switch/hide.
  - Extend `fleet/web/smoke.ts` and `fleet/web/remote-smoke.ts` to toggle Thermal on `drone-01` and verify live composited frames arrive alongside RGB.
  - Run same-host before/after `just fleet acceptance` on AMD (and on `nixos` after stopping `fleet-worker.service` and restarting it afterwards) verifying zero regression when Thermal is off and smooth 30 fps when RGB + Thermal stream together.

Verification when executing:
- Run `just ci`, `just fleet-headless`, `just fleet-layout-smoke`, `just check-pack-consumer`, `just fleet-smoke`, and `just fleet acceptance` on a Linux GPU host.

## Hosts

- linux - requires a Linux GPU host to render Forward+ thermal captures, verify dual-track GPU encoding, and run `just fleet-smoke` / `just fleet acceptance`

## Required

- [Add per-agent Fleet sensor manifests, on-demand LiDAR track, and LiDAR-only robots](/quest/m2/fleet-sensor-tracks-and-lidar.md) - introduces per-agent camera manifests and the Track Layer Switcher UI
- [Retire CARLA, delete v1 FFI shim, and merge shared/gpu-bridge into root workspace](/quest/m2/retire-carla.md) - frees `nixos` GPU capacity and establishes solo NVIDIA encoder headroom before adding 14 thermal encoder sessions

## Related

- [Add RGB+LiDAR projection, minimap sweep, and path/proximity overlay tracks to Fleet](/quest/m2/fleet-lidar-projection-and-path-overlays.md) - sibling Fleet overlay layer in the same Track Layer Switcher
