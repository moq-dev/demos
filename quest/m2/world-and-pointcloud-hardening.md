# [XS] Deduplicate shared Rust CLI arg helpers into shared/rs

## Goal

Extract the verbatim-duplicated `Config::parse_args` and `Config::check_deprecated` helpers across `boy/rs`, `fleet/worker`, `stage/godot/rs`, and `pointcloud/rs` (if still present) into `shared/rs` so argument parsing and deprecated-flag handling live in one tested helper.

## Plan

Settled decisions (2026-12-31, orchestrator `/quest-plan` bug hunt; trimmed after retiring standalone `world/` and planning `pointcloud/` retirement):
- ✅ Extract `Config::parse_args` / `Config::check_deprecated` into `shared/rs` rather than keeping identical copies across the Rust binaries (rejected: maintaining duplicate copies of deprecated-arg handling).

Implementation guidance:
- Move `parse_args` and `check_deprecated` into `shared/rs` (`moq-demos-common`) with unit tests, and call them from `boy/rs/src/main.rs`, `fleet/worker/src/cli.rs:40-56`, `stage/godot/rs/src/main.rs:40-56`, and `pointcloud/rs/src/main.rs` (if not yet retired).

Verification when executing:
- Run `just ci`.

## Related

- [Harden shared/rs ExclusiveLease and ViewerFollower invariants](/quest/m2/harden-shared-rs-lease-and-follower.md) - shared `shared/rs` crate
- [Retire standalone pointcloud/ demo after Fleet LiDAR ships](/quest/m2/retire-pointcloud.md) - retires `pointcloud/rs` once Fleet LiDAR ships
