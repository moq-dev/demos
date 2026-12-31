# Quest

Planned work for `moq-dev/demos`.

## Goal

Ship category-defining, anonymous-friendly, front-page-embeddable demos that prove [Media over QUIC](https://moq.dev) in five seconds across `moq.dev` and `kixel.ai`—built strictly on published `moq-dev/moq` packages, verified mechanically, and pruned ruthlessly as better architectures land. See [`VISION.md`](../VISION.md) for north star and anti-goals.

## Plan

- `m2`: Eliminate the `smoke-hang-media` CI flake (`#120`) and skip full CI on doc-only pushes, add mobile touch controls to `@moq/demo-fleet` and cut `fleet/` live onto `cdn.kixel.ai` and `moq.dev` so we can retire `carla/` + its v1 FFI shim and standalone `shared/gpu-bridge` workspace split, clean up `@moq/demo-voice` (`#123`) and publish `@moq/demo-ui` + active `@moq/demo-{boy,voice,fleet,stage}` embeds to npm so `moq.dev` drops the `demos` submodule, and land upstream-gated shim deletions (Voice freeze proxy, `moq.watch` OBS recovery, Hang `0.23` cleanups, `moq-video` `0.23`).
- `m3`: Client-rendered 3D stage streaming (`stage/`, `@moq/demo-stage`)—v1 shipped, accepted across MuJoCo robotics and stock headless Godot 4 (92–99% bitrate savings vs nominal 1080p30 H.264), and running live as a CPU-only Azure `stage/bay` producer publishing to `cdn.kixel.ai` (downstream `moq.dev` embed tracked in `moq-dev/moq.dev#460`).
