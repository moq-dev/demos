# [M] Add Fleet yard collisions, smooth physics, chase cameras, and calm routes

## Goal

Fix Fleet's driving feel and spatial clarity in `fleet/sim/`: give every yard obstacle, perimeter boundary, and agent real collision; replace instant-velocity jerky motion with smooth vehicle-specific kinematics; replace frantic overlapping routes with calm, traffic-aware patrol lanes; switch default agent cameras to collision-aware 3rd-person chase cameras so you immediately know whether you're piloting a car, robot, or drone; add an in-world 3D piloted indicator on active agents; and share one declarative yard layout for exact 3D↔minimap alignment.

## Plan

Settled decisions (2026-12-31, maintainer `/quest-plan` Fleet review):
- ✅ Use a 3rd-person chase camera by default for every agent kind (showing the full car, robot, or drone silhouette and nearby obstacles) rather than a forward-mounted hoodless POV (rejected: 1st-person POV with frame elements, or adding a POV/chase toggle right away, because chase cam immediately solves both vehicle identity and collision visibility without extra wire/UI state).
- ✅ Keep collision geometry, 3D yard props, and 2D minimap coordinates derived from one structured layout definition (`fleet/sim/yard_layout.json`, packaged in `fleet/build/default.nix` and mirrored into `fleet/web/src/yard_layout.json` with a byte-equality test so `fleet/web/tsconfig.pkg.json`'s `rootDir: "."` builds cleanly while preventing silent drift).

Implementation guidance:
- **Shared layout packaging (`fleet/sim/yard_layout.json`, `fleet/build/default.nix:150-156`, `fleet/web/`):**
  - Add `yard_layout.json` to the explicit `fleet-sim` fileset in `fleet/build/default.nix:150-156` so `res://yard_layout.json` is present in packaged and `just fleet-headless` runs.
  - Keep a checked-in copy in `fleet/web/src/yard_layout.json` (or generated sync) and add a unit test asserting it stays identical to `fleet/sim/yard_layout.json`.
- **Full yard & agent collision (`fleet/sim/fleet_simulator.gd`):**
  - Currently only the warehouse facade has a `StaticBody3D` (`fleet_simulator.gd:224-232`) and drones move by raw `body.position += body.velocity * delta` (`fleet_simulator.gd:650,679`), letting vehicles pass through containers, bollards, crates, light poles, docks, and each other.
  - Add static `CollisionShape3D` bodies for every solid yard element (warehouse building/roof/docks, every shipping container, pallet/crate stacks, bollards, light poles, and solid yard perimeter fences/walls).
  - Match each agent's `CollisionShape3D` to its real visual footprint (oriented box/capsule for cars matching the truck chassis, AMR chassis shape for robots, rotor-span cylinder/sphere for drones).
  - Switch drones to `move_and_slide()` in both teleop and autonomy, keeping a minimum ground clearance (`y >= 1.5 m`) and ceiling bound so drones collide cleanly with buildings, containers, poles, and other drones.
  - Keep inter-agent collisions enabled and dampen impact speeds cleanly instead of letting bodies tunnel or jitter.
  - Make `_respawn_agent()` occupancy-safe: place agent home spots off active patrol lanes (or search a nearby collision-free offset when `home` is occupied) so respawning never drops a vehicle inside another solid body.
- **Smooth, non-jerky physics & kinematics (`fleet/sim/fleet_simulator.gd`):**
  - Replace instant velocity jumps (`fleet_simulator.gd:633-655`) with continuous acceleration, deceleration, coasting drag, and rate-limited steering:
    - **Cars:** Bicycle/Ackermann-style steering with smoothed steering angle, bounded throttle/brake/coast acceleration, speed-dependent turn rate (no turning in place at zero speed, no sideways skidding), subtle visual pitch/roll suspension lean, and calm speeds (~3.5 m/s autonomous, ~5.5 m/s teleop max).
    - **Robots (AMRs):** Smooth linear and angular velocity ramping with crisp in-place rotation and bounded acceleration (~1.6 m/s autonomous, ~2.5 m/s teleop max).
    - **Drones:** Smoothly damped 3D velocity & yaw-rate interpolation in both teleop and autonomy (with aerodynamic drag and realistic visual pitch/roll banking proportional to horizontal acceleration, ~2.8 m/s autonomous, ~4.5 m/s teleop max).
- **Calm, coherent routes & blocker passing (`fleet/sim/fleet_simulator.gd`):**
  - Replace the overlapping head-on car paths, tiny 10 m loops (`car-05`), and bollard/crate-crossing robot paths (`fleet_simulator.gd:273-299`) with separated, legible yard zones: one-way outer/inner road loops for cars with wide turning radii, dedicated warehouse loading-apron & aisle lanes for AMRs, and layered altitude patrol rings for drones.
  - Replace abrupt waypoint snaps and the oscillating `avoidance * 1.8` repulsive spike (`fleet_simulator.gd:674`) with smooth pure-pursuit cornering, forward-arc yielding/slowdown, and brief pauses at loading bays.
  - Prevent single-pilot gridlock: if an autonomous agent yields behind a stopped blocker (e.g. a piloted vehicle parked in the lane) for more than a bounded wait (~3–4 s), execute a slow lateral pass/detour around the blocker (using lane width/clearance checks) instead of queuing forever. Reserve stuck-respawn strictly for genuinely wedged autonomous agents.
- **3rd-person chase cameras & in-world live-pilot beacons (`fleet/sim/fleet_simulator.gd`):**
  - Frame each agent's `sd`/`hd` camera as a spring-damped 3rd-person chase camera behind and above the vehicle (car: truck cab/box + road ahead; robot: AMR chassis/wheels/payload; drone: quadcopter body & spinning rotors + yard below) with a physics raycast spring-arm pull-in so the camera never clips inside walls or containers.
  - Add a visible in-world 3D piloted indicator on every agent (e.g., roof lightbar / glowing beacon ring / ground halo that lights up bright cyan/amber while `agent["teleop"]` is true and dims/turns off while autonomous) so anyone watching or flying over the yard can see which other agents are controlled by live humans.
- **Smoke alignment (`fleet/web/smoke.ts`):**
  - Replace the hardcoded home coordinates (`fleet/web/smoke.ts:15-19`) with values read from `yard_layout.json`, and adjust the smoke movement/yaw hold durations and thresholds to match the new bounded acceleration and speed-dependent car steering.
- **Mechanical proofs (`fleet/sim/tests/sanity.gd`, `fleet/sim/tests/contract_test.py`):**
  - Verify every yard obstacle and perimeter collider blocks cars, robots, and drones (driving straight into a container, bollard, warehouse wall, perimeter wall, or another agent stops/slides without penetration).
  - Verify occupancy-safe respawn when another agent occupies `home`.
  - Verify bounded tick-to-tick acceleration and yaw-rate during step teleop inputs and autonomous cornering (proving smoothness mechanically).
  - Run a deterministic headless 60 s autonomous simulation asserting zero inter-agent overlaps, zero obstacle penetrations, zero out-of-bounds excursions, and zero stuck-respawns — plus a scenario with a piloted car parked in the main road loop proving trailing autonomous cars cleanly pass/detour instead of gridlocking.
  - Verify the in-world piloted beacon toggles on teleop claim/release and chase cameras stay clear of obstacles.

Verification when executing:
- Run `just ci`, `just fleet-headless`, and `just fleet-smoke` on a Linux GPU host.

## Hosts

- linux - `just fleet-headless` and `just fleet-smoke` require a Linux GPU host to run Godot and verify collisions, physics, and chase cameras

## Required

- [Remove E-Stop from Fleet](/quest/m2/fleet-remove-estop.md) - removes Fleet E-Stop from `fleet_simulator.gd` before rewriting its physics and cameras

## Related

- [Upgrade Fleet yard visuals, materials, and agent liveries within the GPU budget](/quest/m2/fleet-visual-overhaul.md) - upgrades the yard materials, lighting, and liveries on top of this layout
- [Build MoQ Fleet minimap, live pilot presence, and Midnight Tide teleop UI](/quest/m2/fleet-minimap-and-ui-redesign.md) - consumes the shared yard layout coordinates for the 2D MoQ minimap
- [Retire CARLA, delete v1 FFI shim, and merge shared/gpu-bridge into root workspace](/quest/m2/retire-carla.md) - waits on Fleet polish and `moq-dev/moq.dev#455`
