# m2: CARLA cutover, audit follow-ups, Fleet LiDAR, and 0.23 shim deletions

## Goal

Complete the CARLA → Fleet cutover (deploy `#170`/`#173` to `nixos` and pass remote smoke, land Fleet's 2D MoQ minimap and Midnight Tide UI, release `@moq/demo-fleet` `0.3.0` to unblock `moq-dev/moq.dev#455`, retire `carla/` + unify `shared/gpu-bridge` into the root Cargo workspace, then clean up Fleet's `gpu-bridge` IPC without v1 compat code); clear the remaining 35h audit follow-ups (`NetworkStatsHud`, `demo.moq.dev` deploy/bundle, `ViewerFollower`/Boy/Voice runtime fixes, idle gamepad rAF/Fleet touch, CI/release/invariants); ship Fleet's split LiDAR and path/proximity overlay tracks and retire standalone `pointcloud/`; and finish the upstream-gated `demo/tos.hang` cutover, Voice/Hang rate caps, and `@moq/*` `0.23` / `moq-video` `0.23` shim deletions once their external waits clear.
