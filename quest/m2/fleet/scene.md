# [M] Build realistic Godot 4 PBR fleet scene with 16+ cars, drones, and robots

## Goal

A headless-capable Godot 4 Forward+ project (`fleet/sim`) runs 16+ simultaneously simulated mixed autonomous agents (cars, wheeled ground robots, and quadcopter drones) at a fixed 30 Hz physics/autonomy step inside a realistic, openly licensed PBR urban/warehouse yard with proper lighting and shadows, activating each agent's `sd`/`hd` `SubViewport` cameras strictly on demand via `shared/gpu-bridge`, with an asset license manifest and recorded visual review screenshots against the CARLA realism bar.

## Plan

Implementation guidance:
- Replace the spike's colored box stand-ins with openly licensed (CC0 / MIT / CC-BY) PBR glTF 2.0 assets for:
  - Vehicles (trucks/vans/cars with steering wheels/lights),
  - Wheeled warehouse/delivery ground robots,
  - Quadcopter drones (with spinning rotors and gimbal camera mount),
  - Realistic yard/roadway/warehouse environment (asphalt, lane markings, loading bays, signage, sky/IBL lighting, shadows).
- Record every third-party asset's source URL, author, and license in `fleet/sim/ASSETS.md` (keeping binary asset size lean and git-friendly or reproducibly fetched via pinned checksums).
- **Simulation & autonomy:**
  - Fixed 30 Hz step with deterministic autonomous patrol/waypoint routes (road lanes for cars, yard/warehouse lanes for wheeled robots, 3D altitude corridors for drones) plus simple obstacle/collision avoidance and automatic unstuck/respawn.
  - Accept external teleop commands per agent (`drive` for cars, differential `twist` for ground robots, 6-DoF/velocity+yaw for drones, plus `estop`/`respawn` and world park/wake) and emit 30 Hz pose/telemetry snapshots over the local Unix-socket NDJSON IPC protocol specified in [`quest/m2/fleet/README.md`](/quest/m2/fleet/README.md) (and documented in `fleet/README.md`), returning cleanly to autonomy when released.
  - Park physics/rendering cleanly when zero viewers or status subscribers are connected (mirroring `carla/sim`, `boy/rs`, and `pointcloud/rs`).
- **On-demand cameras:** Each agent exposes a front/gimbal camera (and optional overview/chase cam) whose `SubViewport` renders 0 frames until demanded by `shared/gpu-bridge`.
- Render and inspect real screenshots from multiple agents (car POV, drone aerial POV, robot POV, yard overview) to verify visual realism, and add automated scene/autonomy sanity checks runnable without a GUI.

## Required

- [Prove Godot 4 SubViewport zero-copy handoff to published moq-video](/quest/m2/fleet/bridge-gate.md) - the scene remains blocked until the documented Godot Vulkan synchronization boundary is available, so no simulator work may promote a CPU-readback or guessed-handle path.

## Related

- [moq-dev/demos#21](https://github.com/moq-dev/demos/issues/21) - fleet simulator implementation plan
- [Build Rust fleet teleop relay worker](/quest/m2/fleet/worker.md) - parallel worker speaking the same NDJSON IPC contract from `quest/m2/fleet/README.md`
- [Build embeddable @moq/demo-fleet web player](/quest/m2/fleet/web.md) - parallel browser player integrated in `packaging-and-acceptance.md`
