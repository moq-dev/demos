# [M] Park Godot Fleet simulator to zero idle GPU/CPU and cut Forward+ multi-viewport render cost

## Goal

Make a parked Fleet simulator burn near-zero CPU and zero GPU swapchain presents (replacing the 30 Hz `1280×720` blank Weston CPU blit and 870 FFI/socket polls/s with a `64×64` root window + `RenderingServer.render_loop_enabled = false` + C++ event-driven wake), and cut active 14-viewport Forward+ render cost through profiled shadow-caster culling, cached `.glb`/shared meshes, active-only `_sync_cameras()`, batched `_flush()`, exact rational `simulation_us`, `flock` socket locking, and event-driven `stack.py` startup readiness.

## Plan

Decided 2027-01-01 (Orchestrator, `/quest-plan` root-causes & physics-limits):
- ✅ Sequence this quest after [`/quest/m2/fleet-gpu-bridge-ipc-cleanup.md`](/quest/m2/fleet-gpu-bridge-ipc-cleanup.md) because its parked branch (`#180`) edits the same `fleet_simulator.gd`, `fleet_bridge.cpp`, `register_types.cpp`, and `stack.py` files (rejected: racing `#180` on the same files).
- ✅ Do **not** blindly cut directional shadow resolution before profiling; cull exterior/trim shadow casters and share meshes first, and reduce shadow map resolution only if GPU profiling proves shadow fillrate is still the limiter—with explicit visual review of before/after frames (rejected: unprofiled quality cuts).

Physical budget & baseline:
- **Parked idle draw (`fleet/sim/fleet_simulator.gd:48, 450-470, 481-505, 647-658`, `project.godot:8-11`, `fleet/run/stack.py:107-120`):** `_park_world()` only calls `set_physics_process(false)`, leaving Godot's Vulkan render loop running at `30 Hz` with `--disable-vsync` presenting a **`1280×720` (`3.69 MB/f × 30 fps = 110 MB/s`)** blank root window into `weston --backend=headless --renderer=gl` (CPU compositing!) plus ~870 FFI/socket polls/s. Target: **0 swapchain presents/s** and **< 0.5% CPU / idle GPU power** while parked.
- **14-viewport Forward+ render cost (`fleet/sim/fleet_simulator.gd:136-267, 369-388, 677-711`, `yard.gd:26-45, 189-225`, `project.godot`):** Default `4096×4096` 2-split directional shadows render up to **28 shadow cascades/frame** (including 288 exterior fence pickets and decorative racks/cones in `yard.gd:189-225` and small vehicle trim); `_load_visual()` re-parses `.glb` files `16×` (duplicating vertex/index/PBR textures 5–6× in VRAM); `_box()`/`_cylinder()` allocate ~250 unique primitive meshes (~3,500 main + ~3,500 shadow draw calls across 14 viewports); `_sync_cameras()` allocates 14 `PhysicsRayQueryParameters3D` and runs 14–42 raycasts/tick even when 0 cameras are watched; `_send_json()` flushes per overlay (`7` `write()` syscalls/tick instead of `1`).
- **Startup & timing crutches (`fleet/run/stack.py:42-49, 172-182`, `fleet_simulator.gd:413-418, 715`):** `appears()`/`reachable()` spin on `sleep(0.05)` loops; `_is_listening()` scans `/proc/net/unix` with a racy suffix match; `simulation_us += 33333` drifts `-36 ms/hour` vs `30 Hz`.

Implementation guidance:
- **True Godot idle parking:**
  - Set `project.godot` root window size to `64×64` (matching Weston) since root viewport has `disable_3d = true`.
  - Add C++ event-driven idle sleep (`poll()`/`epoll()` on `sim.sock` + bridge demand wakeup pipe/eventfd) in `fleet/build/module/` and toggle `RenderingServer.render_loop_enabled = false` when parked (restoring immediately on wakeup, with zero dropped connect/park transitions).
