# m2: Core hardening, bug-hunt rewrites & proofs, CARLA retirement, and upstream shim deletions

## Goal

Fix the verified bugs, fragile layers, and verification gaps across `shared/rs`, `@moq/demo-ui`, release/invariant/harness tooling, `fleet/` + `shared/gpu-bridge` (v2), `hang/`, `sites/`, `voice/`, `boy/`, and `world/`; polish Fleet to replace CARLA on `moq.dev` (full collisions, smooth physics & calm routes, chase cameras, visual overhaul within the GPU budget, 2D MoQ minimap, live pilot presence, Midnight Tide UI with kind icons, and E-Stop removal) and add on-demand multi-sensor MoQ overlay tracks (LiDAR-only robots, RGB+LiDAR fusion, Thermal IR camera overlay, and path/proximity overlays, retiring standalone `pointcloud/`); and finish the upstream-gated CARLA retirement, `demo/tos.hang` cutover, Voice/Hang rate caps, Hang `0.23` / `moq-video` `0.23` bumps, and shim deletions once their external waits clear.
