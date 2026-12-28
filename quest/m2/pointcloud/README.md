# Live streaming 3D point clouds over MoQ

## Goal

Demonstrate client-rendered live 3D spatial media over MoQ—keeping `world/` intact as the video-streamed world-model latency reference—by streaming dynamic robotics/LiDAR and RGB-D point clouds as spatial-tiled, multi-LOD MoQ tracks rendered locally on the viewer's GPU.

## Plan

Decided 2026-12-27 (maintainer, `/quest-plan`):
- ✅ Build a client-rendered live streaming dynamic 3D point-cloud demo (synthetic robotics/LiDAR + RGB-D scene with camera-frustum and distance-LOD tile pulls over MoQ) while keeping existing `world/` for video-streamed world models (rejected: replacing `world/`; building a static-only Gaussian splat viewer; building a voxel "MoQCraft" sandbox first). Why: live spatial point clouds directly showcase MoQ's pull-on-demand track model to robotics, autonomous-vehicle, and XR evaluators on `moq.pro`, `moq.dev`, and `kixel.ai`, and can later ingest real LiDAR feeds from the fleet simulator.

### Shared Wire Contract (Producer & Viewer)

The producer (`pointcloud/rs`) and `viewer.md` build against this single contract, which `pointcloud/README.md` documents:

- **Default broadcast path:** `pointcloud/warehouse` (configurable via `--broadcast` / `broadcast` attribute).
- **`manifest` track (`moq-json` snapshot):**
  ```json
  {
    "version": 1,
    "bounds": { "min": [-24, 0, -24], "max": [24, 12, 24] },
    "targetHz": 20,
    "tiles": [
      {
        "id": "0:0",
        "min": [-24, 0, -24],
        "max": [-12, 12, -12],
        "lods": {
          "coarse": { "track": "tile/0/0/coarse", "maxPoints": 2048 },
          "fine": { "track": "tile/0/0/fine", "maxPoints": 16384 }
        }
      }
    ]
  }
  ```
  Each tile explicitly carries its `min`/`max` AABB (metres, Y-up) and opaque `track` name per LOD (`coarse`, `fine`) on a 2D spatial grid (e.g. 4×4 tiles covering the scene), so the viewer never guesses track naming conventions.
- **Per-tile binary track (`tile/{x}/{y}/{lod}`):**
  - One MoQ group per tick (single-frame group, delta-free, so a dropped or superseded tick skips cleanly with zero head-of-line blocking).
  - Little-endian binary frame layout:
    - `u8` version (`1`), `u8` flags (`0` = raw), `u16` reserved (`0`), `u32` point count `N`, `u64` timestamp_us
    - `N` tightly packed 10-byte point records: `u16 x`, `u16 y`, `u16 z` (quantized linearly over the tile's `min..max` AABB: `0..=65535`), `u8 r`, `u8 g`, `u8 b`, `u8 intensity` (used for LiDAR/highlight shading).
