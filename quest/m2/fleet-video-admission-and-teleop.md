# [M] Harden Fleet video admission, failure recovery, and teleop

## Goal

Fix the broken `sd_fallback` and `unavailable` feedback loops between `fleet/worker` and `fleet/web`, eliminate the Godot camera-failure spin loop and autonomous-patrol lease bug, cap anonymous viewer DoS in `fleet/worker`, and prove the closed-loop worker↔status↔browser behavior mechanically.

## Plan

Settled decisions (2026-12-31, orchestrator `/quest-plan` bug hunt):
- ✅ On `video_state === "unavailable"`, keep `Watch.Player` subscribed (keep `#enabled = true` whenever a camera exists) and surface unavailability in the HUD rather than unsubscribing (rejected: toggling `#enabled = false`, which drops demand to 0, flips `video_state` back to `"ok"` on the next tick causing infinite subscribe/unsubscribe thrash, and permanently deadlocks `Fault::Retry` recovery).
- ✅ On `video_state === "sd_fallback"` for a focused agent, switch `Watch.Player`'s target to `"sd"` so the viewer renders live SD video immediately while holding a zero-byte demand subscription on `"hd"` until `video_state` returns to `"ok"` (rejected: leaving focused `Watch.Player` on `"hd"` showing a black screen; or switching to `"sd"` without holding `"hd"` demand, which causes immediate HD↔SD oscillation).
- ✅ Treat unrecoverable `FleetBridge` / `add_camera()` / `camera_wanted() < 0` failures in `fleet/sim/fleet_simulator.gd` by immediately disabling the failed `SubViewport` (`UPDATE_DISABLED`) and exiting non-zero so the `fleet/run/stack.py` / systemd supervisor restarts the simulator cleanly (rejected: continuing to render dead viewports at 30 Hz and driving an infinite 1 Hz `Open → Error → Close` worker loop).

Implementation guidance:
- **Closed-loop video admission (`fleet/web/src/fleet.ts`, `fleet/worker/src/worker.rs`, `fleet/worker/src/video.rs`, `fleet/worker/src/admission.rs`):**
  - Keep `#enabled` `true` on `unavailable`; during focused `sd_fallback`, display `"sd"` in `Watch.Player` while holding an open `"hd"` track subscription (receiving zero bytes while downgraded) and release that demand handle once `video_state` returns to `"ok"`.
  - Initialize `#enabled` to `false` (or defer setting `#videoPath`) until the first `fleet/status` snapshot arrives so `FleetController` never subscribes to bogus `"fleet/none/front.hang"` (`fleet.ts:32-33`).
  - Delete dead `#runVideo` (`fleet.ts:160-164`), fix `#runControl` (`fleet.ts:171-176`) reading `effect.get(this.control)` while mutating `this.control`, and remove duplicate `track::Demand` clones in `fleet/worker/src/worker.rs:89-115`.
  - In `fleet/worker/src/worker.rs:372`, derive the frame filter from `camera.admission.requested()` alone: accept `requested`, plus SD whenever HD is requested (and accept nothing when `requested == 0`), so switched-off HD IDRs cannot publish after switching to SD, late IDRs cannot anchor `Video::park`'s fresh timebase (`fleet/worker/tests/worker.rs:376-393`), and SD fallback's opening keyframe (`requested = 0b10`, `granted = 0b01`) is still published immediately.
- **Worker viewer bounds & teleop (`fleet/worker/src/worker.rs`, `fleet/sim/fleet_simulator.gd`, `fleet/web/src/{controls,views,schemas}.ts`, `fleet/systemd/fleet-container.service`):**
  - Configure a generous deployment-wide `ViewerFollower { max_viewers: Some(64) }` (4x the 16-agent fleet, backed by disconnected/finished reader slot cleanup from `/quest/m2/harden-shared-rs-lease-and-follower.md`) in `fleet/worker/src/worker.rs:66` and widen/restructure the viewer event channel (`worker.rs:50`, currently `mpsc::channel(1)`) so anonymous viewer floods cannot OOM or stall `Event::Left` departures.
  - In `fleet/sim/fleet_simulator.gd:467-471`, set `agent["teleop"] = true` inside `_set_estop()` so claiming an autonomous agent via `E-Stop` / `Resume` / `Respawn` keeps it in piloted mode instead of resuming autonomous patrol while `mode == "piloted"`.
  - In `fleet/sim/fleet_simulator.gd:349-368`, fail fast if `add_camera()` fails on startup (before opening `sim.sock`), and on `camera_wanted() < 0` or `!FleetBridge.healthy()`, set `SubViewport.UPDATE_DISABLED` and exit non-zero for supervisor restart.
  - Fix `FleetControl.estop()` (`fleet/web/src/controls.ts:199-207`) so `estop(false)` does not pass `held: true` (which suspends the 30 s idle timer) and claiming via `estop` does not emit duplicate or neutral `control` frames before `estop`.
  - In `fleet/web/src/views.ts:75-97,142,159`, disable `E-Stop`/`Resume` while `control.isSpectator()` is true and read `control.viewer` reactively inside `effect.run` (not `.peek()`).
  - Add `.int()` to `timestamp_us` and `cmd_sent_ms` in `fleet/web/src/schemas.ts:11,30` to match `fleet/WIRE.md`; add `SuccessExitStatus=130 143` to `fleet/systemd/fleet-container.service`.
- **Mechanical proofs:**
  - Add a closed-loop test pairing `fleet/worker` admission/status semantics with `FleetController` covering `sd_fallback`, `unavailable`, `Fault::Retry`, and HD→SD rendition switch with stale in-flight IDRs.
  - Add a state-machine test for `fleet/worker` `Admission` + `Renewals` under unsolicited `Event::Status` messages.
  - Extend `fleet/sim/tests/sanity.gd` to replay `fleet/fixtures/ipc.json`, test autonomous→`E-Stop`→`Resume`/`Respawn` staying in teleop, and verify `camera_wanted() < 0` disables the viewport.
  - Extend `fleet/web/src/element.isolated.test.ts` for spectator button disabled states, `Resume` idle timeout, and zero pre-status `"fleet/none/front.hang"` subscription.

Verification when executing:
- Run `just ci`, `just fleet-headless`, and `just fleet-smoke` on a Linux GPU host.

## Hosts

- linux - `just fleet-headless` and `just fleet-smoke` require a Linux GPU host to run Godot and verify the Fleet stack end-to-end

## Related

- [Harden shared/rs ExclusiveLease and ViewerFollower invariants](/quest/m2/harden-shared-rs-lease-and-follower.md) - shared lease and follower fixes used by `fleet/worker`
- [Fix gpu-bridge v2 lifecycle and Godot Vulkan synchronization hazards](/quest/m2/gpu-bridge-vulkan-and-lifecycle.md) - bridge-side admission and failure-signaling fixes
