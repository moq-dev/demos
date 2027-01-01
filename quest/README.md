# Quest

Planned work for `moq-dev/demos`.

## Goal

Ship category-defining, anonymous-friendly, front-page-embeddable demos that prove [Media over QUIC](https://moq.dev) in five seconds across `moq.dev` and `kixel.ai`—built strictly on published `moq-dev/moq` packages, verified mechanically, and pruned ruthlessly as better architectures land. See [`VISION.md`](../VISION.md) for north star and anti-goals.

## Plan

- `m2`: Finish the CARLA → Fleet cutover (deploy `#170`/`#173` to `nixos` and pass remote smoke, land PR `#174`'s Fleet minimap & Midnight Tide UI, release `@moq/demo-fleet` `0.3.0` for `moq-dev/moq.dev#455`, then retire `carla/` and merge `shared/gpu-bridge` into the root Cargo workspace before cleaning up Fleet's `gpu-bridge` IPC); clear the 35h audit follow-ups (`NetworkStatsHud`, gallery deploy/bundle, `ViewerFollower`/Boy/Voice runtime boundaries, idle gamepad rAF/touch, CI/release/invariants); ship Fleet's on-demand LiDAR + path/proximity tracks (retiring standalone `pointcloud/`); and land the `@moq/*` `0.23` / `moq-video` `0.23` / `cdn.kixel.ai` relay-gated shim deletions and stream/rate-cap updates as their external waits clear.
- `m3`: Client-rendered 3D stage streaming (`stage/`, `@moq/demo-stage`)—local-only R&D after the Azure `stage/bay` VM was deallocated on 2026-12-31 (`moq-dev/moq.dev#460` on hold). Cut premature cross-language CI/codec tax and fix Spark resize/idle-RAF lifecycle bugs; defer further Stage feature work until a compelling local-GPU scene is chosen.
- `m4`: Post-cutover flagship expansions—on-demand Fleet Thermal IR multi-track video overlays (once CARLA retires and solo NVIDIA headroom is measured), `hang.live` hosted `kixel.ai` live captions, and upstream broadcast-scoped full-path publisher RTT across demos.
- `m5`: Complete Rattle/`snek` rewrite of all surviving Rust code (`shared/rs`, `shared/gpu-bridge`, `boy/rs`, `fleet/worker`, `stage/godot/rs`; excluding `pointcloud/rs` and CARLA's `carla.rs` which retire in `m2`, and holding Stage's rewrite on `m3`'s local-R&D hold)—starting with `snek` workspace bootstrap and proved native Rattle cores consumed via transitional `mir2rs`, followed by shared `DemandGate`/CLI runtime helpers, standalone native Rattle executables, a native Rattle `libgpu_bridge.a` staticlib for Godot, and full Rust/Cargo retirement once `kixel-ai/snek` (`#929`, `#930`, `#869`) and `moq-dev/moq` (`#15201`, `#15202`) clear.
