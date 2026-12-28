# Quest

Planned work for `moq-dev/demos`.

## Goal

Ship live, anonymous-friendly, front-page-embeddable demos that make [Media over QUIC](https://moq.dev) undeniable in five seconds across `moq.dev`, `moq.pro`, and `kixel.ai`—built only on published `moq-dev/moq` packages. See [`VISION.md`](../VISION.md) for scope and anti-goals.

## Plan

- `m1`: Front-page embeddability across `moq.pro`/`moq.dev`/`kixel.ai`, quick evaluator-facing wins (Voice AI live buffer-ahead meter, `moq.pub` QR handoff, `hang.live` solo demo tile), optional 2–4P NES anarchy multiplayer in `moq-boy`, and the fleet engine decision recorded in `/docs/fleet-engine-spike.md` for replacing CARLA with a multi-robot/drone/car fleet teleop simulator.
- `m2`: Client-rendered live streaming 3D point clouds over MoQ (frustum + LOD spatial tiles, keeping `world/` for video world-models), Voice AI simulated 3 s network drop (waiting on upstream `@moq/watch` read-pause API), stateless full-featured conferencing on `hang.live` (migrated open quests + pre-join preview and layout modes), and the fleet implementation plan in `/docs/fleet-engine-spike.md` tracked by [issue #21](https://github.com/moq-dev/demos/issues/21).
