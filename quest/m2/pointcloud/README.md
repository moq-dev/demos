# Live streaming 3D point clouds over MoQ

## Goal

Demonstrate client-rendered live 3D spatial media over MoQ—keeping `world/` intact as the video-streamed world-model latency reference—by streaming dynamic robotics/LiDAR and RGB-D point clouds as spatial-tiled, multi-LOD MoQ tracks rendered locally on the viewer's GPU.

## Plan

Decided 2026-12-27 (maintainer, `/quest-plan`):
- ✅ Build a client-rendered live streaming dynamic 3D point-cloud demo (synthetic robotics/LiDAR + RGB-D scene with camera-frustum and distance-LOD tile pulls over MoQ) while keeping existing `world/` for video-streamed world models (rejected: replacing `world/`; building a static-only Gaussian splat viewer; building a voxel "MoQCraft" sandbox first). Why: live spatial point clouds directly showcase MoQ's pull-on-demand track model to robotics, autonomous-vehicle, and XR evaluators on `moq.pro`, `moq.dev`, and `kixel.ai`, and can later ingest real LiDAR feeds from the fleet simulator.
