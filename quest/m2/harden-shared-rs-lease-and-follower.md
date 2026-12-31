# [S] Harden shared/rs ExclusiveLease and ViewerFollower invariants

## Goal

Fix the lease-expiry and E-stop state-mutation bugs in `shared/rs/src/lease.rs` and the slot-leak and cancel-race bugs in `shared/rs/src/viewer.rs`, update `fleet/worker` and `stage/godot/rs` callers to handle expiry handbacks explicitly, and lock every invariant under `proptest` and `just fuzz-wire`.

## Plan

Settled decisions (2026-12-31, orchestrator `/quest-plan` bug hunt):
- ✅ Return a structured outcome from `ExclusiveLease::accept()` (e.g. `AcceptResult { applied: bool, expired: bool }`, or equivalent enum) instead of silently discarding `self.expire(now)`'s `bool` return value (rejected: requiring every caller to remember to call `expire(now)` manually before `accept(...)`, which `stage/godot/rs/src/teleop.rs` already missed).
- ✅ Keep rejected `LeaseCommand::Motion` while `holder.estopped == true` strictly side-effect-free on `holder.heartbeat`, `holder.changed`, and `holder.command` (rejected: continuing to advance idle/watchdog timers on rejected motion, which lets an E-stopped pilot hold an exclusive lease indefinitely and overwrites `parked` with `Motion` instead of `Estop`).

Implementation guidance:
- **`shared/rs/src/lease.rs` (`ExclusiveLease::accept`, lines 104–121):**
  - Capture `let expired = self.expire(now);` and surface it to callers in the return value.
  - When `holder.estopped` is `true` and the incoming command is `LeaseCommand::Motion(_)`, return without updating `holder.heartbeat`, `holder.changed`, or `holder.command` (matching `stage/README.md:141,158` and `stage/mujoco/moq_stage_mujoco/control.py:130-131`).
  - Update `stage/godot/rs/src/teleop.rs:193-214` to emit release/clear-echo when `accept()` reports an expiry handback, and delete the manual pre-`accept` `expire()` workaround in `fleet/worker/src/teleop.rs:155-156`.
- **`shared/rs/src/viewer.rs` (`ViewerFollower` & `Reader`, lines 48–162):**
  - Notify `ViewerFollower::run` when a `Reader` task terminates (e.g. `handler.read()` returns `Ok`/`Err` while still announced, or `following.available()` returns `Err(moq_net::Error::Closed)`) so `readers` removes the finished entry, calls `handler.left()` immediately rather than waiting for `Event::Absent`, and promotes the next path from `waiting` under `max_viewers`.
  - In `Reader::start` (`viewer.rs:124-143`), avoid setting `active = Some(new_viewer)` before `handler.read(&new_viewer, ...)` is actually entered (or check `cancelled` before activating `new_viewer`), so `Reader::stop()` never invokes `handler.left()` for a viewer whose `read()` never started.
- **Mechanical proofs:**
  - Add `-p moq-demos-common` to `just fuzz-wire` (`justfile:61`).
  - Extend `shared/rs/tests/model.rs` with `proptest` state-machine checks covering: alternating rejected `Motion` commands while E-stopped never extending deadlines or mutating `parked`; `accept()` expiry handback reporting; `DemandGate` track closure (`Err(moq_net::Error::Closed)`), empty track sets, and join/leave flapping; and `ViewerFollower` `max_viewers` queueing/eviction, `accepts()` filtering, reader-exit slot release, and strict `read()`/`left()` pairing under cancellation races.

Verification when executing:
- Run `just ci` and `just fuzz-wire`.

## Related

- [Harden Fleet video admission, failure recovery, and teleop](/quest/m2/fleet-video-admission-and-teleop.md) - consumes `ExclusiveLease` and `ViewerFollower`
- [Fix Stage producer bugs and prove cross-engine wire/lease parity](/quest/m3/stage-producers-and-wire-parity.md) - consumes `ExclusiveLease` in `stage/godot/rs` and shares lease semantics with Python
