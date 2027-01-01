# [M] Rewrite Stage wire codec, scene validator, and teleop core in native Rattle

## Goal

Rewrite all pure logic in `stage/godot/rs`—Stage v1 binary state encode/decode and delta suppression (`wire.rs`, 834 LOC), iterative acyclic manifest/scene validation (`scene.rs`, 304 LOC), LOD/base64 asset size framing (`protocol.rs`), and teleop command parsing/clamping/leases (`teleop.rs`, built on `rattle/demos_lease`)—into a proven native Rattle crate (`rattle/stage_core`) consumed by `stage/godot/rs` via transitional `mir2rs`, proving wire bounds and scene acyclicity while maintaining byte-for-byte parity in `just fuzz-wire` (`stage-differential`).

## Plan

Implementation guidance:
- **Native Rattle `rattle/stage_core` (`rattle/stage_core/`, depending on `rattle/demos_lease`):**
  - `wire`: port `encode_state`, `decode_state`, `StateEncoder` (keyframe/delta suppression, deterministic record ordering), quaternion normalization (`f64::sqrt`) + `i16` quantization (`round` + clamp to `[-32767, 32767]`), strict finite-float checks (`f32::is_finite`), `MAX_ENTITIES` (`4096`), `MAX_CAMERAS` (`64`), single-director flag check, duplicate entity/camera ID rejection, and exact little-endian header/entity/camera record layout (`HEADER_BYTES = 20`, `ENTITY_BYTES = 32`, `CAMERA_BYTES = 36`).
  - `scene`: port iterative (non-recursive) entity-parent cycle detection, entity/camera/video-texture reference integrity, unit-quaternion tolerance check (`|len - 1| <= 4 * f32::EPSILON`), positive scale/projection bounds, and revision/asset-LOD cross-checks.
  - `protocol`: port `MAX_MESSAGE`, `MAX_ASSET` (24 MiB), `MAX_FRAME` (4 MiB), base64 decode + LOD limit validation, and monotonic `last_state` / `last_status` timestamp advancement.
  - `teleop`: port `Control::{Drive, IkTarget}` safe-integer (`<= 2^53 - 1`), sequence-monotonicity, and axis/bounds clamping rules, wired directly to `rattle/demos_lease::ExclusiveLease`.
- **Proof obligations (64-bit Rattle MIR, zero new axioms):**
  - Panic-freedom on untrusted wire bytes and manifest inputs (`#![never_panics]`).
  - Exact wire framing bounds: `encode_state` output length equals `HEADER_BYTES + ENTITY_BYTES * entities.len() + CAMERA_BYTES * cameras.len()`, and `decode_state` rejects truncated, trailing-byte, oversized, unknown-version, duplicate-ID, or non-finite messages without out-of-bounds indexing.
  - Scene-graph acyclicity and bounded counts (`entities <= MAX_ENTITIES`, `1 <= cameras <= MAX_CAMERAS`).
  - Teleop clamping bounds (`linear`/`angular` in `[-1, 1]`, `gripper` in `[0, 1]`, `IkTarget` within configured `Bounds`) and strict per-viewer sequence monotonicity.
- **Transitional `mir2rs` integration in `stage/godot/rs`:**
  - Replace the hand-written implementations in `stage/godot/rs/src/{wire.rs,scene.rs,protocol.rs,teleop.rs}` with thin wrappers over `mir2rs`-generated `stage_core`, keeping `stage/godot/rs/src/main.rs`, `examples/stage_wire_peer.rs`, and `examples/stage_probe.rs` passing unchanged.
  - Keep `rattle/stage_core`'s wire codec `wasm32`-clean (`snek js` compatible) so Stage can optionally retire its hand-written TS/Python wire mirrors (`stage/web/src/wire.ts`, `stage/mujoco/moq_stage_mujoco/wire.py`) if Stage exits local-R&D hold later.

Verification when executing:
- Prove `rattle/stage_core` cleanly (`snek prove --check`), refresh/upload MIR, and run `just ci` and `just fuzz-wire` (including `just stage-differential` against `stage/web` and `stage/mujoco`).

## Hosts

- linux - proves `rattle/stage_core` and runs `just ci` + `just fuzz-wire`

## Required

- [Bootstrap snek workspace and rewrite ExclusiveLease in native Rattle](/quest/m5/bootstrap-snek-workspace.md) - establishes root `snek.toml`, `just check-rattle`, and `rattle/demos_lease`

## Related

- [Rewrite Stage Godot producer as a standalone native Rattle binary](/quest/m5/stage-godot-native-rattle-bin.md) - consumes `rattle/stage_core` directly in the standalone native Rattle binary
