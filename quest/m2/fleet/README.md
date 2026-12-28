# Godot 4 multi-robot, drone, and vehicle fleet simulator

## Goal

Replace CARLA/UE4.26 with a fast, realistic, open-source Godot 4 Forward+ fleet teleoperation simulator (`fleet/`) supporting 16+ simultaneously simulated vehicles, wheeled robots, and quadcopter drones that anonymous visitors on `moq.pro`, `moq.dev`, and `kixel.ai` can monitor on a live map/grid and remotely take over with zero login.

## Plan

Decided 2026-12-28 (orchestrator, delegated AFK authority, from `docs/fleet-engine-spike.md` and [issue #21](https://github.com/moq-dev/demos/issues/21)):
- ✅ Adopt **Godot 4 Forward+** as the renderer/scene/asset runtime (60 fps at 16 agents / 32 on-demand cameras on both AMD RX 9070 at 960 MiB VRAM and NVIDIA RTX 3070 Ti, vs Bevy + Rapier3D missing 30 fps across all 16-agent runs).
- ✅ Keep the **Godot-to-`moq-video` Vulkan zero-copy bridge** (`bridge-gate.md`) as a hard prerequisite gating scene, teleoperation, and acceptance work. If Godot cannot expose the required Vulkan synchronization cleanly on published `moq-video`, stop and bring evidence back before promoting the rest of the epic.
- ✅ Use **exclusive control leases per agent with automatic watchdog handback + spectator mode** (rather than CARLA's shared input averaging), so one anonymous visitor cleanly pilots a robot, drone, or vehicle while unlimited spectators watch on demand.

### Shared Fleet Contract (Bridge, Scene, Teleop)

- **Broadcasts:**
  - `fleet/{agentId}/{camera}.hang` — H.264 renditions `sd` (426×240, map previews) and `hd` (1280×720, focused POV), encoded strictly on demand (0 frames rendered/encoded while unwatched).
  - `fleet/status` (or per-agent `status` track) — JSON snapshot (`moq-json`) carrying agent IDs, kind (`car` | `robot` | `drone`), pose (`x`, `y`, `z`, `yaw`, `pitch`, `roll`, `speed`), autonomy/lease holder, and capacity/fallback state.
  - `viewer/fleet/{agentId}/{driverId}` — anonymous viewer control broadcast (`control` JSON track) claiming an exclusive lease while active and releasing automatically on idle/disconnect.
- **Embeddability:** `@moq/demo-fleet` follows `shared/ui/EMBED.md` (`./element` + `./embed`, compact 16:9 stage, borrowed `Moq.Connection`, inherited semantic CSS tokens with Midnight Tide defaults).
