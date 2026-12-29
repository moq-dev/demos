# [S] Extract shared demo teleop lease, viewer-follower, and demand primitives

## Goal

Provide one small demo-local Rust crate (`shared/rs`, member of root `Cargo.toml`) for viewer announcement following, identity-bound exclusive teleop leases, and multi-track demand parking—plus a matching `ControlPublisher` / `LeaseClient` helper in `@moq-demos/ui`—and migrate `world/rs`, `boy/rs`, and `pointcloud/rs` onto it so `fleet/worker` and `stage/godot/rs` (plus `fleet/web` and `stage/web` in TypeScript) inherit one tested implementation instead of copying a fourth and fifth variant.

## Plan

Decided 2026-12-28 (maintainer, `/quest-plan` interview):
- ✅ Keep demo-specific teleop lease, viewer-following, and demand-gating conventions in a small demo-local `shared/rs` crate + `@moq-demos/ui` helper, while continuing to file generic transport/media/room gaps upstream on `moq-dev/moq` (rejected: pushing demo-specific `(pilotId, publisher identity)` lease semantics upstream into `moq-dev/moq` crates; leaving every demo to copy-paste `follow_viewers` and control-broadcast lifecycles). Why: respects `VISION.md` (generic protocol primitives stay in `moq-dev/moq`) while preventing race and lease-hijacking bugs from being re-implemented across `boy`, `world`, `pointcloud`, `fleet`, and `stage`.

Implementation guidance:
- **Rust crate (`shared/rs/`, package `moq-demos-common`, added to root `Cargo.toml`):**
  - `ViewerFollower`: announcement follower over `moq_net::origin::Consumer` with an optional per-demo concurrency limit (`max_viewers: Option<usize>` — `Some(16)` for `world/rs`, `None` for `boy/rs` so crowd-controlled games keep following every announced viewer without silently dropping the 17th player), race-free task abort (`stop()` awaits task exit before emitting `Left`), and publisher-identity tracking, replacing the duplicated `follow_viewers` / `follow_viewer` loops in `world/rs/src/input.rs` (271 LoC) and `boy/rs/src/input.rs` (491 LoC).
  - `ExclusiveLease<Id>`: exclusive per-agent lease keyed by `(pilotId, publisher_identity)` with configurable heartbeat watchdog (default 1 s), idle unchanged-command handback (default 30 s), and lease-scoped `estop` (clears on `reset_estop`, `respawn`, or lease expiry)—matching the wire contract shared by [`quest/m2/fleet/README.md`](/quest/m2/fleet/README.md) and [`quest/m3/stage/README.md`](/quest/m3/stage/README.md).
  - `DemandGate`: async wait helper over N `moq_net::track::Demand` handles (generalizing `pointcloud/rs/src/stream.rs:107-128`'s `kio::wait` loop) so multi-track producers park at zero CPU when unwatched.
  - Keep `shared/rs` strictly thin, demo-focused, and built exclusively on published `moq-net` / `moq-json` / `kio` crates (zero private protocol shims).
- **TypeScript helper (`shared/ui/src/control.ts`, exported from `@moq-demos/ui/control`):**
  - `ControlPublisher`: manages random 6-char viewer IDs, hidden-then-announced control broadcast lifecycle on a borrowed `Moq.Origin.Table`, sequence numbering + RTT echo matching, optional 250 ms heartbeat, and automatic idle/disconnect teardown (replacing duplicated logic in `world/web/src/controls.ts` and ready for `fleet/web` and `stage/web`).
- **Migrations & tests:**
  - Migrate `world/rs/src/input.rs`, `boy/rs/src/input.rs`, `pointcloud/rs/src/stream.rs` (`DemandGate`), and `world/web/src/controls.ts` onto the shared helpers; leave `carla/sim` and `carla/web` untouched in appliance mode (`VISION.md`).
  - Add thorough unit tests for lease spoofing rejection (same `pilotId`, different publisher identity), watchdog expiry, idle handback, `estop` auto-clear on lease loss, and race-free viewer replacement. Run `just ci`.

## Related

- [Build Rust fleet teleop relay worker](/quest/m2/fleet/worker.md) - consumes `shared/rs` (`ViewerFollower`, `ExclusiveLease`, `DemandGate`)
- [Build embeddable @moq/demo-fleet web player](/quest/m2/fleet/web.md) - consumes `@moq-demos/ui/control` for fleet teleop leases
- [Add interactive robot teleop and 3D IK gizmo to @moq/demo-stage](/quest/m3/stage/teleop-ui.md) - consumes `@moq-demos/ui/control` for robot teleop leases
- [Build stock Godot 4 headless stage exporter on the shared MoQ contract](/quest/m3/stage/godot.md) - consumes `shared/rs` (`ViewerFollower`, `ExclusiveLease`, `DemandGate`) in `stage/godot/rs`
- [Migrate MoQ Boy web session onto Watch.Player](/quest/m2/boy-watch-player.md) - companion cleanup simplifying `boy/web/src/game.ts`
