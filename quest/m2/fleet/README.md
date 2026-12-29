# Godot 4 multi-robot, drone, and vehicle fleet simulator

## Goal

Replace CARLA/UE4.26 with a fast, realistic, open-source Godot 4 Forward+ fleet teleoperation simulator (`fleet/`) supporting 16+ simultaneously simulated vehicles, wheeled robots, and quadcopter drones that anonymous visitors on `moq.pro`, `moq.dev`, and `kixel.ai` can monitor on a live map/grid and remotely take over with zero login.

## Plan

Decided 2026-12-28 (orchestrator, delegated AFK authority, from `docs/fleet-engine-spike.md` and [issue #21](https://github.com/moq-dev/demos/issues/21)):
- ✅ Adopt **Godot 4 Forward+** as the renderer/scene/asset runtime (60 fps at 16 agents / 32 on-demand cameras on both AMD RX 9070 at 960 MiB VRAM and NVIDIA RTX 3070 Ti, vs Bevy + Rapier3D missing 30 fps across all 16-agent runs).
- ✅ Keep the **Godot-to-`moq-video` Vulkan zero-copy bridge** (`bridge-gate.md`) as a hard prerequisite gating `scene.md` and `teleop.md` (run in parallel on the pinned NDJSON IPC contract below, updated by the 2026-12-28 resource/concurrency decision) → `packaging-and-acceptance.md`. If the minimal Godot C++ module/patch cannot cleanly provide the Vulkan handoff on published `moq-video` (without an unmaintainable engine fork or CPU readback), stop and bring evidence back before promoting the rest of the epic.
- ✅ Use **exclusive control leases per agent with automatic watchdog handback + spectator mode** (rather than CARLA's shared input averaging), because averaged 3D drone thrust/pitch/yaw inputs make multi-robot/drone control unflyable, and with 16+ agents visitors can pick a free vehicle or spectate an active pilot cleanly (MoQ Boy keeps anarchy for crowd-control demos).

Decided 2026-12-28 (maintainer, `/quest-back`):
- ✅ Build a thin Godot 4 C++ engine module + minimal patch (mirroring `carla/build/plugin/MoqBridge`) to expose the `SubViewport` Vulkan image copy, barrier, and timeline-semaphore handoff into the shared GPU bridge and published `moq-video`, built reproducibly via Nix/container (rejected: waiting indefinitely on Godot upstream GDExtension Vulkan sync APIs; pivoting to custom Rust Vulkan/wgpu or Bevy).

Decided 2026-12-28 (maintainer, `/quest-plan`):
- ✅ Unify `carla/bridge` and `fleet/bridge` into one shared Vulkan GPU bridge crate (`shared/gpu-bridge/`, [`shared-gpu-bridge.md`](/quest/m2/fleet/shared-gpu-bridge.md)) + single C ABI header with selectable `nvenc`/`vulkan` backend and encoder-capacity `Admission`, retiring `fleet/bridge`'s forked protocol/socket/slot modules before the Godot C++ module lands (rejected: dropping the Rust↔Rust Unix video socket to publish MoQ in-process inside Godot; keeping `fleet/bridge` as a duplicate standalone workspace).

Decided 2026-12-28 (resource/concurrency audit, `/quest-plan`):
- ✅ Pin the sim↔worker Unix-socket NDJSON IPC contract below so `scene.md` and `teleop.md` run **in parallel** once `bridge-gate.md` passes (both still converging into `packaging-and-acceptance.md`), removing one `[M]` serial hop from the fleet critical path without relaxing the `bridge-gate.md` renderer gate.

### Shared Fleet Architecture & Wire Contract

- **Process boundary (sharing one GPU bridge crate with `carla/`):**
  - `shared/gpu-bridge` (loaded inside our patched Godot 4 build via a thin C++ engine module sharing its C ABI header) owns GPU render-target copy, hardware H.264 encode via published `moq-video` (`vulkan` / `nvenc`), encoder session-budget gating, and a local Unix-socket server carrying camera demand toggles and compressed H.264 packets (`bridge-gate.md` proves this end-to-end with a standalone MoQ test publisher).
  - `fleet/sim` (Godot 4 scene, `scene.md`) owns the 30 Hz physics/autonomy world and exposes a local Unix-socket line-delimited JSON (NDJSON) IPC server.
  - `fleet/worker` (Rust, `teleop.md`) owns the MoQ relay connection: it consumes compressed video packets from `shared/gpu-bridge`, exchanges NDJSON poses/commands with `fleet/sim`, publishes all MoQ broadcasts, and enforces exclusive control leases.
- **Sim ↔ Worker NDJSON IPC Contract (enabling `scene.md` and `teleop.md` to build in parallel after `bridge-gate.md`):**
  - **Transport & socket path:** Local Unix stream socket (`AF_UNIX`, `SOCK_STREAM`) carrying UTF-8 newline-delimited JSON objects (`\n`). Configured via `FLEET_SIM_SOCKET` / `--sim-socket`, defaulting to `${XDG_RUNTIME_DIR:-/tmp}/fleet-sim/sim.sock` (parent directory mode `0700`).
  - **Coordinates & units:** Godot right-handed **Y-up** world metres (`+X` right, `+Y` up, `-Z` forward); orientation (`yaw`, `pitch`, `roll`) in **radians**; `speed` in **m/s**.
  - **`fleet/sim` → `fleet/worker` (30 Hz):** `{"type":"pose","seq":u64,"timestamp_us":u64,"parked":bool,"agents":[{"id":str,"kind":"car"|"robot"|"drone","x":f64,"y":f64,"z":f64,"yaw":f64,"pitch":f64,"roll":f64,"speed":f64,"estopped":bool,"cmd_seq":u64|null}]}` where `"cmd_seq"` is `null` while autonomous and echoes the latest accepted command's `cmd_seq` while under teleop so `fleet/worker` can compute control RTT.
  - **`fleet/worker` → `fleet/sim`:**
    - `{"type":"control","agent":str,"cmd_seq":u64,"kind":"car","throttle":f32,"steer":f32,"brake":f32}` (clamped `[-1, 1]` / `[0, 1]`)
    - `{"type":"control","agent":str,"cmd_seq":u64,"kind":"robot","linear":f32,"angular":f32}` (clamped `[-1, 1]`)
    - `{"type":"control","agent":str,"cmd_seq":u64,"kind":"drone","vx":f32,"vy":f32,"vz":f32,"yaw_rate":f32}` (clamped `[-1, 1]`)
    - `{"type":"release","agent":str}` (return agent to autonomous patrol), `{"type":"estop","agent":str,"active":bool}`, `{"type":"respawn","agent":str}`, and `{"type":"park","active":bool}` (park/wake 30 Hz simulation when zero viewers watch).
  - **Disconnect safety:** When the worker's IPC connection closes or drops unexpectedly, `fleet/sim` must immediately zero pending teleop inputs and release every externally controlled agent back to autonomous patrol (and clear lease-scoped `estop`) so a worker crash/restart never leaves a vehicle or drone stuck holding its last command.
- **MoQ Broadcasts:**
  - `fleet/{agentId}/{camera}.hang` — H.264 renditions `sd` (426×240, map previews) and `hd` (1280×720, focused POV), encoded strictly on demand (0 frames rendered/encoded while unwatched).
  - `fleet/status` — JSON snapshot (`moq-json`) carrying agent IDs, kind (`car` | `robot` | `drone`), pose (`x`, `y`, `z`, `yaw`, `pitch`, `roll`, `speed`), autonomy/lease state (without leaking spoofable lease secrets), and encoder capacity/fallback state.
  - `viewer/fleet/{agentId}/{driverId}` — anonymous viewer control broadcast (`control` JSON track) claiming an exclusive lease keyed by `(driverId, publisher identity)` while active and releasing automatically on idle/disconnect.
- **Embeddability:** `@moq/demo-fleet` follows `shared/ui/EMBED.md` (`./element` + `./embed`, compact 16:9 stage, borrowed `Moq.Connection`, inherited semantic CSS tokens with Midnight Tide defaults).
