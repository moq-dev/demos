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
    - Autonomous (`leaseState === "autonomous"`): clean kind accent (`#6de3ff` car, `#ffc14a` robot, `#c084fc` drone).
    - Piloted by you (`leaseState === "piloted"`): glowing active ring + `"You"` badge (remove the old `.agent--piloted { opacity: 0.7 }` dimming).
    - Piloted by another viewer (`leaseState === "spectator"`): distinct live-pilot badge/pulse (replacing the bare `.agent--spectator` dashed border) so human-driven vehicles stand out across the whole yard immediately.
  - Support click-to-focus and hover-to-preview (tooltip with agent ID, kind, speed/altitude, pilot status). In narrow/full layouts, allow a compact corner minimap; in `compact` touch mode (320–390 px wide, 180 px tall), collapse the minimap behind a single tap toggle button rather than permanently covering the camera or touch pads.
- **Unmistakable Live Pilot Presence (`fleet/web/src/{views,style}.css`):**
  - Surface a yard-wide live status header (e.g. active pilot count + total agents online, e.g. `"2 live pilots · 16 agents"`).
  - Map `leaseState` accurately on roster items and minimap markers: `piloted` → `"You"` pill, `spectator` → high-contrast `"Live pilot"` pill, `autonomous` → `"Auto"` pill, plus a clear `"No video"` badge when unavailable.
  - **Never render raw `lease.driver_id` text** (it is an untrusted, arbitrary-length anonymous MoQ path segment chosen by the visitor). Derive a fixed-format short label (e.g. 4-char hex hash or safe callsign like `Pilot #3a7f`) from `driver_id` for display so visitors cannot inject abusive or layout-breaking text into other viewers' UI.
  - On `PovView`, when focused on an agent controlled by someone else (`leaseState === "spectator"`), display a clear **Spectating live driver** banner/pill (showing only the derived short tag) with a one-click **"Jump to free [car/robot/drone]"** action instead of burying `"spectator"` inside a lowercase dot-separated string.
- **Clear Agent Identity, Icons & Midnight Tide Console (`fleet/web/src/{icons,views,style}.ts/css`):**
  - Create a crisp inline SVG icon module (`fleet/web/src/icons.ts`) with distinct icons for `car`, `robot`, `drone`, and toolbar/status icons (`Respawn`, `Release`, `Pilot`, `Signal/HD`, `Gamepad`, `Altitude`).
  - **POV Stage Header & Telemetry:** Show the focused agent's **kind icon + ID + human-readable vehicle label** (e.g. `car-01 · Delivery Truck`, `robot-03 · Warehouse AMR`, `drone-02 · Quadcopter`) alongside clear status pills (`Controlling` vs `Click or press WASD to drive` vs `Spectating`) and structured telemetry chips (speed, drone altitude `Y`, HD/SD badge, video latency, control RTT).
  - **Kind-Specific Control Hints:** Show a clean, compact keycap bar beneath or along the bottom of the stage that adapts to the focused vehicle kind (`Car: W/S gas & reverse · A/D steer · Space brake`, `Robot: W/S drive · A/D turn`, `Drone: WASD fly · Q/E yaw · Shift/Space altitude`) and highlights active keys in real time from `control.held`. Hide keyboard hints on coarse-pointer (`pointer: coarse`) and `compact` touch stages so touch pads remain unobstructed.
  - **Styled Action Bar & Roster:** Style `Respawn` and `Release` (no `E-Stop`/`Resume`, per `/quest/m2/fleet-remove-estop.md`) as cohesive Midnight Tide buttons with icons; upgrade the agent list into a sleek, scannable roster grouped or filterable by kind (`All` / `Cars` / `Robots` / `Drones`) with icons, status pills, speed/altitude, and camera-availability cues.
  - **Compact touch ergonomics:** At 320–390 px `compact` touch widths (`just fleet-layout-smoke`), keep the stage uncluttered — single compact header/status line, `Respawn`/`Release` actions, optional on-tap minimap toggle, zero keyboard hints, and unobstructed `>= 48 px` touch pads that never shift as telemetry changes.
- **Smoke & test alignment (`fleet/web/{smoke,remote-smoke,layout}.ts`):**
  - Update `fleet/web/smoke.ts` and `fleet/web/remote-smoke.ts` selectors (disambiguating roster buttons vs minimap markers with explicit `data-*` / `aria-label` roles, and updating HUD chip assertions for HD/SD, spectator state, and control RTT) so both local and remote live smokes stay green.
  - Add unit tests (`fleet/web/src/map.test.ts`, `fleet/web/src/element.isolated.test.ts`) covering world-metre projection, derived pilot tag safety (asserting raw `driver_id` is never rendered), `piloted` vs `spectator` classification, kind icon/control-hint selection, spectator quick-jump, and zero idle RAF when hidden/paused.
  - Extend `fleet/web/layout.ts` (`just fleet-layout-smoke`) to verify desktop, narrow, mobile touch (320/390 px), and compact modes render the minimap (or its compact toggle), kind icons, pilot presence banners/pills, and control hints with zero overlap or clipping.

Verification when executing:
- Run `just ci`, `just fleet-layout-smoke`, `just check-pack-consumer`, and `just fleet-smoke` on a Linux GPU host.

## Hosts

- linux - `just fleet-smoke` requires a Linux GPU host to verify the updated browser selectors and remote-smoke helpers end-to-end

## Required

- [Remove E-Stop from Fleet](/quest/m2/fleet-remove-estop.md) - removes E-Stop/Resume buttons and `estopped` status before redesigning `fleet/web`
- [Add Fleet yard collisions, smooth physics, chase cameras, and calm routes](/quest/m2/fleet-physics-collision-and-autonomy.md) - provides the shared `yard_layout.json` coordinates for the 2D MoQ minimap

## Related

- [Upgrade Fleet yard visuals, materials, and agent liveries within the GPU budget](/quest/m2/fleet-visual-overhaul.md) - supplies the calibrated orthographic yard map image (minimap works with its vector layer before or alongside it)
- [Harden Fleet video admission, failure recovery, and teleop](/quest/m2/fleet-video-admission-and-teleop.md) - sibling `fleet/web` admission & video recovery fixes
- [Retire CARLA, delete v1 FFI shim, and merge shared/gpu-bridge into root workspace](/quest/m2/retire-carla.md) - waits on Fleet polish and `moq-dev/moq.dev#455`
