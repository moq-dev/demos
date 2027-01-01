# [M] Build MoQ Fleet minimap, live pilot presence, and Midnight Tide teleop UI

## Goal

Replace Fleet's bare 16-button grid and raw text HUD with a flagship Midnight Tide (`@moq/demo-ui`) teleop console ready to replace CARLA on `moq.dev`: an interactive 2D top-down yard minimap driven by the existing 30 Hz `fleet/status` MoQ track, unmistakable live pilot presence when others are driving, crisp inline SVG icons for cars/robots/drones and actions, a prominent active-vehicle identity header with kind-specific telemetry and live control hints, and polished desktop, compact, and mobile touch layouts.

## Plan

Settled decisions (2026-12-31, maintainer `/quest-plan` Fleet review):
- ✅ Build the minimap as an interactive 2D top-down yard map driven directly by `fleet/status` over MoQ (baked orthographic yard backdrop + vector fallback + 30 Hz oriented per-kind markers) rather than streaming a separate overhead video camera (rejected: an overhead video stream consumes an extra GPU encoder slot, adds bandwidth, and is non-interactive without overlays anyway).
- ✅ Keep `<moq-fleet>` compliant with `shared/ui/EMBED.md` (inheriting `--color-*` and `--font-*` tokens, zero external icon/font URLs, idle when hidden/paused, full + `compact` modes, and `testEmbedContract`).

Implementation guidance:
- **Interactive MoQ Yard Minimap (`fleet/web/src/map.ts`):**
  - Project Godot right-handed Y-up world coordinates (`x`, `z`, `yaw`) onto the yard bounds from the shared layout spec (`fleet/sim/yard_layout.json` / baked aerial bbox, using the same distortion-free aspect-matched projection pattern proven in `carla/web/src/map.ts`).
  - Render the calibrated top-down yard image (when available from `fleet-visual-overhaul`) with a crisp SVG vector yard layer (roads, loading bays, warehouse, containers, scale bar) so the map is legible immediately even before/without an image.
  - Smoothly interpolate all 16 agent markers between 30 Hz `fleet/status` snapshots (`requestAnimationFrame` parked automatically when hidden/paused/unchanged), showing distinct rotated SVG silhouettes for **car**, **robot**, and **drone** (with subtle altitude shadow/badge for drones), a camera FOV cone on the focused agent, and distinct high-contrast state rings:
    - Autonomous: clean kind accent (`#6de3ff` car, `#ffc14a` robot, `#c084fc` drone).
    - Piloted by you: glowing active ring + `"YOU"` tag.
    - Piloted by another viewer: distinct live-pilot badge/pulse (never dimmed to `opacity: 0.7`!) so human-driven vehicles stand out across the whole yard immediately.
  - Support click-to-focus and hover-to-preview (tooltip with agent ID, kind, speed/altitude, pilot status), plus a compact corner minimap overlay on the POV stage in narrow/compact layouts so pilots keep spatial awareness while driving.
- **Unmistakable Live Pilot Presence (`fleet/web/src/{views,style}.css`):**
  - Surface a yard-wide live status header (e.g. active pilot count + total agents online, e.g. `"2 live pilots · 16 agents"`).
  - On agent roster items and minimap markers, replace the faded `.agent--piloted { opacity: 0.7 }` styling with clear status pills (`You`, `Live pilot`, `Auto`, `No video`).
  - On `PovView`, when focused on an agent controlled by someone else, display a clear **Spectating live driver** banner/pill (showing the anonymized driver tag) with a one-click **"Jump to free [car/robot/drone]"** action instead of burying `"spectator"` inside a lowercase dot-separated string.
- **Clear Agent Identity, Icons & Midnight Tide Console (`fleet/web/src/{icons,views,style}.ts/css`):**
  - Create a crisp inline SVG icon module (`fleet/web/src/icons.ts`) with distinct icons for `car`, `robot`, `drone`, and toolbar/status icons (`Respawn`, `Release`, `Pilot`, `Signal/HD`, `Gamepad`, `Altitude`).
  - **POV Stage Header & Telemetry:** Show the focused agent's **kind icon + ID + human-readable vehicle label** (e.g. `car-01 · Delivery Truck`, `robot-03 · Warehouse AMR`, `drone-02 · Quadcopter`) alongside clear status pills (`Controlling` vs `Click or press WASD to drive` vs `Spectating`) and structured telemetry chips (speed, drone altitude `Y`, HD/SD badge, video latency, control RTT).
  - **Kind-Specific Control Hints:** Show a clean, compact keycap bar beneath or along the bottom of the stage that adapts to the focused vehicle kind (`Car: W/S gas & reverse · A/D steer · Space brake`, `Robot: W/S drive · A/D turn`, `Drone: WASD fly · Q/E yaw · Shift/Space altitude`) and highlights active keys in real time from `control.held`.
  - **Styled Action Bar & Roster:** Style `Respawn` and `Release` (no `E-Stop`/`Resume`, per `/quest/m2/fleet-remove-estop.md`) as cohesive Midnight Tide buttons with icons; upgrade the agent list into a sleek, scannable roster grouped or filterable by kind (`All` / `Cars` / `Robots` / `Drones`) with icons, status pills, speed/altitude, and camera-availability cues.
  - Preserve clean `compact` embed ergonomics and coarse-pointer mobile touch pads (`fleet/web/src/touch.ts`), ensuring HUD text never shifts touch controls.
- **Mechanical proofs:**
  - Add unit tests (`fleet/web/src/map.test.ts`, `fleet/web/src/element.isolated.test.ts`) covering world-metre projection, marker state/pilot classification, kind icon/control-hint selection, spectator quick-jump, and zero idle RAF when hidden/paused.
  - Extend `fleet/web/layout.ts` (`just fleet-layout-smoke`) to verify desktop, narrow, mobile touch, and compact modes render the minimap, kind icons, pilot presence banners/pills, and control hints with zero overlap or clipping.

Verification when executing:
- Run `just ci`, `just fleet-layout-smoke`, and `just check-pack-consumer`.

## Related

- [Remove E-Stop from Fleet](/quest/m2/fleet-remove-estop.md) - removes E-Stop/Resume buttons and `estopped` status from Fleet
- [Add Fleet yard collisions, smooth physics, chase cameras, and calm routes](/quest/m2/fleet-physics-collision-and-autonomy.md) - provides the shared yard layout spec and in-world 3D pilot beacons
- [Upgrade Fleet yard visuals, materials, and agent liveries within the GPU budget](/quest/m2/fleet-visual-overhaul.md) - supplies the calibrated orthographic yard map image
- [Harden Fleet video admission, failure recovery, and teleop](/quest/m2/fleet-video-admission-and-teleop.md) - sibling `fleet/web` admission & video recovery fixes
- [Retire CARLA, delete v1 FFI shim, and merge shared/gpu-bridge into root workspace](/quest/m2/retire-carla.md) - waits on Fleet polish and `moq-dev/moq.dev#455`
