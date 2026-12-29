# [M] Build fleet teleop relay worker and embeddable web player

## Goal

A Rust MoQ fleet worker (`fleet/worker`) and browser package `@moq/demo-fleet` (`fleet/web`) let anonymous visitors monitor 16+ simulated cars, drones, and robots on a live fleet map/grid, hover for 240p previews, click into a 720p POV stream, and take exclusive remote control of any free agent (with keyboard or Gamepad and automatic watchdog handback to autonomy, while extra viewers watch in spectator mode)—cleanly embeddable on `moq.pro`, `moq.dev`, and `kixel.ai` front pages per `shared/ui/EMBED.md`.

## Plan

Implementation guidance:
- **Worker (`fleet/worker`, Rust, added to root `Cargo.toml`):**
  - Consumes published `moq-net`, `moq-mux`, `moq-json` (plus `shared/rs` `ViewerFollower`, `ExclusiveLease`, and `DemandGate` if [`shared-teleop-primitives.md`](/quest/m2/shared-teleop-primitives.md) has landed), connects to `shared/gpu-bridge`'s Unix socket for on-demand compressed H.264 packets and `fleet/sim`'s Unix-socket NDJSON IPC (per the pinned contract in [`quest/m2/fleet/README.md`](/quest/m2/fleet/README.md), verified offline against a mock Unix-socket server so `teleop.md` develops in parallel with `scene.md` once `bridge-gate.md` passes; end-to-end integration runs in `packaging-and-acceptance.md`).
  - Publishes per-agent camera broadcasts (`fleet/{agentId}/{cam}.hang`, `sd` + `hd` driven by `track::Demand`) and a live fleet `status` JSON snapshot track (`agents` map with kind, pose, velocity, autonomy/lease state, capacity/spectator notices).
  - Follows anonymous viewer control broadcasts under `viewer/fleet/{agentId}/{driverId}` (`control` track), enforcing **exclusive control leases keyed by `(driverId, publisher/broadcast identity)`** (matching `carla/sim/moq_carla_sim/drive.py`, so a spectator reading `status` cannot hijack an active lease by publishing at the same `{driverId}` path; 250 ms heartbeats, 1 s watchdog expiry returning the agent smoothly to autonomy, instant `estop` and `respawn`, spectators notified cleanly without stealing the wheel).
- **Web player (`fleet/web`, `@moq/demo-fleet`):**
  - Implements `shared/ui/EMBED.md` verbatim: `./element` (`<moq-fleet>`) and `./embed` (headless `FleetController` + compact 16:9 front-page stage with borrowed `Moq.Connection`, `paused` attribute, idle when off-screen/hidden, inherited semantic CSS tokens with Midnight Tide fallbacks via `var(...)` private aliases).
  - Structure the UI cleanly around `Watch.Player`, `@moq-demos/ui/control` (`ControlPublisher`, if landed), and small signal-driven `@moq-demos/ui/dom` views (`MapView`, `PovView`, `CompactSwitcher`)—do **not** port `carla/web/src/player.ts`'s 1,237-line raw-HTML closure, legacy shared-driver/estop fallbacks, or `carla/web/src/wheel.ts`'s custom steering-wheel calibration modal.
  - Full mode: interactive 2D fleet map/grid showing all 16+ agents color-coded by kind (cars, drones, robots) and lease state (autonomous / piloted / spectator), hover for instant `sd` preview, select for `hd` POV + telemetry HUD (RTT, control round-trip ms, active rendition, encoder-capacity notice).
  - Adaptive controls by agent kind: WASD/Arrows + Space brake for cars/robots, plus altitude/yaw (`Q`/`E`/`Shift`/`Space`) for drones, plus Gamepad API support.
  - Compact mode: 16:9 single-agent POV with quick agent-switcher cycling across cars, drones, and robots so `moq.pro`'s front page ("Fly a drone in Tokyo from São Paulo") works in one click.
- Wire `check`/`test`/`build` into root `justfile` and `package.json`, with unit tests covering lease arbitration, watchdog expiry, spectator downgrade, control mapping per agent kind, and `shared/ui/EMBED.md` contract compliance.

## Required

- [Prove Godot 4 SubViewport zero-copy handoff to published moq-video](/quest/m2/fleet/bridge-gate.md) - gates promotion of the Godot 4 fleet architecture and delivers the shared GPU bridge video socket contract

## Related

- [moq-dev/demos#21](https://github.com/moq-dev/demos/issues/21) - fleet simulator implementation plan
- [Build realistic Godot 4 PBR fleet scene with 16+ cars, drones, and robots](/quest/m2/fleet/scene.md) - parallel simulator implementation speaking the same NDJSON IPC contract from `quest/m2/fleet/README.md` (integrated in `packaging-and-acceptance.md`)
- [Extract shared demo teleop lease, viewer-follower, and demand primitives](/quest/m2/shared-teleop-primitives.md) - provides the shared `ViewerFollower`, `ExclusiveLease`, `DemandGate`, and `@moq-demos/ui/control` helpers
