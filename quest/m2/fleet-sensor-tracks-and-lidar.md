# [M] Add per-agent Fleet sensor manifests, on-demand LiDAR track, and LiDAR-only robots

## Goal

Establish Fleet's per-agent multi-sensor MoQ architecture (`fleet/{agentId}/sensors` track `lidar`, zero bandwidth and zero raycasts until toggled on): give `robot-04` and `robot-05` **LiDAR-only** sensing (no RGB camera, freeing GPU encoder slots and driven directly via a live WebGL2 3D point-cloud view), expose on-demand solo 3D LiDAR on the remaining robots and cars, and add a Midnight Tide **Track Layer Switcher** showing live per-track kbps dropping to `0` when unchecked—immediately unblocking [retiring standalone `pointcloud/`](/quest/m2/retire-pointcloud.md).

## Plan

Settled decisions (2026-12-31, maintainer `/quest-plan` Fleet multi-sensor review; split 2027-01-01, maintainer `/quest-plan` vision backlog audit):
- ✅ Split the original multi-sensor quest into two independently landable `[M]` quests: this quest ships per-agent manifests, binary `sensor.sock`, LiDAR-only robots, WebGL2 3D LiDAR view, and the Layer Switcher first (unblocking `retire-pointcloud.md`); [fleet-lidar-projection-and-path-overlays.md](/quest/m2/fleet-lidar-projection-and-path-overlays.md) adds RGB+LiDAR chase-camera projection, the 2D minimap LiDAR sweep, and the `overlay` path/proximity track (rejected: keeping both halves in one `[XL]` PR).
- ✅ Assign mixed sensors across the 16 agents rather than uniform RGB-only cameras: `robot-04` and `robot-05` are **LiDAR-only** (`cameras: []`, freeing GPU encoder slots too); `robot-01`..`robot-03` and `car-01`..`car-06` have RGB (`front`) + LiDAR; `drone-01`..`drone-05` have RGB (`front`) (with Thermal IR added in `/quest/m4/fleet-thermal-camera-overlay.md` and `overlay` paths/proximity added across all 16 agents in `/quest/m2/fleet-lidar-projection-and-path-overlays.md`) (rejected: making all robots LiDAR-only or giving every agent every sensor, so viewers experience both pure-LiDAR driving and RGB+LiDAR sensor switching/fusion).
- ✅ Publish non-video sensor tracks on one per-agent MoQ broadcast `fleet/{agentId}/sensors` with an independent `lidar` track (binary quantized 3D point cloud, `max_age: 250 ms`). It falls under the existing `fleet` publish JWT prefix (`fleet/README.md`) and wires directly into `Worker::watch` (`DemandGate`) so unsubscribed tracks execute zero raycasts and emit zero bytes.
- ✅ Stream binary LiDAR frames from `fleet/sim` to `fleet/worker` over a dedicated length-prefixed Unix stream socket (`FLEET_SENSOR_SOCKET` / `--sensor-socket`, defaulting next to `sim.sock`, mode `0600`) rather than base64-encoding 15 KB scans inside the NDJSON `sim.sock` pose stream (rejected: bloating the 30 Hz NDJSON pose loop or blowing past `IPC_MAX_LINE`).

