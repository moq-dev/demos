# [M] Rewrite Fleet worker admission, teleop, IPC, and sensor cores in native Rattle

## Goal

After Fleet's IPC cleanup and per-agent LiDAR sensor manifest quests settle the worker's protocols, rewrite all pure state machines and wire codecs in `fleet/worker`—camera admission and primary-vs-thermal priority (`admission.rs`), viewer teleop parsing/clamping/echo queues (`teleop.rs`, built on `rattle/demos_lease`), simulator NDJSON pose/overlay parsing and superseding command `Outbox` (`sim.rs`), binary `sensor.sock` envelope/LiDAR validation, per-agent monotonic `Timebase`/IDR gating (`video.rs`), and status snapshot construction (`status.rs`)—into a proven native Rattle crate (`rattle/fleet_core`) consumed by `fleet/worker` via transitional `mir2rs`.

## Plan

Decided 2027-01-01 (Orchestrator, `/quest-plan` Rattle/`snek` rewrite):
- ✅ Sequence this quest after [`/quest/m2/fleet-gpu-bridge-ipc-cleanup.md`](/quest/m2/fleet-gpu-bridge-ipc-cleanup.md) and [`/quest/m2/fleet-sensor-tracks-and-lidar.md`](/quest/m2/fleet-sensor-tracks-and-lidar.md) so `rattle/fleet_core` models the settled post-cleanup admission (without obsolete 30 Hz `Renewals` polling) and per-agent sensor manifests + binary `sensor.sock` + shared per-agent `Timebase` from day one (rejected: porting pre-cleanup `Renewals` polling and uniform `--cameras` assumptions only to rewrite them immediately).

Implementation guidance:
- **Native Rattle `rattle/fleet_core` (`rattle/fleet_core/`, depending on `rattle/demos_lease` and `rattle/gpu_bridge_core`):**
  - `admission`: port `Admission` (`requested`, `granted`, `settled`, `outstanding`, `missing`, `VideoState::{Ok, SdFallback, Unavailable}`) and primary-camera priority rules (if Thermal IR from `/quest/m4/fleet-thermal-camera-overlay.md` has landed, include primary-over-thermal preemption).
  - `teleop`: port `Input` validation (`seq` strict monotonicity, `<= 2^53 - 1` safe-integer bounds, `Motion` kind match + finite axis clamping `[-1, 1]` / `[0, 1]`), `UNANSWERED` (`64`) bounded echo queue, `cmd_seq` numbering, and `Teleop` state transitions directly over `rattle/demos_lease::ExclusiveLease`.
  - `sim`: port `Outbox` command superseding (guaranteeing at most one queued command per `(agent, command_kind)` even under stalled-simulator floods), bounded `MAX_LINE` (`1 MiB`) NDJSON pose/manifest/overlay validation (rejecting non-finite coordinates and invalid single-segment agent/camera/sensor names), and command JSON serialization matching `fleet/fixtures/ipc.json`.
  - `sensor`: port `sensor.sock` binary transport envelope (`[agent_index: u16, payload_len: u32, payload]`) and versioned LiDAR binary frame validation (`fleet/fixtures/`) with strict max-point and max-byte bounds.
  - `video_timeline`: port per-agent `Timebase` shifting across park/wake cycles, straggler P-frame dropping until IDR, and strict monotonicity checks across an agent's video and sensor tracks.
  - `status`: port deterministic `fleet/status` snapshot construction (real `hd_max`/`sd_max` limits, per-agent cameras + active sensors, pilot/echo fields, and monotonic `published_us`).
- **Proof obligations (64-bit Rattle MIR, zero new axioms):**
  - Panic-freedom on all hostile viewer/simulator/sensor inputs (`#![never_panics]`).
  - `Admission` soundness (upgrading `fleet/worker/src/admission/model.rs`): unsolicited status updates never decrement `outstanding`, pending demands never falsely advertise `SdFallback` as `Ok`, and `missing()` is zero whenever unsettled.
  - `Outbox` boundedness: after any sequence of `push` calls, at most one entry exists per `(agent, kind)` key, and the newest command for that key is retained.
  - `Teleop` invariants (upgrading `fleet/worker/src/teleop/model.rs`): clamped axes lie in `[-1, 1]` (brake in `[0, 1]`), `sent` queue length never exceeds `UNANSWERED`, and every command handed back releases the agent cleanly.
  - `Timebase` monotonicity: shifted timestamps emitted on a live track strictly increase across park/wake cycles, and no non-keyframe publishes while `!live`.
- **Transitional `mir2rs` integration in `fleet/worker`:**
  - Wire `fleet/worker/src/{admission.rs,teleop.rs,sim.rs,status.rs,video.rs}` to call `mir2rs`-generated `fleet_core`, preserving all existing unit/proptest/integration tests (`fleet/worker/tests/worker.rs`) and `just fuzz-wire`.

Verification when executing:
- Prove `rattle/fleet_core` cleanly (`snek prove --check`), refresh/upload MIR, and run `just ci`, `just fuzz-wire`, and (on a Linux GPU host) `just fleet-smoke`.

## Hosts

- linux - `fleet/worker` is Linux-only (`#![cfg(target_os = "linux")]`); proves `rattle/fleet_core` and runs `just ci` + `just fuzz-wire`

## Required

- [Bootstrap snek workspace and rewrite ExclusiveLease in native Rattle](/quest/m5/bootstrap-snek-workspace.md) - establishes root `snek.toml`, `just check-rattle`, and `rattle/demos_lease`
- [Report encoder limits and configs from gpu-bridge and fix Fleet worker/Godot idle and teardown](/quest/m2/fleet-gpu-bridge-ipc-cleanup.md) - removes 30 Hz `Renewals` polling and settles `Event::Limits`/`Config` before porting
- [Add per-agent Fleet sensor manifests, on-demand LiDAR track, and LiDAR-only robots](/quest/m2/fleet-sensor-tracks-and-lidar.md) - introduces per-agent sensor manifests, binary `sensor.sock`, and shared per-agent `Timebase`
- [Rewrite gpu-bridge protocol, capacity, and slot-lifecycle cores in native Rattle](/quest/m5/gpu-bridge-rattle-core.md) - supplies shared `rattle/gpu_bridge_core` IPC protocol types without duplicating wire definitions

## Related

- [Rewrite Fleet worker as a standalone native Rattle binary](/quest/m5/fleet-worker-native-rattle-bin.md) - consumes `rattle/fleet_core` directly in the standalone native Rattle binary
- [Add RGB+LiDAR projection, minimap sweep, and path/proximity overlay tracks to Fleet](/quest/m2/fleet-lidar-projection-and-path-overlays.md) - if landed first, include `overlay` validation in `rattle/fleet_core`
- [Add on-demand Thermal IR camera track and RGB/Thermal overlay to Fleet](/quest/m4/fleet-thermal-camera-overlay.md) - if landed first, include primary-over-thermal admission priority in `rattle/fleet_core`
