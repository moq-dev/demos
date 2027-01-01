# [S] Simplify Stage M3 wire parity, CI gating, and renderer lifecycle

## Goal

Cut the premature cross-language complexity and default-CI tax added by [#160](https://github.com/moq-dev/demos/pull/160) while Stage is offline/unlisted, and fix the verified remaining renderer and producer lifecycle bugs from [#158](https://github.com/moq-dev/demos/pull/158) and [#160](https://github.com/moq-dev/demos/pull/160).

## Plan

Decided 2027-01-01 (maintainer, `/quest-plan` 35h audit):
- ✅ Simplify Stage M3 now—drop bit-exact `2^±768` quaternion tie-breaking, delete the duplicate TypeScript lease oracle (`differential-control.ts`) and redundant Python lease oracle, move `stage-differential` out of default `just ci` into `just fuzz-wire`, and fix the Spark resize and idle-RAF bugs (rejected: CI-only cut leaving codec/oracle bloat in place; freezing Stage as-is until a local GPU host returns).

Implementation guidance:
- **Drop `2^±768` bit-exact quaternion tie-breaking:**
  - Simplify quaternion normalization back to standard idiomatic math in `stage/web/src/wire.ts:34-43`, `stage/godot/rs/src/wire.rs:66-88` (deleting the custom `read_quat` Serde deserializer), and `stage/mujoco/moq_stage_mujoco/geometry.py:22-34`.
  - Remove the 7 synthetic tie-case magic vectors and `1e±200` scaling cases in `stage/web/differential.ts:107-121, 346-356`, and remove the float-rounding recipe from `stage/README.md:250-254`.
  - Compare quantized quaternions in `stage/web/differential.ts` within `±1` `i16` LSB (or decoded angular tolerance, since 1 LSB is ~0.0017°) instead of `deepStrictEqual` on raw hex bytes.
- **Delete duplicate lease oracles:**
  - Delete `stage/web/differential-control.ts` (which duplicates `shared/rs/src/lease.rs` and hardcodes MuJoCo's `WORKSPACE` bounds) and remove the lease subcommand branches from `stage_wire_peer.rs` and `stage/mujoco/tests/wire_peer.py` (or diff Python `control.py` directly against Rust `shared/rs/src/lease.rs` without a 3rd TypeScript oracle).
  - Delete `stage/mujoco/tests/test_lease_model.py` (4th lease implementation), folding any unique edge-case assertions into `stage/mujoco/tests/test_control.py`.
- **Move `stage-differential` out of default `just ci`:**
  - Remove `just stage-differential` from `check-stage` in `justfile:33-47` while keeping it in `just fuzz-wire` (`justfile:49-60`), so unrelated commits do not compile `stage_wire_peer` (`--workspace --features openh264`) and spawn 3 runtimes on every `just ci`. Keep fast golden fixture tests (`verify.test.ts`, `wire.test.ts`, `test_wire.py`, `wire.rs`) in `just check-stage`.
- **Fix verified renderer & producer lifecycle bugs:**
  - **Spark resize/projection re-sort (`stage/web/src/renderer.ts:441-443`):** Track projection matrix (`camera.projectionMatrix` or viewport dimensions + FOV/near/far) alongside `matrixWorld` so Spark splats re-sort on resize/projection changes and before first paint after SPZ load.
  - **Zero idle RAF (`stage/web/src/renderer.ts:435-454`, `stage/web/src/teleop-view.ts:155, 220-237`):** Render on demand when poses, camera controls, video textures, or splat sorts actually change rather than spinning 60 fps `requestAnimationFrame` continuously while idle, and stop `teleop-view.ts` from spawning a second unconditional 60 fps RAF loop.
  - **SplatMesh abort cleanup & free-cam aliasing (`stage/web/src/renderer.ts:260-265, 370, 413-414`):** Pass a `discard` callback to `decoded()` for `SplatMesh` so late-initializing workers still dispose GPU buffers after abort/timeout, and read `this.controller.view.pos` after `moveFreeCam()` instead of relying on mutable `#free` object aliasing.
  - **MuJoCo demand seeding (`stage/mujoco/moq_stage_mujoco/__main__.py:160-171`):** Seed `wanted` from each track's initial `demand.wanted()` before awaiting `wanted_changed()` (matching Rust `DemandGate::wait()`).

Verification when executing:
- Run `just ci`, `just fuzz-wire cases=200`, `just stage-smoke`, and `just check-pack-consumer`.
