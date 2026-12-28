# [M] Build moq-pointcloud dynamic LiDAR/RGB-D spatial-tile producer

## Goal

A standalone Rust producer (`pointcloud/rs`, binary `moq-pointcloud`) publishes a live animated 3D robotics/warehouse-and-vehicles point-cloud scene over published `moq-net` and `moq-json` as spatial tile tracks at multiple LODs (`coarse`, `fine`), generating and publishing each tile track *only* while at least one viewer subscribes to it and sleeping completely when nobody watches.

## Plan

Decided 2026-12-27 (maintainer, `/quest-plan`):
- ✅ Stream live dynamic point clouds (animated robotics/LiDAR + RGB-D scene) split into spatial tiles and LOD tracks rather than server-rendering video frames, so each viewer renders locally at native framerate and pulls only what is inside its camera frustum.

Implementation guidance:
- Add `pointcloud/rs` to the root Cargo workspace (`Cargo.toml`), depending only on published `moq-net`, `moq-tokio`, and `moq-json` crates (no `moq` path hacks).
- **Wire contract (document in `pointcloud/README.md`):**
  - Broadcast path (default `pointcloud.hang` or `pointcloud/warehouse`, configurable via `--broadcast`).
  - `manifest` JSON snapshot track (`moq-json`): world bounds, spatial tile grid/octree layout (tile IDs + AABBs), available LOD levels (`coarse`, `fine`) and their track names (`tile/{x}/{y}/{lod}`), target Hz, and point quantization scale/origin.
  - Per-tile binary tracks (`tile/{x}/{y}/{lod}`): one MoQ group per tick/keyframe with quantized `XYZ + RGB` (e.g. 16-bit local positions + RGB8, optionally zstd/deflate or compact delta-free frames so any dropped tick recovers immediately at the next group with zero head-of-line blocking).
- **Demand-driven execution:**
  - Watch `moq_net::track::Demand` on every tile track; only rasterize/simulate points for wanted tiles, and park the simulation loop completely when zero tile tracks are demanded (mirroring `boy/rs` and `world/rs`).
- **Scene content:**
  - Synthesize a realistic-feeling live scene with recognizable 3D structure (warehouse/roadway geometry, rotating LiDAR scan rings, moving autonomous carts/drones/vehicles with colorized depth/intensity) so even a single coarse tile looks immediately compelling and moving objects prove it is live, not a static file.
- Include unit tests covering tile quantization round-trip, AABB assignment, demand-driven sleep/wake, and manifest serialization, plus a `just pointcloud-producer` recipe.

## Related

- [Build `<moq-pointcloud>` client-rendered WebGL2/WebGPU viewer](/quest/m2/pointcloud/viewer.md)
- [Spike Godot 4 vs Bevy+Rapier for the CARLA fleet replacement](/quest/m1/fleet-engine-spike.md)
