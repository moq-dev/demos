# [S] Build embeddable @moq/demo-fleet web player

## Goal

A browser package `@moq/demo-fleet` (`fleet/web`, wired into root `package.json`, `justfile`, and `shared/ui/EMBED.md`) lets anonymous visitors monitor 16+ simulated cars, drones, and robots on a live 2D fleet map/grid, hover for 240p previews, click into a 720p POV stream, and take exclusive remote control of any free agent (with adaptive car/robot/drone keyboard + Gamepad controls and spectator mode) over the pinned MoQ contract in [`quest/m2/fleet/README.md`](/quest/m2/fleet/README.md)—cleanly embeddable on `moq.pro`, `moq.dev`, and `kixel.ai` front pages per `shared/ui/EMBED.md`.

## Plan

Runs in parallel with [`scene.md`](/quest/m2/fleet/scene.md) and [`worker.md`](/quest/m2/fleet/worker.md) once [`bridge-gate.md`](/quest/m2/fleet/bridge-gate.md) passes; live integration against the real simulator and worker runs in [`packaging-and-acceptance.md`](/quest/m2/fleet/packaging-and-acceptance.md).

Implementation guidance:
- **Embeddable surface (`fleet/web`, `@moq/demo-fleet`):**
  - Implement `shared/ui/EMBED.md` verbatim: `./element` (`<moq-fleet>`) and `./embed` (headless `FleetController` + compact 16:9 front-page stage with borrowed `Moq.Connection`, `paused` attribute, idle when off-screen/hidden, inherited semantic CSS tokens with Midnight Tide fallbacks via `var(...)` private `--_*` aliases).
  - Structure the UI cleanly around `Watch.Player`, `@moq-demos/ui/control` (`ControlPublisher`, if [`shared-teleop-primitives.md`](/quest/m2/shared-teleop-primitives.md) has landed), and small signal-driven `@moq-demos/ui/dom` views (`MapView`, `PovView`, `CompactSwitcher`)—do **not** port `carla/web/src/player.ts`'s 1,237-line raw-HTML closure, legacy shared-driver/estop fallbacks, or `carla/web/src/wheel.ts`'s custom steering-wheel calibration modal.
- **Full & compact modes speaking the pinned MoQ contract (`quest/m2/fleet/README.md`):**
  - Subscribe to broadcast `fleet/status` (track `status`, `moq-json` snapshot) and `fleet/{agentId}/{cam}.hang` (`sd` on hover/preview, `hd` on focused POV), rendering capacity/degraded/spectator notices cleanly when the worker reports per-camera `cameras[].video_state` (`sd_fallback` / `unavailable`) or another pilot holds the lease.
  - Full mode: interactive 2D fleet map/grid showing all 16+ agents color-coded by kind (`car`, `robot`, `drone`) and lease state (`autonomous` / `piloted` / `spectator`), hover for instant `sd` preview, select for `hd` POV + telemetry HUD (video latency, control RTT from echoed `cmd_seq`/`cmd_sent_ms`, active rendition, encoder-capacity notice).
  - Adaptive controls publishing to `viewer/fleet/{agentId}/{driverId}` (`control` JSON track, 250 ms heartbeat): WASD/Arrows + Space brake for cars/robots, plus altitude/yaw (`Q`/`E`/`Shift`/`Space`) for drones, plus Gamepad API support, `E-Stop` / `Resume`, `Respawn`, and `Release`.
  - Compact mode: 16:9 single-agent POV with quick agent-switcher cycling across cars, drones, and robots so `moq.pro`'s front page ("Fly a drone in Tokyo from São Paulo") works in one click.
- **Workspace wiring & offline tests:**
  - Wire `check`/`test`/`build` into root `justfile` and `package.json` and update `shared/ui/EMBED.md`'s exports table.
  - Add offline unit tests against mock MoQ broadcasts covering `fleet/status` parsing, lease/spectator state transitions, RTT calculation, control mapping per agent kind (`car`, `robot`, `drone`), and `shared/ui/EMBED.md` idle/lending/theme compliance. Run `just ci`.

## Required

- [Prove Godot 4 SubViewport zero-copy handoff to published moq-video](/quest/m2/fleet/bridge-gate.md) - gates promotion of the Godot 4 fleet architecture before investing in the dedicated fleet web player

## Related

- [moq-dev/demos#21](https://github.com/moq-dev/demos/issues/21) - fleet simulator implementation plan
- [Build Rust fleet teleop relay worker](/quest/m2/fleet/worker.md) - parallel MoQ relay worker speaking the same `fleet/status` and `viewer/fleet` contract
- [Build realistic Godot 4 PBR fleet scene with 16+ cars, drones, and robots](/quest/m2/fleet/scene.md) - parallel simulator implementation
- [Extract shared demo teleop lease, viewer-follower, and demand primitives](/quest/m2/shared-teleop-primitives.md) - provides the shared `@moq-demos/ui/control` `ControlPublisher` helper
