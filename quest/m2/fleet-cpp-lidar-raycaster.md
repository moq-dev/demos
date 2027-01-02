# [M] Replace Fleet GDScript LiDAR raycasting crutch with a C++ raycaster

## Goal

Eliminate `fleet/sim/lidar.gd`'s fleet-wide `MAX_RAYS = 1536` sharing crutch (which degrades 11-agent LiDAR sweeps 6× to 256 points/sweep and causes 2× single-agent tick jitter) by moving LiDAR and proximity raycasting into compiled C++ in `fleet/build/module/`, sustaining full-resolution `1,536`-point sweeps at `15 Hz` across all 11 LiDAR vehicles simultaneously within `< 1 ms/tick`—while keeping the `1,536`-point per-sweep wire format stable and fixing the `u16` quantization wrap and headless null-`bridge` crash.

## Plan

Decided 2027-01-01 (Orchestrator, `/quest-plan` root-causes & physics-limits):
- ✅ Time-box direct C++ `PhysicsDirectSpaceState3D::intersect_ray(RayParameters, RayResult)` as a baseline measurement, and plan on a compiled analytical C++ raycaster against the yard's ~70 primitives (`fleet/sim/yard_layout.json` static AABBs/cylinders + 16 dynamic agent OBBs/cylinders) verified by a differential test against GodotPhysics3D (rejected: keeping the `MAX_RAYS = 1536` GDScript cap; silently breaking the `1,536`-point per-sweep wire format and viewer bandwidth budget in `fleet/worker/src/lidar.rs` / `fleet/fixtures/lidar.json`).

Physical budget & baseline:
- **Current bottleneck (`fleet/sim/lidar.gd:4-12, 54-126`, `fleet/sim/fleet_simulator.gd:746-765`):** Interpreted GDScript casts up to `1,536` LiDAR + `216` radar `space.intersect_ray()` calls per `33.3 ms` tick (`46,080+` rays/s), allocating a 6-entry heap `Dictionary` + RTTI `is CharacterBody3D` check + `sqrt` per ray (`~4.6–7.7 ms` main-thread CPU/tick, 14–23% of frame budget). Because of this cost, `MAX_RAYS = 1536` splits rays across watched agents (`256`–`307` rays/sweep at 11 agents) and alternates odd/even ticks (causing 2× frame-time spikes with 1 watched agent).
- **Hardware physics target:** 11 LiDAR vehicles × `1,536` rays × `15 Hz` (5–6 vehicles/tick at `30 Hz` sim) = `~8,450` rays/tick (`253,440` rays/s). Hitting `< 1.0 ms/tick` requires **`<= 118 ns/ray`** (on ~70 primitives, analytical SIMD/C++ ray-AABB + ray-cylinder tests are `~20–50 ns/ray`, `< 0.5 ms/tick` on one core and `< 0.15 ms/tick` parallelized across cores).
- **Wire budget:** Keeping `1,536` max points/sweep (`15.4 KB/sweep` × `15 Hz` = `~1.85 Mbps` per watched LiDAR track) preserves `fleet/fixtures/lidar.json`, `fleet/worker/src/lidar.rs`, and `@moq/demo-fleet` compatibility with zero breaking wire changes.

Implementation guidance:
- **Bug fixes (do first / keep regardless):**
  - Clamp `unit.x`/`unit.y`/`unit.z` to `[0, 65535]` (`clampi(roundi(unit.* * 65535), 0, 65535)`) so out-of-bounds hits never wrap `u16` (`lidar.gd:114-116` and C++ encoder).
  - Guard `bridge.call("monotonic_time_us")` in `fleet_simulator.gd:764` when `bridge` is null (headless/stock Godot).
  - Derive LiDAR quantization `LOW`/`HIGH` bounds from `layout.bounds` in `yard_layout.json` and read camera `fov` from the camera config instead of hardcoding `LOW`/`HIGH` (`lidar.gd:11-12`) and `fov = 60.0` (`lidar.gd:95`).
  - Fix proximity radar vertical coverage (`fleet_simulator.gd:748-761` and the C++ radar raycaster): casting solely at `y = body.position.y` (`0.46–0.55 m`) flies right over every pallet (`0.16 m`), dock (`0.21 m`), and dock bumper (`0.27 m`) in `yard_layout.json:14-36`; cast at bumper/wheel clearance height (or take the minimum across low + mid clearance rays, and check drone vertical bounds) so collidable obstacles are never reported clear.
