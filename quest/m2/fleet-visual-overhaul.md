# [M] Upgrade Fleet yard visuals, materials, and agent liveries within the GPU budget

## Goal

Dramatically upgrade the look of the Fleet Godot 4 yard and agents—replacing flat untextured primitive boxes and an empty void perimeter with textured PBR surfaces, rich yard dressing, distinct per-agent liveries/lighting, and a calibrated top-down aerial map—while keeping GPU utilization, VRAM, and p95/p99 encode latency at or below the current acceptance baseline.

## Plan

Settled decisions (2026-12-31, maintainer `/quest-plan` Fleet review):
- ✅ Reclaim wasted GPU budget first (remove volumetric fog and the 4 shadow-casting `OmniLight3D` cubemaps, and batch repeated props via `MultiMeshInstance3D`) so visual richness produces a net-neutral or lower GPU cost across 16 simultaneous viewports (rejected: adding heavy post-processing, SSR, SDFGI, or multiple shadow-casting local lights that break 30 fps on shared NVIDIA or 16-agent AMD).
- ✅ Generate a calibrated top-down orthographic yard image (`yard_aerial.webp` + exact world-metre bbox JSON) from the same Godot scene via `--capture-dir` so the MoQ web minimap matches the 3D yard pixel-for-pixel without manual art maintenance.

Implementation guidance:
- **Reclaim GPU headroom (`fleet/sim/fleet_simulator.gd`):**
  - Turn off `environment.volumetric_fog_enabled` (`fleet_simulator.gd:122`) and replace it with cheap distance fog (`fog_enabled = true`, aerial perspective tuned for depth without 3D froxel passes).
  - Disable `shadow_enabled` on the four `OmniLight3D` yard lamps (`fleet_simulator.gd:218`); verify/profile whether script-created `SubViewport`s already skip positional shadows by default (`positional_shadow_atlas_size`) before counting that removal as reclaimed GPU budget, and measure real before/after frame cost on one agent viewport. Keep emissive lamp fixtures + inexpensive non-shadow fill, and rely on a single crisp golden-hour `DirectionalLight3D` with tight 2–3 cascade splits, clean shadow bias, and ACES tonemapping.
  - Batch repeated static props (bollards, pallets, crates, road dashes, fence posts, curbs, perimeter trees/shrubs) using `MultiMeshInstance3D` to keep per-viewport draw calls minimal.
- **High-impact, low-GPU surface & scene upgrades (`fleet/sim/`):**
  - Add lightweight deterministic procedural PBR textures (or compact audited CC0/MIT textures recorded in `fleet/sim/ASSETS.md`) with albedo + roughness + normal maps for weathered asphalt, brushed concrete apron with expansion joints, corrugated metal warehouse siding & shipping containers, wood grain crates/pallets, and crisp road markings (crosswalks, lane arrows, numbered loading bays `BAY 1`–`BAY 4`, hatched no-parking zones).
  - Eliminate the floating-slab void: extend surrounding terrain/apron skirt beyond the yard bounds, add raised concrete curbs, perimeter fencing, warehouse bay canopies/dock doors/signage/rooftop HVAC units, pallet racks, safety cones, and low-poly background trees/distant industrial skyline silhouettes.
  - Give agents unmistakable visual identity and polish: distinct per-agent color liveries and ID markings/stripes across the 6 cars, 5 robots, and 5 drones; emissive headlights, brake/taillights, robot chassis LEDs, and drone nav lights; and cheap contact-shadow decals under ground agents for grounding even at steep chase-camera angles.
- **Top-down orthographic aerial capture (`fleet/sim/fleet_simulator.gd`, `fleet/sim/VISUAL_REVIEW.md`):**
  - Add an orthographic top-down camera pass to `--capture-dir` outputting a calibrated aerial image + world-metre bounds JSON matching `fleet/sim/yard_layout.json` for `fleet/web/`'s MoQ minimap. **Hide all 16 agents (plus their contact shadows and beacons) during the orthographic aerial pass** so no frozen ghost vehicles are baked into the map background.
  - Re-capture and update `fleet/sim/VISUAL_REVIEW.md` and `fleet/sim/visual-review/*.svg` (with chase-cam `car_pov`, `robot_pov`, `drone_pov`, `robot_side`, `yard_overview`, and empty-yard top-down aerial views) and update `fleet/sim/ASSETS.md` if any new external assets are added (`fleet/sim/tests/contract_test.py` validates `ASSETS.md`).
- **GPU & visual verification:**
  - Compare before/after `just fleet acceptance` on the same Linux GPU host: on AMD (`desktop`, 16 agents / 32 cameras), hold `>= 29.5 fps` with GPU %, VRAM, and p95/p99 latency within normal run-to-run variance of the baseline; on `nixos` (`FLEET_ENCODER_PAIRS=2`), **stop `fleet-worker.service` before running `just fleet acceptance` and restart it afterwards** so the benchmark does not contend with the live production worker or starve CARLA.

Verification when executing:
- Run `just ci`, `just fleet-headless`, `just fleet-smoke`, and `just fleet acceptance` on a Linux GPU host.

## Hosts

- linux - requires a Linux GPU host to render Forward+ captures, inspect visual quality, and run `just fleet acceptance`

## Required

- [Add Fleet yard collisions, smooth physics, chase cameras, and calm routes](/quest/m2/fleet-physics-collision-and-autonomy.md) - establishes `yard_layout.json`, obstacle placement, and chase camera framing before upgrading materials and baking the aerial map

## Related

- [Build MoQ Fleet minimap, live pilot presence, and Midnight Tide teleop UI](/quest/m2/fleet-minimap-and-ui-redesign.md) - displays the calibrated orthographic yard map under live MoQ poses
- [Retire CARLA, delete v1 FFI shim, and merge shared/gpu-bridge into root workspace](/quest/m2/retire-carla.md) - waits on Fleet polish and `moq-dev/moq.dev#455`
