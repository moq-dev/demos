# m2: CARLA cutover, physics-limit hot paths, and 0.23 shim deletions

## Goal

Complete the CARLA → Fleet cutover (release the Fleet swap to production moq.dev in `moq-dev/moq.dev#505`, update `nixos` for LiDAR, retire `carla/` + unify `shared/gpu-bridge` into the root Cargo workspace, then clean up Fleet's `gpu-bridge` IPC without v1 compat code); eliminate root-cause performance crutches across active demos and CI (Boy A/V drift and media/status/web hot paths, Fleet C++ LiDAR, Godot parking/rendering, bridge/worker IPC and web rendering, Hang WebGL2/compositor, DOM reflows, audio meter and datagrams, Voice transcript/cat/mic, bounded `rattle/demos_follower` paths, `@moq/demo-ui`/gallery/sites hot paths, and local/CI parallelism); and finish the upstream-gated `demo/tos.hang` cutover, Voice/Hang rate caps, and `@moq/*` `0.23` / `moq-video` `0.23` shim deletions once their external waits clear.
