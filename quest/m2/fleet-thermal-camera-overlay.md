# [M] Add on-demand Thermal IR camera track and RGB/Thermal overlay to Fleet

## Goal

Add a second hardware-encoded, on-demand MoQ video track (`fleet/{agentId}/thermal.hang`) to Fleet drones (and select cars) rendered with a lightweight FLIR-style false-color thermal look in Godot, and wire it into `<moq-fleet>`'s Track Layer Switcher with synchronized **Blend overlay**, **Split-screen wipe**, and **Thermal solo** modes—proving multi-track synchronized MoQ video delivery with zero GPU cost while unchecked.

## Plan

Settled decisions (2026-12-31, maintainer `/quest-plan` Fleet multi-sensor review):
- ✅ Publish Thermal IR as a separate on-demand `.hang` MoQ video track (`fleet/{agentId}/thermal.hang`) rather than swapping a shader inside `front.hang` (rejected: swapping shaders in-place cannot blend or split-screen wipe RGB and Thermal side-by-side, and misses showcasing MoQ's synchronized multi-track video delivery).
- ✅ Put `thermal` on all 5 drones (`drone-01`..`drone-05`) and two cars (`car-01`, `car-02`), gated strictly by `gpu-bridge` admission (`UPDATE_DISABLED` / zero encode until a viewer toggles Thermal on) and sharing the exact chase-camera transform and FOV of `front` so RGB and Thermal align pixel-for-pixel.

Implementation guidance:
- **Lightweight Thermal IR rendering (`fleet/sim/fleet_simulator.gd`):**
  - Register a second `SubViewport` pair (`sd` + `hd`) named `{agentId}/thermal` with `FleetBridge` on thermal-equipped agents (`drone-01`..`drone-05`, `car-01`, `car-02`), declared in their per-agent `cameras: ["front", "thermal"]` list from `/quest/m2/fleet-sensor-tracks-and-lidar.md`.
  - Keep thermal viewports strictly `UPDATE_DISABLED` whenever `camera_wanted() == 0` or the world is parked.
  - Render a convincing, low-GPU ironbow / white-hot FLIR look: tag heat sources (vehicle engine hoods/exhausts, robot battery/motor decks, drone motors/chassis, yard lamp fixtures, warehouse HVAC/bay doors) using Godot visual layers / emissive heat-signature proxy meshes visible only on the thermal camera's `cull_mask` (plus a cheap post-process screen-space ironbow palette remap shader on the thermal camera, with shadows disabled on the thermal viewport so it stays far cheaper than the RGB pass).
  - Sync the thermal `Camera3D` to the exact same chase-camera transform and FOV as `front` every tick so RGB and Thermal register cleanly with zero parallax offset.
- **Worker & GPU admission (`fleet/worker/`):**
  - Route `{agentId}/thermal` through the existing `Camera` / `Admission` / `FLEET_ENCODER_PAIRS` machinery with zero special cases: when a viewer enables Thermal on `drone-01`, both `front` and `thermal` demand independently; under `FLEET_ENCODER_PAIRS=2` on `nixos` (while CARLA still shares the card), one viewer watching RGB + Thermal on one drone uses 2 encoder pairs cleanly, and if capacity is full, `thermal` reports `video_state: "unavailable"` in `fleet/status` without disrupting `front`.
- **Synchronized RGB + Thermal viewer (`fleet/web/`):**
  - Add a secondary `Watch.Player` in `FleetController` (borrowing the same `Moq.Connection`, `enabled: false` by default) that subscribes to `fleet/{agentId}/thermal.hang` **only** when the viewer enables the `Thermal` layer on a thermal-equipped agent, and unsubscribes immediately when toggled off, switching to a non-thermal agent, hiding/pausing, or closing.
  - Support three modes in the Track Layer Switcher when Thermal is enabled:
    - **Blend overlay** (default ~65% alpha over the RGB canvas with a compact opacity slider).
    - **Split-screen wipe** (draggable vertical divider comparing RGB left vs Thermal right in real time).
    - **Thermal solo** (100% Thermal view; automatically disables the `front` RGB `Watch.Player` so RGB bitrate drops to `0 kbps` and frees an encoder pair!).
  - Display independent live `kbps`, rendition (`HD`/`SD`), and `unavailable` status for `RGB` and `Thermal` in the Track Layer Switcher. Keep the opacity/wipe control inside the `"Layers"` popover on 320–390 px compact touch layouts.
- **Visual, GPU & mechanical verification:**
  - Add a thermal capture (`drone_thermal_pov.svg`) to `--capture-dir` and `fleet/sim/VISUAL_REVIEW.md`.
  - Extend `fleet/sim/tests/sanity.gd`, `fleet/worker` unit tests, and `fleet/web` unit + layout tests to prove: zero thermal render/subscription while toggled off; graceful `unavailable` state under tight encoder capacity; solo Thermal unsubscribing RGB; clean teardown on agent switch/hide.
  - Extend `fleet/web/smoke.ts` and `fleet/web/remote-smoke.ts` to toggle Thermal on `drone-01` and verify live video frames arrive alongside RGB.
  - Run same-host before/after `just fleet acceptance` on AMD (and on `nixos` after stopping `fleet-worker.service` and restarting it afterwards) verifying zero regression when Thermal is off and smooth 30 fps when RGB + Thermal stream together.

Verification when executing:
- Run `just ci`, `just fleet-headless`, `just fleet-layout-smoke`, `just check-pack-consumer`, `just fleet-smoke`, and `just fleet acceptance` on a Linux GPU host.

## Hosts

- linux - requires a Linux GPU host to render Forward+ thermal captures, verify dual-track GPU encoding, and run `just fleet-smoke` / `just fleet acceptance`

## Required

- [Upgrade Fleet yard visuals, materials, and agent liveries within the GPU budget](/quest/m2/fleet-visual-overhaul.md) - establishes the upgraded yard/vehicle geometry and GPU baseline before adding thermal viewports
- [Add per-agent MoQ LiDAR point-cloud and path/proximity overlay tracks to Fleet](/quest/m2/fleet-sensor-tracks-and-lidar.md) - introduces per-agent camera manifests and the Track Layer Switcher UI

## Related

- [Retire CARLA, delete v1 FFI shim, and merge shared/gpu-bridge into root workspace](/quest/m2/retire-carla.md) - Fleet polish & cutover milestone
