# [M] Fix Stage producer bugs and prove cross-engine wire/lease parity

## Goal

Fix the pilot-loop CPU spin and blackholed paths in `stage/mujoco`, the telemetry div-by-zero, non-monotonic timestamps, and `StateEncoder` validation/state-corruption bugs in `stage/godot`, align the cross-language manifest/control/quaternion contract across Python, Rust, and TypeScript, and lock lease and control parity under a shared differential harness plus real `Simulation`/`Scene` pytest coverage.

## Plan

Settled decisions (2026-12-31, orchestrator `/quest-plan` bug hunt):
- ✅ Pin `control` parsing and `Lease` state machines across Python (`stage/mujoco/moq_stage_mujoco/control.py`), Rust (`stage/godot/rs/src/teleop.rs` + `shared/rs/src/lease.rs`), and TypeScript (`stage/web/src/{wire,teleop}.ts`) with a shared cross-language differential test suite alongside the existing binary `state` differential suite (rejected: maintaining independent hand-written tests that already drifted on E-stop rejection, `ik_target.bounds`, `gripper` range, and duplicate JSON keys).
- ✅ Delete the duplicated 4th binary decoder in `stage/fixtures/verify.test.ts:103-173` and import `stage/web/src/wire.ts`'s real decoder instead (rejected: keeping a test-only decoder copy that already omits `manifestRevision > 0` and multiple-director checks).

Implementation guidance:
- **MuJoCo producer (`stage/mujoco/moq_stage_mujoco/`):**
  - In `__main__.py:72-78,95-109`, add bounded backoff on non-shutdown `moq.Error` in `follow()` (avoiding 100% asyncio CPU spin), clean up finished tasks from `pilots` on exit so paths are not permanently blackholed on reconnect, cap concurrent pilot tasks, and await demand transitions while parked instead of polling `publisher.tick()` at 30 Hz (`__main__.py:130-136`).
  - Fix binary64 quaternion overflow/underflow in `geometry.py:22-30` (`normalize_quat`), `stage/web/src/wire.ts:35-41` (`normalizedQuat`), and `stage/godot/rs/src/wire.rs:65` (`quaternion`) by scaling components by an exact power of two (`2^k`) *only* when the squared length overflows (`!isFinite`) or underflows (`0` with non-zero components), preserving exact bit-for-bit tie rounding on normal quaternions (`stage/web/differential.ts:116-131`) while rejecting zero/non-finite quaternions cleanly.
- **Godot producer (`stage/godot/project/stage.gd`, `stage/godot/rs/src/{main,wire,teleop}.rs`):**
  - Guard `stage.gd:289` (`now - sample_start > 0`) against division by zero emitting `INF`/`null` JSON; bind `videoTextures` by entity reference/ID instead of positional `entities[1].id` (`stage.gd:236`); orthonormalize rover `Basis` periodically (`stage.gd:265`).
  - Clamp `timestamp_us` strictly monotonic in `stage/godot/rs/src/main.rs:278` (matching MuJoCo `producer.py:118-119`), `break` the reader loop on `Err` (`main.rs:407-415`), and ensure `stream()` (`main.rs:311-356`) cannot starve lease expiry or demand checks under heavy pose traffic.
  - Fix `StateEncoder::encode` (`stage/godot/rs/src/wire.rs:281-356`): explicitly reject `NaN`/non-finite/zero-quaternion delta records instead of letting `NaN > threshold` silently drop them, and validate/encode *before* mutating `self.entities`, `self.cameras`, `self.revision`, and `self.last_keyframe_us` so a failed `encode()` never corrupts baseline state.
  - Align cross-language contract discrepancies: make `bounds` optional on `Control::IkTarget` (`teleop.rs:14-18`), allow any positive `targetHz` (`main.rs:119`, not hardcoded `30`), unify `gripper` out-of-range and duplicate-JSON-key handling across Python/Rust/TS, and tighten `Scene::parse` (`main.rs:117-177`) to validate `bounds`, `cameraPolicy`, `initialTransform`, `parentId` cycles, camera projection (`fovDeg`/`near`/`far`), `videoTextures`, and `environment` matching `stage/web`.
- **Mechanical proofs:**
  - Replace the hand-rolled decoder in `stage/fixtures/verify.test.ts` with the real `wire.ts` decoder and add invalid golden vectors for `manifestRevision === 0` and multiple `directorActive` cameras.
  - Add a cross-language differential test suite for `control` parsing and `Lease` transitions across Python, Rust, and TypeScript (including alternating rejected `Motion` while E-stopped, expiry handbacks, duplicate keys, and optional `bounds`).
  - Extend `stage/mujoco/tests/test_wire_fuzz.py` with extreme quaternion magnitudes (`1e±200`), add `StateEncoder::encode` `NaN`/zero-quat and post-error preservation proptests in `stage/godot/rs/src/wire.rs`, and add pytest coverage exercising real `Simulation` and `Scene` (`simulator.py`, `scene.py`) in `stage/mujoco/tests/`.

Verification when executing:
- Run `just ci`, `just fuzz-wire`, `just stage-smoke`, and `just stage-godot`.

## Related

- [Harden shared/rs ExclusiveLease and ViewerFollower invariants](/quest/m2/harden-shared-rs-lease-and-follower.md) - shared Rust `ExclusiveLease` fixes
- [Harden Stage web renderer lifecycle, state sync, and teleop safety](/quest/m3/stage-web-renderer-sync-and-teleop.md) - companion `stage/web` quest
