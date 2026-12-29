# Godot 4 multi-robot, drone, and vehicle fleet simulator

## Goal

Replace CARLA/UE4.26 with a fast, realistic, open-source Godot 4 Forward+ fleet teleoperation simulator (`fleet/`) supporting 16+ simultaneously simulated vehicles, wheeled robots, and quadcopter drones that anonymous visitors on `moq.dev` and `kixel.ai` can monitor on a live map/grid and remotely take over with zero login.

## Plan

Decided 2026-12-28 (orchestrator, delegated AFK authority, from `docs/fleet-engine-spike.md` and [issue #21](https://github.com/moq-dev/demos/issues/21)):
- ✅ Adopt **Godot 4 Forward+** as the renderer/scene/asset runtime (60 fps at 16 agents / 32 on-demand cameras on both AMD RX 9070 at 960 MiB VRAM and NVIDIA RTX 3070 Ti, vs Bevy + Rapier3D missing 30 fps across all 16-agent runs).
- ✅ Keep the **Godot-to-`moq-video` Vulkan zero-copy bridge** (`bridge-gate.md`) as a hard prerequisite gating `fleet/sim`, `worker.md`, and `web.md` (run in parallel on the pinned NDJSON IPC and MoQ JSON contracts below) → `packaging-and-acceptance.md`. If the minimal Godot C++ module/patch cannot cleanly provide the Vulkan handoff on published `moq-video` (without an unmaintainable engine fork or CPU readback), stop and bring evidence back before promoting the rest of the epic.
- ✅ Use **exclusive control leases per agent with automatic watchdog handback + spectator mode** (rather than CARLA's shared input averaging), because averaged 3D drone thrust/pitch/yaw inputs make multi-robot/drone control unflyable, and with 16+ agents visitors can pick a free vehicle or spectate an active pilot cleanly (MoQ Boy keeps anarchy for crowd-control demos).

Decided 2026-12-28 (maintainer, `/quest-back`):
- ✅ Build a thin Godot 4 C++ engine module + minimal patch (mirroring `carla/build/plugin/MoqBridge`) to expose the `SubViewport` Vulkan image copy, barrier, and timeline-semaphore handoff into the shared GPU bridge and published `moq-video`, built reproducibly via Nix/container (rejected: waiting indefinitely on Godot upstream GDExtension Vulkan sync APIs; pivoting to custom Rust Vulkan/wgpu or Bevy).

Decided 2026-12-28 (maintainer, `/quest-plan`):
- ✅ Unify `carla/bridge` and `fleet/bridge` into one shared Vulkan GPU bridge crate (`shared/gpu-bridge/`) + single C ABI header with selectable `nvenc`/`vulkan` backend and encoder-capacity `Admission`, retiring `fleet/bridge`'s forked protocol/socket/slot modules before the Godot C++ module lands (rejected: dropping the Rust↔Rust Unix video socket to publish MoQ in-process inside Godot; keeping `fleet/bridge` as a duplicate standalone workspace).

Decided 2026-12-29 (afk, `/quest-afk`):
- ✅ Amend the 2026-12-28 single-header boundary on `shared/gpu-bridge/`: expose a clean, fail-closed v2 header (`shared/gpu-bridge/include/gpu_bridge.h`: explicit `GpuBridge*` handle with `abi_version`/`struct_size`/backend/`Admission`, atomic slot-import open with duplicate-FD guard and `*fd = -1` consumption, linear `GpuBridgeLease`, tri-state `wanted`) for Godot 4 Fleet (`bridge-gate.md`), while keeping `carla/include/carla_bridge.h` frozen as a thin `carla-v1` compat shim inside `shared/gpu-bridge/` (retired when CARLA retires) so CARLA never needs a 60 GB UE4.26 Shipping rebuild per `VISION.md` (rejected: keeping one shared v1 header that forces Godot Fleet onto CARLA's leaking singleton and raw slot-index ABI; breaking `carla_bridge.h` and rebuilding UE4.26). Why: gives Fleet a misuse-resistant C ABI before Godot C++ code exists while keeping CARLA untouched in appliance mode.

Decided 2026-12-28 (resource/concurrency audit, `/quest-plan`):
- ✅ Pin the sim↔worker Unix-socket NDJSON IPC contract below so `fleet/sim` runs in parallel with the relay worker and web player once `bridge-gate.md` passes (all converging into `packaging-and-acceptance.md`), removing serial hops from the fleet critical path without relaxing the `bridge-gate.md` renderer gate.

Decided 2026-12-28 (maintainer, `/quest-plan` interview):
- ✅ Split `teleop.md` (`[M]`) into parallel `worker.md` (`[S]`, Rust `fleet/worker`) and `@moq/demo-fleet` (`[S]`, TypeScript) on the pinned `fleet/status` and `viewer/fleet` MoQ JSON contract below, keeping both behind `bridge-gate.md` alongside `fleet/sim` so post-gate work fans out 3-way while preserving the Godot Vulkan bridge kill-switch (rejected: unblocking teleop work ahead of `bridge-gate.md`; keeping `teleop.md` combined).

### Shared Fleet Architecture & Wire Contract

- **Process boundary (sharing one GPU bridge crate with `carla/`):**
  - `shared/gpu-bridge` (loaded inside our patched Godot 4 build via a thin C++ engine module linking its v2 `gpu_bridge.h` C ABI header) owns GPU render-target copy, hardware H.264 encode via published `moq-video` (`vulkan` / `nvenc`), encoder session-budget gating, and a local Unix-socket server (`FLEET_BRIDGE_SOCKET`, defaulting to `${XDG_RUNTIME_DIR:-/tmp}/fleet-sim/bridge.sock`, with each camera registered as stream `{agentId}/{camera}`) carrying camera demand toggles and compressed H.264 packets (`bridge-gate.md` proves this end-to-end with a standalone MoQ test publisher).
  - `fleet/sim` (Godot 4 scene, `fleet/sim`) owns the 30 Hz physics/autonomy world and exposes a local Unix-socket line-delimited JSON (NDJSON) IPC server.
  - `fleet/worker` (Rust, `worker.md`) owns the MoQ relay connection: it consumes compressed video packets from `shared/gpu-bridge`, exchanges NDJSON poses/commands with `fleet/sim`, publishes all MoQ broadcasts, and enforces exclusive control leases.
  - `fleet/web` (TypeScript, `@moq/demo-fleet`, `web.md`) consumes `fleet/{agentId}/{camera}.hang` and `fleet/status` over MoQ and publishes exclusive viewer commands to `viewer/fleet/{agentId}/{driverId}`.
- **Sim ↔ Worker NDJSON IPC Contract (enabling `fleet/sim` and `worker.md` to build in parallel after `bridge-gate.md`):**
  - **Transport & socket path:** Local Unix stream socket (`AF_UNIX`, `SOCK_STREAM`) carrying UTF-8 newline-delimited JSON objects (`\n`). Configured via `FLEET_SIM_SOCKET` / `--sim-socket`, defaulting to `${XDG_RUNTIME_DIR:-/tmp}/fleet-sim/sim.sock` (parent directory mode `0700`).
  - **Coordinates & units:** Godot right-handed **Y-up** world metres (`+X` right, `+Y` up, `-Z` forward); orientation (`yaw`, `pitch`, `roll`) in **radians**; `speed` in **m/s**. Commands share these axes: drone `vy` climbs and `vz` is negative forward, and positive `steer`, `angular`, and `yaw_rate` turn left (counter-clockwise from above).
  - **`fleet/sim` → `fleet/worker` (30 Hz):** `{"type":"pose","seq":u64,"timestamp_us":u64,"parked":bool,"agents":[{"id":str,"kind":"car"|"robot"|"drone","x":f64,"y":f64,"z":f64,"yaw":f64,"pitch":f64,"roll":f64,"speed":f64,"estopped":bool,"cmd_seq":u64|null}]}` where `"cmd_seq"` is `null` while autonomous and echoes the latest accepted command's `cmd_seq` while under teleop so `fleet/worker` can compute control RTT.
  - **`fleet/worker` → `fleet/sim`:**
    - `{"type":"control","agent":str,"cmd_seq":u64,"kind":"car","throttle":f32,"steer":f32,"brake":f32}` (clamped `[-1, 1]` / `[0, 1]`)
    - `{"type":"control","agent":str,"cmd_seq":u64,"kind":"robot","linear":f32,"angular":f32}` (clamped `[-1, 1]`)
    - `{"type":"control","agent":str,"cmd_seq":u64,"kind":"drone","vx":f32,"vy":f32,"vz":f32,"yaw_rate":f32}` (clamped `[-1, 1]`)
    - `{"type":"release","agent":str}` (return agent to autonomous patrol), `{"type":"estop","agent":str,"active":bool}`, `{"type":"respawn","agent":str}`, and `{"type":"park","active":bool}` (park/wake 30 Hz simulation when zero viewers watch).
  - **Disconnect safety:** When the worker's IPC connection closes or drops unexpectedly, `fleet/sim` must immediately zero pending teleop inputs and release every externally controlled agent back to autonomous patrol (and clear lease-scoped `estop`) so a worker crash/restart never leaves a vehicle or drone stuck holding its last command.
- **MoQ Broadcasts (enabling `worker.md` and `web.md` to build in parallel after `bridge-gate.md`):**
  - `fleet/{agentId}/{camera}.hang` — H.264 renditions `sd` (426×240, map previews) and `hd` (1280×720, focused POV), encoded strictly on demand (0 frames rendered/encoded while unwatched).
  - `fleet/status` — broadcast carrying one `status` track (`moq-json` snapshot, `with_deltas(false)`, deflate; when parked, emit one `parked: true` snapshot and publish no further snapshots until demand resumes so `seq`/`timestamp_us` do not churn while idle):
    - `{"version":1,"seq":u64,"timestamp_us":u64,"parked":bool,"capacity":{"hd_active":u32,"hd_max":u32|null,"sd_active":u32,"sd_max":u32|null,"degraded":bool},"agents":[{"id":str,"kind":"car"|"robot"|"drone","cameras":[{"id":str,"video_state":"ok"|"sd_fallback"|"unavailable"}],"pose":{"x":f64,"y":f64,"z":f64,"yaw":f64,"pitch":f64,"roll":f64,"speed":f64},"lease":{"mode":"autonomous"|"piloted","driver_id":str|null,"estopped":bool,"cmd_seq":u64|null,"cmd_sent_ms":u64|null}}]}`
    - Never expose spoofable lease secrets or raw publisher identities in `fleet/status`.
  - `viewer/fleet/{agentId}/{driverId}` — anonymous viewer control broadcast (`control` JSON track, one command per MoQ group, `maxAge: 250 ms`, 250 ms heartbeat) claiming an exclusive lease keyed by `(driverId, publisher identity)` while active and releasing automatically on a 1 s missing-heartbeat watchdog, a 30 s unchanged-command idle timeout, explicit `release`, or disconnect:
    - `{"type":"control","seq":u64,"sent_ms":u64,"kind":"car","throttle":f32,"steer":f32,"brake":f32}` (`throttle`/`steer` in `[-1, 1]`, `brake` in `[0, 1]`)
    - `{"type":"control","seq":u64,"sent_ms":u64,"kind":"robot","linear":f32,"angular":f32}` (clamped `[-1, 1]`)
    - `{"type":"control","seq":u64,"sent_ms":u64,"kind":"drone","vx":f32,"vy":f32,"vz":f32,"yaw_rate":f32}` (clamped `[-1, 1]`)
    - `{"type":"release","seq":u64,"sent_ms":u64}`, `{"type":"estop","seq":u64,"sent_ms":u64,"active":bool}`, `{"type":"respawn","seq":u64,"sent_ms":u64}`
    - Lease-scoped `estop` clears automatically on `estop: false`, `respawn`, `release`, or lease expiry.
- **Embeddability:** `@moq/demo-fleet` follows `shared/ui/EMBED.md` (`./element` + `./embed`, compact 16:9 stage, borrowed `Moq.Connection`, inherited semantic CSS tokens with Midnight Tide defaults).
