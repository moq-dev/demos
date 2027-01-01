# [M] Rewrite Stage wire codec, scene validator, and teleop core in native Rattle

## Goal

Once `stage/` exits its `m3` local-R&D hold (or when Wave 2 Rust retirement reaches `stage/godot/rs`), rewrite all pure logic in `stage/godot/rs`—Stage v1 binary state encode/decode and delta suppression (`wire.rs`, 834 LOC), iterative acyclic manifest/scene validation (`scene.rs`, 304 LOC), LOD/base64 asset size framing (`protocol.rs`), and teleop command parsing/clamping/leases (`teleop.rs`, built on `rattle/demos_lease`)—into a proven native Rattle crate (`rattle/stage_core`) consumed by `stage/godot/rs` via transitional `mir2rs`, proving wire bounds and scene acyclicity while keeping `just fuzz-wire` (`stage-differential`) passing and matching the previous Rust encoder byte for byte on its corpus, since the differential allows one packed step per rotation component.

## Plan

Decided 2027-01-01 (Orchestrator, `/quest-plan` Rattle/`snek` rewrite review):
- ✅ Hold this quest on `m3`'s local-R&D scene decision (rather than running immediately after `bootstrap-snek-workspace.md`) so agents do not invest in porting 2,564 LOC of on-hold Stage code if `stage/` retires before a local-GPU scene is chosen (rejected: starting the Stage rewrite while `quest/m3/README.md` defers Stage work).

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
- **Transitional `mir2rs` integration & verification-gate coverage:**
  - Replace the hand-written implementations in `stage/godot/rs/src/{wire.rs,scene.rs,protocol.rs,teleop.rs}` with thin wrappers over `mir2rs`-generated `stage_core`, keeping `stage/godot/rs/src/main.rs`, `examples/stage_wire_peer.rs`, and `examples/stage_probe.rs` passing unchanged.
  - Wire `rattle/stage_core` into `just fuzz-wire` / `just check-rattle` mechanically in `justfile` AND flag adding `rattle/stage_core/` to `AGENTS.md`'s `just fuzz-wire` path list (requesting maintainer approval in that implementation PR) so later edits under `rattle/stage_core/` cannot silently bypass `just stage-differential`.
  - Keep `rattle/stage_core`'s wire codec `wasm32`-clean (`snek js` compatible) so Stage can optionally retire its hand-written TS/Python wire mirrors (`stage/web/src/wire.ts`, `stage/mujoco/moq_stage_mujoco/wire.py`) once active.
  - If `stage/` retires from `moq-dev/demos` before this quest unblocks, delete both Stage `m5` quests instead of executing them.

Verification when executing:
- Prove `rattle/stage_core` cleanly (`snek prove --check`), refresh/upload MIR, and run `just ci` and `just fuzz-wire` (including `just stage-differential` against `stage/web` and `stage/mujoco`).

## Hosts

- linux - proves `rattle/stage_core` and runs `just ci` + `just fuzz-wire`

## Waiting

- moq-dev/demos: `stage/` exits its `m3` local-R&D hold (`quest/m3/README.md`: a compelling local-GPU scene is chosen or `moq-dev/moq.dev#460` resumes) OR Wave 2 Rust retirement reaches `stage/godot/rs` ([`kixel-ai/snek#930`](https://github.com/kixel-ai/snek/issues/930) and [`moq-dev/moq#15201`](https://github.com/moq-dev/moq/issues/15201) are closed, forcing a retire-or-rewrite decision). Check: `quest/m3/README.md` no longer holds Stage feature work, OR `gh issue view 930 --repo kixel-ai/snek --json state` and `gh issue view 15201 --repo moq-dev/moq --json state` both report `CLOSED`.

## Required

- [Bootstrap snek workspace and rewrite ExclusiveLease in native Rattle](/quest/m5/bootstrap-snek-workspace.md) - establishes root `snek.toml`, `just check-rattle`, and `rattle/demos_lease`

## Related

- [Rewrite Stage Godot producer as a standalone native Rattle binary](/quest/m5/stage-godot-native-rattle-bin.md) - consumes `rattle/stage_core` directly in the standalone native Rattle binary