Implementation guidance:
- **Per-agent sensor manifest & wire contract (`fleet/WIRE.md`, `fleet/fixtures/`, `fleet/sim/`, `fleet/worker/`):**
  - Replace `fleet/worker`'s uniform `--cameras` assumption (`fleet/worker/src/worker.rs:208`, `fleet/worker/src/cli.rs`) with per-agent capability declarations sent by `fleet/sim` in its initial pose/hello (`cameras: [str]`, `sensors: ["lidar", ...]`), keeping `fleet/worker` strictly validating single-segment names and opening `gpu-bridge` streams only for cameras each agent actually declares.
  - Replace `self.cameras.chunks(self.per_agent)` in `fleet/worker/src/worker.rs` `publish()` with per-agent grouping by `camera.agent` (since cameraless agents have 0 cameras while others have 1+), and update `fleet/sim/tests/contract_test.py:42` so it validates each agent's declared cameras rather than assuming `{agent}/front` on every agent.
  - Extend `fleet/status` agent entries with optional `sensors: Array<{ id: string, active: boolean }>` alongside `cameras` (additive JSON field, extensible for `overlay` in the follow-up quest).
  - Add `{"type":"sensor_demand","agent":str,"lidar":bool}` on `sim.sock` (`fleet/worker` → `fleet/sim`), updated from `track::Demand` in `Worker::demand()` and cleared on disconnect or world park. Include all sensor `track::Demand` handles in `Worker::watch` so a viewer watching a LiDAR-only robot wakes the simulator and parks cleanly when the last viewer leaves.
  - Wire `FLEET_SENSOR_SOCKET` / `--sensor-socket` through `fleet/run/stack.py` alongside `sim.sock` and `bridge.sock`. Frame each binary LiDAR scan on `sensor.sock` in a lightweight transport envelope (`[agent_index: u16, payload_len: u32, payload]`, outside the MoQ payload) so the worker routes interleaved scans from multiple agents unambiguously to each `fleet/{agentId}/sensors` broadcast.
- **On-demand, fleet-bounded LiDAR raycast producer (`fleet/sim/fleet_simulator.gd`):**
  - When `lidar` demand is `false` for an agent, perform **zero** raycasts and send nothing.
  - Enforce a **fleet-wide per-tick ray budget** (e.g. `<= 2048` rays/tick total across all demanded LiDAR agents, staggered round-robin across ticks so every active agent scans smoothly at `min(15 Hz, budget / active_lidar_agents)` without stalling the 30 Hz physics/video main thread even when all 11 LiDAR tracks are demanded simultaneously — or move the ray sweep to native code if profiling warrants). Cast rays via `PhysicsDirectSpaceState3D.intersect_ray` against the solid yard & agent collision shapes in `fleet/sim/`, excluding the scanning agent's own `RID`.
  - Pack each MoQ LiDAR payload as a versioned little-endian binary frame (`[version=1, flags, timestamp_us, origin_xyz, origin_yaw, camera_pos_xyz, camera_quat_xyzw, camera_fov_deg, min_xyz, max_xyz, count, packed_points]`, reusing the compact quantized 10-byte/point format proven in `pointcloud/rs/src/wire.rs` with height/distance/surface-class intensity) with strict max-point and max-byte bounds on both sender and decoder. Including the chase camera's live world transform (`camera_pos`, `camera_quat`, `camera_fov_deg`) and `timestamp_us` now lets the follow-up RGB+LiDAR projection quest reuse the exact same wire format with zero schema churn.
- **WebGL2 LiDAR renderer & Track Layer Switcher (`fleet/web/`):**
  - Port the lightweight WebGL2 point-cloud renderer (`pointcloud/web/src/renderer.ts` shaders, Depth/Intensity/Class color ramps, zero idle RAF when hidden/paused) into `fleet/web/src/lidar.ts`, carrying over the known hardening fixes from standalone `pointcloud/web`: guard `canvas.clientHeight === 0` against `NaN` orbit math, only call `event.preventDefault()` on `wheel` in `compact` mode when the embed is focused/active so scrolling a host page is not hijacked, and handle + test `webglcontextlost`/`webglcontextrestored`.
  - **LiDAR-only agents (`cameras.length === 0`):** Mount the interactive WebGL2 3D LiDAR stage as the primary view (default chase-locked behind a crisp chassis silhouette marker, with optional orbit) and keep `FleetController` (`fleet/web/src/fleet.ts`) enabling keyboard/gamepad/touch driving cleanly with `cameras: []` (disabling `Watch.Player` without treating missing cameras as an error).
  - **RGB + LiDAR agents:** Keep RGB as the default primary view and let the viewer switch to solo 3D LiDAR via the **Track Layer Switcher** (unsubscribing RGB so RGB drops to `0 kbps`, and unsubscribing LiDAR when returning to RGB so LiDAR drops to `0 kbps`).
  - **Track Layer Switcher UI (`fleet/web/src/views.ts`, `fleet/web/src/style.css`):** Add clean Midnight Tide layer toggle chips (`RGB`, `LiDAR`) with live per-track measured bitrate (`kbps`, showing `0 kbps` / idle when unchecked). On `compact` and 320–390 px coarse-pointer layouts, collapse the switcher into a single `"Layers"` tap popover so `just fleet-layout-smoke` has zero overlap.