- **C++ raycaster in `fleet/build/module/`:**
  - First measure direct C++ `PhysicsDirectSpaceState3D::intersect_ray(params, result)` writing directly into a preallocated `PackedByteArray` (`uint8_t*`) with no `Dictionary`/`Variant` allocations and collision-layer bit checks.
  - If direct C++ `intersect_ray` exceeds `1.0 ms/tick` at `8,450` rays/tick (expected), implement the analytical C++ raycaster against the yard's static primitives (loaded once from the simulator's `yard_layout.json` geometry) plus the 16 dynamic agent transforms updated each tick, writing the exact binary `sensor.sock` packet directly in C++.
  - Move the 36-ray per-agent proximity/radar sweep (`fleet_simulator.gd:750-762`) onto the same C++ raycaster.
  - Add a **differential parity test** (in `fleet/sim/tests/` or C++ module test) comparing the analytical C++ raycaster against GodotPhysics3D across random poses/directions/agent placements, failing closed on any geometry or surface-class mismatch.
- **Lift fleet-wide degradation & odd/even jitter:**
  - Remove the fleet-wide `MAX_RAYS = 1536` sharing cap so every watched LiDAR vehicle casts a full `1,536`-point sweep at `15 Hz` (staggered smoothly across ticks so 1 watched agent doesn't spike alternating frames, and 11 watched agents never drop to 256 points).
  - Update the old 1,536-ray sharing contract in `fleet/WIRE.md:37-39`, `fleet/README.md:16-17`, and the `fleet ray budget exceeded` assertion in `fleet/sim/tests/sanity.gd:560` to reflect the new per-sweep full-resolution budget.
- **Measurement & hillclimb gate:**
  - Freeze a repeatable benchmark measuring simulator tick time (p50/p95/p99), rays/sec, and `just fleet acceptance --json` (0, 1, and 11 LiDAR tracks) before and after on AMD. Keep only measured gains; revert any complexity that does not beat the C++ baseline.

Verification when executing:
- Run `just ci`, `just fleet-headless`, `just fleet-bridge-gpu`, `just fleet-smoke`, and before/after `just fleet acceptance` on AMD (final solo NVIDIA acceptance waits on CARLA retirement).

## Hosts

- linux - builds the patched Godot engine module and runs `just fleet-headless`, `just fleet-bridge-gpu`, `just fleet-smoke`, and `just fleet acceptance`

## Required

- [Report encoder limits and configs from gpu-bridge and fix Fleet worker/Godot idle and teardown](/quest/m2/fleet-gpu-bridge-ipc-cleanup.md) - parked PR `#180` modifies `fleet_simulator.gd` and `fleet/build/module/`, so sequencing after it avoids rebasing both

## Related

- [Retire CARLA, delete v1 FFI shim, and merge shared/gpu-bridge into root workspace](/quest/m2/retire-carla.md) - final solo NVIDIA acceptance runs once CARLA leaves `nixos`
- [Eliminate Fleet Web WebGL2 VBO thrash, Canvas2D projection blowup, and layout reflows](/quest/m2/fleet-web-render-and-layout-hot-path.md) - viewer-side LiDAR rendering hot path
- [Rewrite Fleet worker admission, teleop, IPC, and sensor cores in native Rattle](/quest/m5/fleet-worker-rattle-core.md) - mirrors `sensor.sock` payload limits if wire limits ever change
