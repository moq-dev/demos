# Quest

Planned work for `moq-dev/demos`.

## Goal

Ship live, anonymous-friendly, front-page-embeddable demos that make [Media over QUIC](https://moq.dev) undeniable in five seconds across `moq.dev`, `moq.pro`, and `kixel.ai`—built only on published `moq-dev/moq` packages. See [`VISION.md`](../VISION.md) for scope and anti-goals.

## Plan

- `m2`: Godot 4 multi-robot, drone, and vehicle fleet teleoperation simulator replacing CARLA/UE4.26 (gated on the zero-copy `moq-video` bridge proof), plus upstream-waiting upgrades for `hang.live` (live captions, upstream `@moq/watch` health HUD, reopened-camera fix, external rate cap) and Voice AI's simulated 3 s network drop.
- `m3`: Client-rendered 3D stage streaming (`stage/`, `@moq/demo-stage`)—streaming dynamic glTF 2.0 models, baked `.spz` 3D Gaussian Splat environments, camera feeds, and live MoQ video textures over MoQ at low bitrates, proved across MuJoCo robotics (with interactive teleop) and stock headless Godot 4, and designed for future 3D virtual production studios (`moq-dev/studio`).
