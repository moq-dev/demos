# Quest

Planned work for `moq-dev/demos`.

## Goal

Ship category-defining, anonymous-friendly, front-page-embeddable demos that prove [Media over QUIC](https://moq.dev) in five seconds across `moq.dev` and `kixel.ai`—built strictly on published `moq-dev/moq` packages, verified mechanically, and pruned ruthlessly as better architectures land. See [`VISION.md`](../VISION.md) for north star and anti-goals.

## Plan

- `m2`: Harden the core state machines, embeds, release/invariant gates, and live demos uncovered by the repo-wide bug hunt (`shared/rs`, `@moq/demo-ui`, release/invariant/harness checks, Fleet video admission & `gpu-bridge` Vulkan safety, Hang peer/canvas/audio/WebGL boundaries, Sites relay/OBS security & renewal, Voice session/Worker resilience, and Boy emulator/Worker/controls rewrite); add a shared `@moq/demo-ui/stats` network stats pill & popover across flagship demos (plus upstream broadcast-scoped `PROBE(path)` full-path publisher RTT once `moq-dev/moq#15136` ships); polish Fleet to replace CARLA (collisions, smooth physics, chase cameras, visual overhaul, 2D MoQ minimap & Midnight Tide UI, E-Stop removal) and add on-demand multi-sensor MoQ overlay tracks (LiDAR-only robots, RGB+LiDAR fusion, Thermal IR video overlay, path/proximity overlays, retiring standalone `pointcloud/`); and land the upstream-gated CARLA retirement, `moq.watch`/`hang.live` stream switch, and `0.23` shim deletions as their external waits clear.
- `m3`: Client-rendered 3D stage streaming (`stage/`, `@moq/demo-stage`)—v1 shipped and accepted across MuJoCo robotics and stock headless Godot 4 (92–99% bitrate savings vs nominal 1080p30 H.264); the Azure `stage/bay` VM was deallocated on 2026-12-31 and downstream `moq.dev` mounting (`moq-dev/moq.dev#460`) is on hold pending a local GPU host. Harden the web renderer/sync/teleop lifecycle and prove cross-engine producer wire/lease parity across MuJoCo, Godot, and TypeScript.
