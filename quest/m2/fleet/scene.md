# [M] Build the Godot fleet scene and deterministic agent state

## Goal

Replace the spike's box stand-ins with a Godot 4 Forward+ fleet scene that loads licensed PBR glTF assets for wheeled robots, drones, and vehicles, simulates deterministic 30 Hz agent state, and exposes stable scene handles for the teleoperation and camera-demand layers.

## Plan

- Keep Godot as the renderer and scene runtime chosen by `/docs/fleet-engine-spike.md`.
- Load only assets with a checked-in license manifest and preserve a small generated yard for smoke tests.
- Run authoritative agent state at 30 Hz with interpolation for rendering, deterministic seeds, and an explicit idle state for agents without camera demand.
- Keep generic transport, media, and simulation helpers in published packages or upstream them to `moq-dev/moq`.
- Replace the spike's box agents with representative licensed meshes and record a visual review against the CARLA realism bar.

## Hosts

- linux - Godot Forward+ and Vulkan headless rendering
- nix - reproducible asset import and smoke checks

## Waiting

- moq-dev/demos: `/quest/m2/fleet/bridge.md` - the Godot render-target handoff must pass before
  this scene is accepted as the fleet runtime. Check the bridge quest's recorded
  Vulkan or DMA-BUF proof.

## Related

- [Fleet engine spike decision](/docs/fleet-engine-spike.md)
