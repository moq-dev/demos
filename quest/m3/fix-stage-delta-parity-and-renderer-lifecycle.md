# [S] Fix Stage delta-encoder parity and WebGL renderer lifecycle bugs

## Goal

Fix the cross-language delta-encoding divergence between Python `Stream` and Rust `StateEncoder` and close the four lifecycle/error edge cases in `stage/web/src/renderer.ts` surfaced after PR `#179`—bugfixes only, keeping Stage on local R&D hold (`#181`) and keeping `just stage-differential` in `just fuzz-wire` rather than `just ci` (`#176`).

## Plan

Implementation guidance:
- **Python vs Rust delta parity & differential coverage (`stage/mujoco/moq_stage_mujoco/producer.py`, `stage/godot/rs/src/wire.rs`, `stage/web/differential.ts`):**
  - Update Python `Stream.filter` (`stage/mujoco/moq_stage_mujoco/producer.py:37-61, 132`) to validate and encode **before** committing mutations to `self.entities`/`self.cameras` (so a rejected frame with duplicate IDs or invalid camera clips never corrupts the delta baseline). Keep Python's early `< 1 s` keyframe threshold (`MICRO - 33333`, which satisfies `stage/README.md:136`'s "at least once per second" guarantee at 30 Hz instead of slipping to frame 31 at ~1.033 s) and align Rust's `StateEncoder::encode` (`stage/godot/rs/src/wire.rs:284-289, 312-320`) to match it (alongside first-frame and revision-change keyframes).
  - Extend `stage/web/differential.ts:242-286`'s `delta` session generator to cover non-keyframe starts, revision changes, `>= 1 s` intervals, and rejected frames mid-session so future baseline divergence is caught by `just fuzz-wire`.
  - Extract a `put_pos_quat` helper in `stage/godot/rs/src/wire.rs:159-174` to write camera poses directly without allocating a throwaway `Vec<u8>` via `out.split_off(scale_start)` on every camera per frame.
  - Compare manifest `bounds` structurally in `stage/web/src/wire.ts:166` instead of `JSON.stringify([kind, bounds])` (which falsely rejects `{ max, min }` vs `{ min, max }`).
- **WebGL renderer lifecycle & error guards (`stage/web/src/renderer.ts`):**
  - Clear `onChange` on the previously attached `VideoTextures` inside `set videos` and `close()` (`renderer.ts:104-109, 557-566`) so old bindings do not retain `this.invalidate()`.
  - Guard missing `manifest.assets[id]` (`renderer.ts:271-272`) instead of throwing an unhandled `TypeError`.
  - Check `isContextLost()` inside `#sort`'s `finally` (`renderer.ts:512-521`) so a lost-context throw from `spark.update()` does not spin `rAF` until `webglcontextlost` fires.
  - Disconnect/disable `OrbitControls` on `webglcontextlost` (`renderer.ts:127-143`) so unseen `freeCam` mutations cannot accumulate while lost.
  - Add targeted unit tests covering these four lifecycle paths in `stage/web/src/renderer.test.ts`.

Verification when executing:
- Run `just ci`, `just fuzz-wire`, and `just stage-smoke`.
