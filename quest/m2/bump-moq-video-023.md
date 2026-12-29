# [XS] Bump shared/gpu-bridge to moq-video 0.23 and audit unsafe Vulkan slots

## Goal

When `moq-video` `0.23` is published on crates.io, bump `shared/gpu-bridge` to `moq-video` `0.23`, audit and wrap its Vulkan `Slot::new` and `Slot::publish` calls in `unsafe {}` with `// SAFETY:` comments, and verify with `just ci` plus Linux GPU validation (`just gpu-bridge-gpu` on NVIDIA and AMD RADV).

## Plan

[moq-dev/moq#14744](https://github.com/moq-dev/moq/pull/14744) made `moq_video::frame::vulkan::Slot::new` and `Slot::publish` `unsafe fn` for `moq-video` `0.23` (max published on crates.io is `0.22.11`; do not touch until `0.23` publishes, since adding `unsafe {}` on `0.22.11` fails `-D warnings`).

Implementation guidance:
- Bump `moq-video` in `shared/gpu-bridge/Cargo.toml` and refresh its standalone lockfile.
- Audit `Source::import`, `Source::submit` and `Job::publish` in `shared/gpu-bridge/src/source.rs` and their callers. Verify the opaque image and allocation parameters, GENERAL layout, external queue-family ownership transfers, timeline ordering, teardown and reuse against `carla/include/carla_bridge.h` and any Godot producer.
- Wrap both slot calls in unsafe blocks and document why their callers uphold the contracts. Run `just ci` and `just gpu-bridge-gpu` on both GPU platforms.

## Hosts

- linux - requires NVIDIA and AMD RADV for live hardware validation

## Waiting

- moq-dev/moq: `moq-video` `0.23` is published on crates.io (the unsafe Vulkan `Slot::new` / `Slot::publish` change is merged on `main`, max published is `0.22.11`). Check: `cargo info moq-video` reports `>= 0.23.0`.

## Closes

- [#24](https://github.com/moq-dev/demos/issues/24)
