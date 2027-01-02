# Agent Guidelines

- **Verification gates:** Pull requests run no CI; run `just ci` before pushing (inside `nix develop` if tools are missing). Also run:
  - `just smoke` or the affected `just <demo>-smoke` (`just --list`; Fleet without a GPU: `just fleet-layout-smoke`; Hang also: `just hang-test-media`), plus `just stage-godot` for Godot, when touching browser playback, WebGL/3D, Worker routes, or relay/wire protocols.
  - `just check-pack-consumer` when touching npm embed packaging or exports (`shared/ui`, `boy/web`, `fleet/web`, `stage/web`, `voice`, `shared/{package,release,pack-smoke}.ts`, `shared/test/consumer/`, root `tsconfig.json`).
  - `just fuzz-wire` when touching a wire codec in Stage (`stage/web/src/wire.ts`, `stage/godot/rs/src/wire.rs`, `stage/mujoco/moq_stage_mujoco/{wire,geometry,producer}.py`), Fleet (`fleet/web/src/{controls,overlay,scan,schemas}.ts`, `fleet/worker/`, `fleet/fixtures/`) or `shared/rs/`.
  - `just prove` when touching `.rt` or `.antt` sources, and `snek upload --check` before pushing any change to `rattle/` or `snek.toml` (`snek upload` publishes missing MIR).
  - `just gpu-bridge-gpu` or `just fleet-bridge-gpu` on a Linux GPU host when touching `shared/gpu-bridge/` or `fleet/build/`.
- **Published `moq-dev/moq` only:** Consume published crates.io, npm, and PyPI releases (`just check-invariants`). Upstream missing public APIs to `moq-dev/moq` instead of adding local shims.
- **Reuse shared primitives & prove boundaries mechanically:** Build on `moq-demos-common` (`DemandGate`, `ExclusiveLease`, `ViewerFollower`) and `@moq/demo-ui` (`EmbedElement`, `ControlPublisher`, `LeaseClient`) rather than hand-rolling per-demo loops. Cover cross-language wire contracts, lease/demand/monotonic-timestamp state machines, unsafe FFI, and untrusted Worker/URL/manifest boundaries (fail closed, bound per-viewer work, park to zero idle CPU/RAF) with golden vectors, property tests, or fuzzers—not mock-only unit tests.
- **List every functional demo:** Once a demo works live, add it to [demo.moq.dev](https://demo.moq.dev) ([`gallery/src/demos.ts`](gallery/src/demos.ts)) and [moq.dev/demo](https://moq.dev/demo) (`moq-dev/moq.dev`), and to [kixel.ai](https://kixel.ai) (`moq-dev/moq.pro`) if relevant there. Remove it from all of them when it retires.
- **Embeds:** Interactive web demos follow [`shared/ui/EMBED.md`](shared/ui/EMBED.md) and run `testEmbedContract`.

Quests: before any work, run `quest context` and follow it, or read https://github.com/kixel-ai/quest/blob/main/docs/context.md where `quest` is not installed, unless this session already holds its rules.