- **Profiled Forward+ 14-viewport optimization:**
  - Capture baseline GPU frame/pass timings and VRAM on AMD (`just fleet acceptance --json` at 0, 1, 4, 8, 14 cameras).
  - Disable `cast_shadow` on exterior decorative scenery (`yard.gd` fences/racks/cones) and tiny vehicle trim (headlights, stripes, bumpers).
  - Cache the 3 parsed `.glb` scenes in `_load_visual()` and share `Mesh` + primitive `BoxMesh`/`CylinderMesh` resources across agents (eliminating 5–6× VRAM duplication and enabling batching/instancing).
  - Skip unwatched agents in `_sync_cameras()` during normal ticks (reusing one preallocated `PhysicsRayQueryParameters3D` and snapping `arm = desired` on activation), while keeping a `force_all: bool = false` option used by offline/no-viewer callers `_capture_demo_views` (`fleet_simulator.gd:896-906`) and `fleet/sim/tests/sanity.gd:303, 377` so screenshots and sanity checks always get live camera poses.
  - Only if shadow fillrate remains a measured bottleneck after caster culling, test `2048` / `1024` directional shadow size and visually inspect captured frames for shadow quality before keeping.
- **IPC, timing & startup cleanup:**
  - Batch `_flush()` once at the end of `_physics_process()`, checking `ipc_outbox.is_empty()` backpressure **once before** the overlay loop (instead of per-overlay at `fleet_simulator.gd:721-723`, which would skip the 2nd+ overlay once the 1st queues into `ipc_outbox`), and add a multi-overlay unit/sanity test confirming several simultaneously demanded overlays all flush every tick (plus an optional 16-agent `overlay` stage in `fleet/run/acceptance.py`).
  - Guard `_control_agent` (`fleet_simulator.gd:562`) and `_respawn_agent` (`:605`) with `if parked: return`, clear `teleop`/`control` inside `_park_world()`, and remove the duplicate `main_scene` declaration in `fleet/sim/project.godot:5-6, 23-24`.
  - Compute exact rational `simulation_us = (sequence * 1_000_000) / SIM_HZ`.
  - Replace `_is_listening()` `/proc/net/unix` suffix scan with `flock` on a `.lock` sidecar file (matching `shared/gpu-bridge`).
  - Replace `stack.py`'s `sleep(0.05)` polling in `appears()`/`reachable()` with a readiness pipe/fd (and capped exponential backoff on worker restart).
- **Measurement & hillclimb gate:** Compare before/after `just fleet acceptance --json` (parked CPU/GPU/W, 14-camera capture-to-encoded p50/p95/p99, sim CPU %, GPU %, VRAM MiB) on AMD (and NVIDIA once CARLA retires). Keep only measured gains; revert anything inside noise.

Verification when executing:
- Run `just ci`, `just fleet-headless`, `just fleet-bridge-gpu`, `just fleet-smoke`, and before/after `just fleet acceptance`.

## Hosts

- linux - requires a Linux GPU host to profile Forward+ rendering, verify C++ parked wakeup, and run `just fleet-bridge-gpu`, `just fleet-smoke`, and `just fleet acceptance`

## Required

- [Report encoder limits and configs from gpu-bridge and fix Fleet worker/Godot idle and teardown](/quest/m2/fleet-gpu-bridge-ipc-cleanup.md) - `#180` modifies the same `fleet_simulator.gd`, `fleet_bridge.cpp`, `register_types.cpp`, and `stack.py` files

## Related

- [Retire CARLA, delete v1 FFI shim, and merge shared/gpu-bridge into root workspace](/quest/m2/retire-carla.md) - enables final solo NVIDIA acceptance measurement
- [Optimize Fleet gpu-bridge and worker media/IPC hot paths](/quest/m2/fleet-bridge-and-worker-hot-path.md) - sibling post-IPC-cleanup bridge/worker hot-path quest
