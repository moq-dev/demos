# [S] Remove E-Stop from Fleet

## Goal

Delete E-Stop end-to-end from Fleet (`fleet/web`, `fleet/worker`, `fleet/sim`, `fleet/fixtures`, `fleet/WIRE.md`, and Fleet smokes), leaving direct teleop plus `Respawn` and `Release`. Keep `shared/rs` `ExclusiveLease` E-Stop support intact for `stage/`.

## Plan

Settled decisions (2026-12-31, maintainer `/quest-plan` Fleet review):
- ✅ Delete E-Stop completely across the Fleet UI, worker, simulator, and wire contract rather than hiding only the button (rejected: keeping dead `estop` / `estopped` wire fields and state paths that add complexity and bugs without product value).
- ✅ Keep `shared/rs/src/lease.rs` E-Stop support intact because `stage/` still requires `estop` / `reset_estop` in its v1 wire contract (`stage/README.md`).

Implementation guidance:
- **Wire contract & fixtures (`fleet/WIRE.md`, `fleet/fixtures/{control,ipc,status}.json`):**
  - Remove the `estop` command from `viewer/fleet/{agentId}/{driverId}` and `fleet/worker` → `fleet/sim` IPC, and remove `estopped` from `fleet/sim` pose lines and `fleet/status` lease snapshots.
  - Update golden and hostile test vectors in `fleet/fixtures/` and regenerate/align property tests (`fleet/web/src/wire.test.ts`, `fleet/worker/tests/`).
- **Simulator (`fleet/sim/fleet_simulator.gd`, `fleet/sim/tests/sanity.gd`):**
  - Remove `estopped` agent state, `_set_estop()`, and `message_type == "estop"` handling from `fleet_simulator.gd`.
- **Worker (`fleet/worker/src/{sim,status,teleop,worker}.rs`):**
  - Remove `estop` command parsing/forwarding and `estopped` status/pose serialization in `fleet/worker`, mapping only `Motion`, `Respawn`, and `Release` onto `ExclusiveLease`.
- **Web (`fleet/web/src/{schemas,controls,fleet,views}.ts`, tests, smokes):**
  - Remove `estop` from `ControlInput`, `estopped` from `FleetStatusSchema` (Zod strips unknown keys by default, so clients stay resilient while the live `nixos` worker upgrades), `FleetControl.estop()` and `#estop` state, `FleetController.estop()`, the `E-Stop` and `Resume` buttons in `PovView`, and the `"e-stopped"` HUD segment.
  - Update `fleet/web/src/{controls,element.isolated,schemas,wire}.test.ts`, `fleet/web/smoke.ts`, and `fleet/web/remote-smoke.ts` (and `fleet/README.md` teleop description).

Verification when executing:
- Run `just ci`, `just fleet-headless`, `just fleet-layout-smoke`, and `just fleet-smoke` on a Linux GPU host.

## Hosts

- linux - `just fleet-headless` and `just fleet-smoke` require a Linux GPU host to verify the Godot simulator and Fleet stack end-to-end

## Related

- [Harden Fleet video admission, failure recovery, and teleop](/quest/m2/fleet-video-admission-and-teleop.md) - sibling Fleet teleop hardening quest (E-Stop bug bullets removed in favor of deleting E-Stop here)
- [Build MoQ Fleet minimap, live pilot presence, and Midnight Tide teleop UI](/quest/m2/fleet-minimap-and-ui-redesign.md) - redesigned action bar omits E-Stop/Resume
- [Retire CARLA, delete v1 FFI shim, and merge shared/gpu-bridge into root workspace](/quest/m2/retire-carla.md) - waits on Fleet polish and `moq-dev/moq.dev#455`
