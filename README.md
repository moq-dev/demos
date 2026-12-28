# MoQ Demos

Live demos and apps built on published [Media over QUIC](https://moq.dev) (`moq-dev/moq`) crates, npm packages, and Python bindings. Try them at **[moq.dev/demo](https://moq.dev/demo)**.

## Demos

| Directory | Live Demo | Package / Binary | Description |
| --- | --- | --- | --- |
| [`carla/`](carla/) | [moq.dev/carla](https://moq.dev/carla) | `moq-carla-bridge`, `moq-carla-sim`, `@moq/demo-carla` | CARLA 0.9.16 teleop demo: UE4.26 source build & MoQBridge plugin (`build/`), shared C ABI (`include/carla_bridge.h`), GPU video bridge (`bridge/`), Python simulator worker (`sim/`), and `<moq-carla>` player (`web/`). |
| [`boy/`](boy/) | [moq.dev/boy](https://moq.dev/boy) | `moq-boy`, `@moq/demo-boy` | Multiplayer (anarchy) Game Boy and NES emulator streamed over MoQ, plus the `rom.moq.dev` R2 Worker. |
| [`world/`](world/) | local (`just world-web`) | `moq-world`, `@moq/demo-world` | Interactive 3D reference world streamed over MoQ for world-model control and latency testing. |
| [`pointcloud/`](pointcloud/) | local (`just pointcloud-producer`, `just pointcloud-web`) | `moq-pointcloud`, `@moq/demo-pointcloud` | Explore a live LiDAR and RGB-D warehouse in WebGL2. The camera selects which tiles to stream and at what detail. |
| [`hang/`](hang/) | [hang.live](https://hang.live) | `@hang/live` | Real-time WebGL2 spatial conferencing app built on MoQ with zero WebRTC. |
| [`sites/`](sites/) | [moq.pub](https://moq.pub), [moq.watch](https://moq.watch) | `@moq-demos/sites` | Bare-bones MoQ publisher (`moq.pub`) and player (`moq.watch`) sites. |
| [`voice/`](voice/) | [moq.dev/voice](https://moq.dev/voice) | `@moq/demo-voice` | Voice AI demo frontend and `/voice/token` Cloudflare Worker for the Pipecat MoQ voice agent. |
| [`shared/`](shared/) | — | `@moq-demos/ui`, `shared/python/` | Shared embed base and theme, DOM/formatting/sparkline/Vite helpers and Python demo worker launcher/systemd installer. |

## Development

Enter the Nix dev shell (or use `direnv allow`):

```bash
nix develop
just install
just check
```

Run `just --list` for per-demo development, build, and deploy recipes.

All demos consume published `moq-dev/moq` packages from crates.io, npm, and PyPI rather than a `moq` git submodule. [`moq.dev`](https://github.com/moq-dev/moq.dev) mounts `@moq/demo-boy`, `@moq/demo-carla`, `@moq/demo-world`, and `@moq/demo-voice` from this repository as a git submodule.

To mount a demo on your own page, see [Embedding a demo](shared/ui/EMBED.md).

## License

Dual-licensed under [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT), at your option.
