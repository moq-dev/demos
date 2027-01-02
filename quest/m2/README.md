# m2: CARLA cutover, physics-limit hot paths, and 0.23 shim deletions

## Goal

Complete the CARLA → Fleet cutover (unlist CARLA ahead of `moq-dev/moq.dev#505`, update `nixos` for LiDAR, retire `carla/` + unify `shared/gpu-bridge` into the root Cargo workspace, then clean up Fleet's `gpu-bridge` IPC without v1 compat code); close verified correctness, security, and CI/release gaps across Fleet, Hang `?watch`, Boy/Voice, `@moq/demo-ui`, hooks, and invariants; push active demos and CI to hardware/physics limits; and finish the upstream-gated `demo/tos.hang` cutover, Voice/Hang rate caps, and `@moq/*` `0.23` / `moq-video` `0.23` shim deletions once their external waits clear.
