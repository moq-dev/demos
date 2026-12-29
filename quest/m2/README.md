# m2: Godot 4 fleet simulator, embed/shared-core rewrites, and upstream-gated upgrades

## Goal

Replace CARLA/UE4.26 with a realistic, high-performance Godot 4 Forward+ multi-robot, drone, and vehicle fleet teleoperation simulator (backed by one shared Vulkan GPU bridge crate), rewrite `@moq/demo-voice` off Solid 1 + hidden DOM elements, consolidate shared viewer-control/lease/embed primitives and `boy` onto `Watch.Player`, eliminate build/CI/worktree resource wastes and multi-agent concurrency blockers across Rust, Bun, Nix, and shared hosts, and finish the remaining Hang cleanups and upstream-gated upgrades.
