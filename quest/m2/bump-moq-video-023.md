# [XS] Bump shared/gpu-bridge to moq-video 0.23 and audit unsafe Vulkan slots

## Goal

When `moq-video` `0.23` is published on crates.io, bump `shared/gpu-bridge` to `moq-video` `0.23`, audit and wrap its Vulkan `Slot::new` and `Slot::publish` calls in `unsafe {}` with `// SAFETY:` comments, and verify with `just ci` plus Linux GPU validation (`just gpu-bridge-gpu` on NVIDIA and AMD RADV).

## Plan

[moq-dev/moq#14744](https://github.com/moq-dev/moq/pull/14744) made `moq_video::frame::vulkan::Slot::new` and `Slot::publish` `unsafe fn` for `moq-video` `0.23` (max published on crates.io is `0.22.11`; do not touch until `0.23` publishes, since adding `unsafe {}` on `0.22.11` fails `-D warnings`).

Implementation guidance:
- Bump `moq-video` in `shared/gpu-bridge/Cargo.toml` and refresh its lockfile (root `Cargo.lock` if [`retire-carla.md`](/quest/m2/retire-carla.md) has already merged `shared/gpu-bridge` into the root workspace, otherwise `shared/gpu-bridge/Cargo.lock`).
- Audit `Job::publish` and surviving `Source` slot methods in `shared/gpu-bridge/src/source.rs` and their callers (Godot's v2 lease producer, plus `carla/include/carla_bridge.h` only if CARLA has not yet retired). Verify the opaque image and allocation parameters, GENERAL layout, external queue-family ownership transfers, timeline ordering, teardown and reuse.
- Wrap both slot calls in unsafe blocks and document why their callers uphold the contracts. Run `just ci` and `just gpu-bridge-gpu` on both GPU platforms.

## Hosts

- linux - requires NVIDIA and AMD RADV for live hardware validation

## Waiting

- moq-dev/moq: `moq-video` `0.23` is published on crates.io (the unsafe Vulkan `Slot::new` / `Slot::publish` change is merged on `main`, max published is `0.22.11`). Check: `cargo info moq-video` reports `>= 0.23.0`.

## Closes

- [#24](https://github.com/moq-dev/demos/issues/24)

## Related

- [Retire CARLA, delete v1 FFI shim, and merge shared/gpu-bridge into root workspace](/quest/m2/retire-carla.md) - merges `shared/gpu-bridge` into the root workspace and deletes `carla/include/carla_bridge.h`
- [Report encoder limits and configs from gpu-bridge and fix Fleet worker/Godot idle and teardown](/quest/m2/fleet-gpu-bridge-ipc-cleanup.md) - updates `shared/gpu-bridge/src/source.rs` teardown path
