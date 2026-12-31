# Agent Guidelines

- **Verification gates:** Pull requests run no CI; run `just ci` before pushing (inside `nix develop` if tools are missing). Also run:
  - `just smoke` or the affected `just <demo>-smoke` (`just --list`; Fleet without a GPU: `just fleet-layout-smoke`; Hang also: `just hang-test-media`), plus `just stage-godot` for Godot, when touching browser playback, WebGL/3D, Worker routes, or relay/wire protocols.
  - `just check-pack-consumer` when touching npm embed packaging or exports (`shared/ui`, `boy/web`, `fleet/web`, `stage/web`, `voice`, `shared/{package,release,pack-smoke}.ts`, `shared/test/consumer/`).
  - `just gpu-bridge-gpu` or `just fleet-bridge-gpu` on a Linux GPU host when touching `shared/gpu-bridge/` or `fleet/build/`.
- **Published `moq-dev/moq` only:** Consume published crates.io, npm, and PyPI releases (`just check-invariants`). Upstream missing public APIs to `moq-dev/moq` instead of adding local shims.
- **Reuse shared primitives & prove boundaries mechanically:** Build on `moq-demos-common` (`DemandGate`, `ExclusiveLease`, `ViewerFollower`) and `@moq/demo-ui` (`EmbedElement`, `ControlPublisher`, `LeaseClient`) rather than hand-rolling per-demo loops. Cover cross-language wire contracts, lease/demand/monotonic-timestamp state machines, unsafe FFI, and untrusted Worker/URL/manifest boundaries (fail closed, bound per-viewer work, park to zero idle CPU/RAF) with golden vectors, property tests, or fuzzers—not mock-only unit tests.
- **Embeds:** Interactive web demos follow [`shared/ui/EMBED.md`](shared/ui/EMBED.md) and run `testEmbedContract`.
- **JS tests & timers (delete once `harden-release-invariants-and-harness` mechanizes both):** Put global-mutating, DOM, or `mock.module` tests in `*.isolated.test.ts` (`*.dom.test.ts{,x}` for DOM tests in `hang/app`; plain `*.test.ts` share one Bun runtime via `bun run --cwd <pkg> test`). Use `@moq/clock` (`Manual` in tests) and add new timed paths to `biome.jsonc`.
