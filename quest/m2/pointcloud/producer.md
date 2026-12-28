# [M] Build moq-pointcloud dynamic LiDAR/RGB-D spatial-tile producer

## Goal

A standalone Rust producer (`pointcloud/rs`, binary `moq-pointcloud`) publishes a live animated 3D robotics/warehouse-and-vehicles point-cloud scene over published `moq-net` and `moq-json` following the shared contract in `/quest/m2/pointcloud/README.md`, generating and publishing each spatial tile track *only* while at least one viewer subscribes to it and sleeping completely when nobody watches.

## Plan

Decided 2026-12-27 (maintainer, `/quest-plan`):
- ✅ Stream live dynamic point clouds (animated robotics/LiDAR + RGB-D scene) split into 2D spatial grid tiles and `coarse`/`fine` LOD tracks rather than server-rendering video frames, so each viewer renders locally at native framerate and pulls only what is inside its camera frustum.

Implementation guidance:
- Add `pointcloud/rs` to the root Cargo workspace (`Cargo.toml`), depending only on published `moq-net`, `moq-tokio`, and `moq-json` crates (no `moq` path hacks).
- Implement the exact wire contract in `/quest/m2/pointcloud/README.md` (default `--broadcast pointcloud/warehouse`, `manifest` JSON snapshot track with explicit AABBs and `tile/{x}/{y}/{lod}` track names, and version-1 little-endian quantized `XYZ+RGBI` single-frame groups) and document it in `pointcloud/README.md`.
- **Demand-driven execution:**
  - Watch `moq_net::track::Demand` on every tile track; only simulate/pack points for wanted `(tile, lod)` tracks, and park the simulation loop completely when zero tile tracks are demanded (mirroring `boy/rs` and `world/rs`).
- **Scene content:**
  - Synthesize a realistic-feeling live scene with recognizable 3D structure (warehouse bays/roadway geometry, rotating LiDAR scan rings, moving autonomous carts/drones/vehicles with colorized depth/intensity) so even coarse tiles look immediately compelling and moving objects prove it is live, not a static file.
- Include unit tests covering tile quantization round-trip, AABB assignment, binary header/record encoding, demand-driven sleep/wake, and manifest serialization, plus a `just pointcloud-producer` recipe.

## Related

- [Build moq-pointcloud client-rendered WebGL2/WebGPU viewer](/quest/m2/pointcloud/viewer.md)
- [Spike Godot 4 vs Bevy+Rapier for the CARLA fleet replacement](/quest/m1/fleet-engine-spike.md)
