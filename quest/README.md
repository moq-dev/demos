# Quest

Planned work for `moq-dev/demos`.

## Goal

Ship category-defining, anonymous-friendly, front-page-embeddable demos that prove [Media over QUIC](https://moq.dev) in five seconds across `moq.dev` and `kixel.ai`—built strictly on published `moq-dev/moq` packages, verified mechanically, and pruned ruthlessly as better architectures land. See [`VISION.md`](../VISION.md) for north star and anti-goals.

## Plan

- `m2`: Repair post-merge CI signal (restore `alert.yml` `checks: read` permissions and deflake `check.yml` `hang-media` smoke), cut `fleet/` live onto `cdn.kixel.ai` and `moq.dev` so we can retire `carla/` + its v1 FFI shim and standalone `shared/gpu-bridge` workspace split, package and publish `@moq/demo-ui` + active `@moq/demo-{boy,voice,fleet,stage}` embeds to npm so `moq.dev` drops the `demos` submodule, and land upstream-gated shim deletions (Voice freeze proxy, `moq.watch` OBS recovery, Hang `0.23` cleanups, `moq-video` `0.23`).
- `m3`: Client-rendered 3D stage streaming (`stage/`, `@moq/demo-stage`)—v1 shipped and accepted across MuJoCo robotics and stock headless Godot 4 (92–99% bitrate savings vs nominal 1080p30 H.264); next step is packaging and deploying a live CPU-only `stage/bay` producer to `cdn.kixel.ai` for `moq.dev`.