- **Benchmark, smoke & mechanical proofs:**
  - Update `fleet/worker/examples/fleet_probe.rs` (skipping `front.hang` for cameraless agents instead of requiring `cameras[0]` on all 16, and verifying `sensors/lidar` for LiDAR-only agents), `fleet/run/acceptance.py` (adjusting expected camera counts to the 14 front-camera agents plus LiDAR demand coverage), and `fleet/README.md`'s acceptance baseline description.
  - Add cross-language golden and hostile binary vectors for the LiDAR frame and socket envelope in `fleet/fixtures/`, exercised by `fleet/worker`, `fleet/web` (`wire.test.ts`), and `just fuzz-wire`.
  - Extend `fleet/sim/tests/sanity.gd` to assert: zero raycasts while `lidar` demand is `false`; non-empty hits against yard walls/containers/agents when `lidar` demand is `true`; sensor demand resets on disconnect/park; LiDAR-only robots wake/park properly; and 30 Hz tick stability when all 11 LiDAR tracks are demanded simultaneously.
  - Add `fleet/web` unit tests covering zero-height `NaN` guard, compact wheel scroll safety, `webglcontextlost`/`webglcontextrestored`, cameraless driving, and per-track subscribe/unsubscribe.
  - Update `fleet/web/smoke.ts`, `fleet/web/remote-smoke.ts`, and `fleet/web/layout.ts` to test piloting a LiDAR-only robot (`robot-04`), switching an RGB+LiDAR agent to 3D LiDAR and back, and checking compact/touch layer-popover layout.

Verification when executing:
- Run `just ci`, `just fuzz-wire`, `just fleet-headless`, `just fleet-layout-smoke`, `just check-pack-consumer`, `just fleet-smoke`, and `just fleet acceptance` on a Linux GPU host (stopping and restarting `fleet-worker.service` on `nixos` if benchmarking there).

## Hosts

- linux - `just fleet-headless`, `just fleet-smoke`, and `just fleet acceptance` require a Linux GPU host to run Godot raycasts, the binary sensor socket, and full browser smokes

## Required

- [Build MoQ Fleet minimap, live pilot presence, and Midnight Tide teleop UI](/quest/m2/fleet-minimap-and-ui-redesign.md) - establishes the MoQ minimap and Midnight Tide stage console that host the Track Layer Switcher

## Related

- [Add RGB+LiDAR projection, minimap sweep, and path/proximity overlay tracks to Fleet](/quest/m2/fleet-lidar-projection-and-path-overlays.md) - layers RGB+LiDAR projection, minimap sweep, and `overlay` path/proximity tracks onto this foundation
- [Add on-demand Thermal IR camera track and RGB/Thermal overlay to Fleet](/quest/m4/fleet-thermal-camera-overlay.md) - adds the `Thermal` video track into the same Track Layer Switcher once CARLA retires
- [Retire standalone pointcloud/ demo after Fleet LiDAR ships](/quest/m2/retire-pointcloud.md) - removes standalone `pointcloud/` as soon as this quest ships LiDAR
- [Retire CARLA, delete v1 FFI shim, and merge shared/gpu-bridge into root workspace](/quest/m2/retire-carla.md) - follow-on enhancement; does not block CARLA cutover once core Fleet polish lands
