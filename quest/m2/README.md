# m2: CARLA cutover, physics-limit hot paths, and 0.23 shim deletions

## Goal

Complete the CARLA → Fleet cutover (update `nixos` for LiDAR, retire `carla/` + unify `shared/gpu-bridge` into the root Cargo workspace, then clean up Fleet's `gpu-bridge` IPC without v1 compat code); close verified correctness, security, and CI/release gaps across Fleet, Hang `?watch`, Boy/Voice, `@moq/demo-ui`, hooks, and invariants; enforce the 10-minute `main` merge ceiling and worth-it compute rule ([`ci-speed/`](/quest/m2/ci-speed/README.md): path-scoped `quest.toml`, flake-free fast smokes, async `nightly`/`release-gate`, and Kixel Quest self-hosted merge queue); push active demos to hardware/physics limits; and finish the upstream-gated `demo/tos.hang` cutover, Voice/Hang rate caps, and `@moq/*` `0.23` / `moq-video` `0.23` shim deletions once their external waits clear.
