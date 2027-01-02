# MoQ Demos

Live demos and apps built on published [Media over QUIC](https://moq.dev) (`moq-dev/moq`) crates, npm packages, and Python bindings. Try them at **[demo.moq.dev](https://demo.moq.dev)**.

## Demos

| Directory | Live / Local | Packages / Binaries | Description |
| --- | --- | --- | --- |
| [`carla/`](carla/) | Retiring; moq.dev/carla redirects to Fleet | `moq-carla-sim`, `@moq/demo-carla` | CARLA 0.9.16 teleop demo: UE4.26 source build & MoqBridge plugin (`build/`), shared C ABI (`include/carla_bridge.h`), GPU video bridge (`shared/gpu-bridge/`), Python simulator worker (`sim/`), and `<moq-carla>` player (`web/`). |
| [`fleet/`](fleet/) | [moq.dev/fleet](https://moq.dev/fleet), [demo.moq.dev/fleet](https://demo.moq.dev/fleet) ([runbook](fleet/README.md#production)), local (`just fleet dev`, `just fleet web`) | `moq-fleet-worker`, `@moq/demo-fleet` | Godot 4 yard of 16 cars, robots and drones to watch and pilot, with hardware-encoded cameras that run only on demand. It replaces CARLA. See the [AMD and NVIDIA benchmarks](fleet/README.md#acceptance). |
| [`boy/`](boy/) | [demo.moq.dev/boy](https://demo.moq.dev/boy), [moq.dev/boy](https://moq.dev/boy) | `moq-boy`, `@moq/demo-boy` | Crowd-controlled (anarchy) Game Boy Color and NES emulator streamed over MoQ, plus the `rom.moq.dev` R2 Worker. |
| [`stage/`](stage/) | local ([setup](stage/README.md#run-it)) | `@moq/demo-stage`, `moq-stage-mujoco`, `moq-stage-godot` | Live 3D scenes rendered on the viewer's GPU from glTF, Gaussian splats and 30 Hz poses, with live video textures and robot teleop. MuJoCo and stock headless Godot 4 producers share one [wire contract](stage/README.md). |
| [`hang/`](hang/) | [hang.live](https://hang.live) | `@hang/live` | Real-time WebGL2 spatial conferencing app built on MoQ with zero WebRTC. |
| [`sites/`](sites/) | [moq.pub](https://moq.pub), [moq.watch](https://moq.watch) | `@moq-demos/sites` | Bare-bones MoQ publisher (`moq.pub`) and player (`moq.watch`) sites. |
| [`gallery/`](gallery/) | [demo.moq.dev](https://demo.moq.dev) | `@moq-demos/gallery` | The site listing every demo here, with full-page Fleet and MoQ Boy. |
| [`voice/`](voice/) | [moq.dev/voice](https://moq.dev/voice) | `@moq/demo-voice` | Voice AI demo frontend and `/voice/token` Cloudflare Worker for the Pipecat MoQ voice agent. |

## Shared

| Directory | Contents | Description |
| --- | --- | --- |
| [`shared/`](shared/) | `moq-demos-common`, `@moq/demo-ui`, `shared/python/` | Viewer following, demand parking, teleop leases and `@moq/demo-ui/control`, shared embed base and theme ([`EMBED.md`](shared/ui/EMBED.md)), DOM/formatting/sparkline/Vite helpers, and Python worker virtualenv/systemd scripts. |
| [`shared/gpu-bridge/`](shared/gpu-bridge/) | `gpu-bridge` | Hardware H.264 encoding of external Vulkan images for CARLA and Fleet. |

## Development

Enter the Nix dev shell (or use `direnv allow`):

```bash
nix develop
just install
just ci
```

- `just check` runs the Rust, Rattle, JS/TS, Python, shell, and CARLA plugin checks.
- `just check-rattle` proves the Rattle MIR on x86-64 Linux, ARM64 Linux and ARM64 macOS and checks the committed Rust translation byte for byte. The first run downloads the pinned toolchain. After changing a Rattle crate, run `snek fmt rattle`, `just prove`, then `snek upload` with access to the MIR store. Run `snek upload --check` before pushing to verify public availability. Commit the updated records and generated files together. Cargo and Nix build the checked-in Rust offline. Only the Rattle MIR is proved. The generated Rust, clock conversion, viewer and motion equality, and per-viewer storage are covered by tests.
- `just ci` runs `just check`, all web builds and `just check-pack`. Pull requests run no CI, so run `just ci` before pushing.
- `just check-pack` stages the publishable embed packages in their own `pkg/` directories and checks the npm tarballs. `just check-pack-consumer` also installs them in a fresh project and checks types, browser builds, connection sharing and a Worker dry run. Pass `--tarballs DIR` to either recipe to check an existing set of tarballs without rebuilding.
- Set `JOBS` to limit concurrent check, build, and packaging tasks, including nested Vite, plugin, TypeScript, and consumer checks. The default uses one shared FIFO pool capped at `min(CPUs, 12)` (`JOBS=5` by default for live browser smokes). Use `JOBS=1 just ci` to serialize these tasks. Set `CARGO_BUILD_JOBS` and `SNEK_JOBS` to limit compilation and proving within those tasks.
- The pre-push hook reuses a successful `just ci` for a clean, unchanged commit; pushes touching embed packaging require a `consumer` or `release` stamp (`just ci consumer` covers both `just ci` and `just check-pack-consumer`). Markdown-only pushes run only `quest check` (or fall back to the flake's `quest` check via Nix), except for nested READMEs, agent guides and `fleet/sim/ASSETS.md`, which a test parses. CI skips its code jobs by the same rule, [`.githooks/docs-only`](.githooks/docs-only). It builds the Nix Boy package only when one of that package's inputs changes.
- Property tests run a fixed seed. Widen them with `PROPTEST_CASES` and `PROPTEST_RNG_SEED` (Rust) or `FUZZ_CASES` and `FUZZ_SEED` (TypeScript and Python). `just fuzz-wire` does so for the wire formats.
- `just fix` auto-formats JS/TS, Rust, Python and Rattle.
- `just --list` shows per-demo dev, build, and deploy recipes.
- Deploy recipes use `nix develop .#web --command wrangler …` so the CLI comes from the pinned Nix packages.

Run a package's tests with `bun run --cwd <package> test`. Plain `*.test.ts` files share a Bun runtime.
Name tests that change globals, register DOM elements, or mock modules `*.isolated.test.ts`.
In Hang, use `*.dom.test.ts` or `*.dom.test.tsx` for isolated tests that also need Happy DOM or the Solid JSX transform.

All demos consume published `moq-dev/moq` packages from crates.io, npm, and PyPI rather than a `moq` git submodule. [`moq.dev`](https://github.com/moq-dev/moq.dev) mounts `@moq/demo-boy`, `@moq/demo-carla`, and `@moq/demo-voice` from this repository as a git submodule.

### Installing embeds from npm

A host can install the published packages directly instead of adding this
repository as a submodule:

```sh
bun add @moq/demo-ui @moq/demo-boy @moq/demo-voice @moq/demo-fleet @moq/demo-stage
```

Use a single host lockfile and verify that `@moq/net` has one resolved entry,
with no workspace links or duplicate copies. Browser builds must publish the
media assets under `/assets/` (required both under a strict CSP disallowing
`blob:` worklets and for the `@moq/libav` fallback in browsers without native
WebCodecs audio). Voice deployments must bundle `@moq/demo-voice/worker` at
`/voice/token` and configure the element's `url` and `site-key` attributes. The
complete embed contract, including the git-submodule workflow and asset setup,
is in [`shared/ui/EMBED.md`](shared/ui/EMBED.md).

### Releasing the embeds to npm

1. Bump the version in each changed package's `package.json` on `main`. An unbumped change blocks the release, including one that only a toolchain update made. The one exception is a package whose packed `@moq/demo-*` ranges moved with a semver-compatible sibling bump (the new sibling version still satisfies the published range) and nothing else did: it is skipped with a warning, unless a new publish depends on it.
2. Run `git fetch origin release && DRY_RUN=true just release-js`. It lists every package that still needs a bump, with the files that changed.
3. With maintainer approval, open a PR from `main` into `release` and merge it with a merge commit. The branch accepts no direct push, and merging publishes through `.github/workflows/release-js.yml`. npm versions are permanent.

Publishing uses npm Trusted Publishing, so there is no token to store. Register a new or expired package's publisher with `npm trust github <package> --file release-js.yml --repository moq-dev/demos --environment npm --allow-publish`, which needs an npm login with write access to `@moq` and a one-time password. A new package needs a `0.0.0` placeholder on npm first.

See [`VISION.md`](VISION.md) for scope and principles, and [Embedding a demo](shared/ui/EMBED.md) to mount a demo on your own page.

## License

Dual-licensed under [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT), at your option.
