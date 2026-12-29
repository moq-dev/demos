# [XS] Bump carla/bridge and fleet/bridge to moq-video 0.23 and audit unsafe Vulkan slots

## Goal

When `moq-video` `0.23` is published on crates.io, bump `carla/bridge` and `fleet/bridge` to `moq-video` `0.23`, audit and wrap their Vulkan `Slot::new` and `Slot::publish` calls in `unsafe {}` with `// SAFETY:` comments, and verify with `just ci` plus Linux GPU validation (`just carla-bridge-gpu` on NVIDIA and `fleet/bridge` verification).

## Plan

[moq-dev/moq#14744](https://github.com/moq-dev/moq/pull/14744) made `moq_video::frame::vulkan::Slot::new` and `Slot::publish` `unsafe fn` for `moq-video` `0.23` (max published on crates.io is `0.22.11`; do not touch until `0.23` publishes, since adding `unsafe {}` on `0.22.11` fails `-D warnings`).

Implementation guidance:
- **`carla/bridge` (`carla/bridge/Cargo.toml:31`, `carla/bridge/src/source.rs`):**
  - Bump `moq-video` to `0.23` in `carla/bridge/Cargo.toml:31` and refresh `carla/bridge/Cargo.lock`.
  - `Source::import` (`carla/bridge/src/source.rs:173`) and `Source::submit` (`carla/bridge/src/source.rs:243`) are already `pub unsafe fn` with `# Safety` docs, and `Job::publish` (`carla/bridge/src/source.rs:405`, sole caller `carla/bridge/src/stream.rs:499`) stays safe because `Job` is only constructed inside `unsafe fn Source::submit`.
  - Audit the FFI/Vulkan contract against `carla/include/carla_bridge.h` (matching opaque image/allocation parameters, `GENERAL` layout and `VK_QUEUE_FAMILY_EXTERNAL` queue-family ownership transfer, timeline semaphore ordering, and teardown/reuse), wrap `Slot::new` (`carla/bridge/src/source.rs:199-202`) and `slot.publish` (`carla/bridge/src/source.rs:406-410`) in `unsafe {}`, and turn the `// Slot contract:` comments back into `// SAFETY:` comments (reversing `moq-dev/moq#11013`).
  - `carla/bridge` is NVIDIA-only (`carla/bridge/Cargo.toml:31`, `carla/bridge/src/stream.rs:647`, `carla/bridge/gpu.sh:16`): run `just carla-bridge-check` and `just carla-bridge-gpu` on an NVIDIA Linux host (or drop the `carla/bridge` half if CARLA is retired before `0.23` ships).
- **`fleet/bridge` (`fleet/bridge/Cargo.toml:21`, `fleet/bridge/src/vulkan.rs:17-37`):**
  - Bump `moq-video` to `0.23` in `fleet/bridge/Cargo.toml:21` and refresh `fleet/bridge/Cargo.lock`.
  - Audit `fleet/bridge/src/vulkan.rs:17-37` plus any `Slot::publish` call added by [Prove Godot 4 SubViewport zero-copy handoff to published moq-video](/quest/m2/fleet/bridge-gate.md): make `import_export` `unsafe fn` with `# Safety` docs or uphold the Vulkan slot contract at the C++ module boundary, wrap `Slot::new` / `Slot::publish` in `unsafe {}` with `// SAFETY:` comments, and run `just fleet-bridge-check` and `just fleet-bridge-gpu` on a Linux Vulkan GPU host.
- Run `just ci` and confirm all offline workspace checks and builds pass cleanly.
- If [`shared-gpu-bridge.md`](/quest/m2/fleet/shared-gpu-bridge.md) lands before `moq-video` 0.23 publishes, apply the bump and `unsafe` Vulkan `Slot` audit once in `shared/gpu-bridge/` instead of across two separate workspaces.

## Hosts

- linux - requires NVIDIA Linux host for just carla-bridge-gpu and Linux Vulkan GPU host for fleet/bridge

## Waiting

- moq-dev/moq: `moq-video` `0.23` is published on crates.io (the unsafe Vulkan `Slot::new` / `Slot::publish` change is merged on `main`, max published is `0.22.11`). Check: `cargo info moq-video` reports `>= 0.23.0`.

## Closes

- [#24](https://github.com/moq-dev/demos/issues/24)

## Related

- [Unify CARLA and Fleet Vulkan bridges into one shared GPU bridge crate](/quest/m2/fleet/shared-gpu-bridge.md) - collapses both bridges into one workspace before or alongside this bump
