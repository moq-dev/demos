# MoQ Demos

Live demos and apps built on published [Media over QUIC](https://moq.dev) (`moq-dev/moq`) crates, npm packages, and Python bindings.

## Demos

| Directory | Package / Binary | Description |
| --- | --- | --- |
| [`carla/`](carla/) | `moq-carla-bridge`, `moq-carla-sim`, `@moq/demo-carla` | CARLA 0.9.16 teleop demo: UE4.26 source build & MoQBridge plugin (`build/`), shared C ABI (`include/carla_bridge.h`), GPU video bridge (`bridge/`), Python simulator worker (`sim/`), and `<moq-carla>` player (`web/`). |
| [`boy/`](boy/) | `moq-boy`, `@moq/demo-boy` | Multiplayer (anarchy) Game Boy emulator streamed over MoQ, plus the `rom.moq.dev` R2 Worker. |
| [`world/`](world/) | `moq-world`, `@moq/demo-world` | Interactive 3D reference world streamed over MoQ for world-model control and latency testing. |
| [`hang/`](hang/) | `@hang/live` | [hang.live](https://hang.live) — real-time WebGL2 spatial conferencing app built on MoQ with zero WebRTC. |
| [`sites/`](sites/) | `@moq-demos/sites` | [moq.pub](https://moq.pub) (bare-bones publisher) and [moq.watch](https://moq.watch) (bare-bones player). |
| [`voice/`](voice/) | `@moq/demo-voice` | Voice AI demo frontend and `/voice/token` Cloudflare Worker for the Pipecat MoQ voice agent. |
| [`shared/`](shared/) | `@moq-demos/ui`, `shared/python/` | Shared DOM/formatting/sparkline/Vite helpers and Python demo worker launcher/systemd installer. |

## Development

Enter the Nix dev shell (or use `direnv allow`):

```bash
nix develop
just install
just check
```

Run `just --list` for per-demo development, build, and deploy recipes.

All demos consume published `moq-dev/moq` packages from crates.io, npm, and PyPI rather than a `moq` git submodule. [`moq.dev`](https://github.com/moq-dev/moq.dev) mounts `@moq/demo-boy`, `@moq/demo-carla`, `@moq/demo-world`, and `@moq/demo-voice` from this repository as a git submodule.

## License

Dual-licensed under [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT), at your option.
