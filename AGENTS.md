# Agent Guidelines

- Run `just ci` before pushing; pull requests run no CI.
- All demos depend on published `moq-dev/moq` packages (crates.io, npm, PyPI). Do not add a `moq` git submodule or copy internal `@moq/*` implementations here—upstream missing public APIs to `moq-dev/moq`.
- `carla/include/carla_bridge.h` is the single C ABI header shared by `shared/gpu-bridge` and `carla/build/plugin/MoqBridge`.
- `shared/gpu-bridge` is intentionally a standalone Cargo workspace (`Cargo.lock`) excluded from the root `Cargo.toml` so `carla/build/build.sh` can build it inside a Debian bullseye container.
- Keep `hang/app/worker` free of browser/SolidJS imports and `hang/app/src/room/` on `@moq/clock` rather than wall-clock globals.
