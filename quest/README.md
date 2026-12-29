# Quest

Planned work for `moq-dev/demos`.

## Goal

Ship category-defining, anonymous-friendly, front-page-embeddable demos that prove [Media over QUIC](https://moq.dev) in five seconds across `moq.dev` and `kixel.ai`—built strictly on published `moq-dev/moq` packages, verified mechanically, and pruned ruthlessly as better architectures land. See [`VISION.md`](../VISION.md) for north star and anti-goals.

## Plan

- `m2`: Finish the Godot 4 multi-robot, drone, and vehicle fleet teleoperation simulator (`fleet/`) and retire `carla/` + its v1 FFI shim and standalone `shared/gpu-bridge` workspace split once `moq.dev` cuts over; harden deployment safety and verification (preview-URL canary deploys for `hang.live` and `sites/`, unified `just smoke` + post-merge Chromium/real-relay CI, cross-language wire differential fuzzing, lease/FFI/Worker property oracles, and mechanical `just check` / Biome guardrails); finish `moq.watch` OBS Browser Source mode, Voice AI network-freeze rework, and the upstream-gated Hang/`moq-video` `0.23` shim deletions.
- `m3`: Client-rendered 3D stage streaming (`stage/`, `@moq/demo-stage`)—v1 shipped and accepted across MuJoCo robotics and stock headless Godot 4 (92–99% bitrate savings vs nominal 1080p30 H.264).
