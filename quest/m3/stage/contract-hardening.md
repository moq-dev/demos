# [XS] Harden Stage v1 fixtures and align ControlPublisher microsecond timestamps

## Goal

Fix the cross-contract mismatches and fixture gaps left by [PR #40](https://github.com/moq-dev/demos/pull/40) and [PR #57](https://github.com/moq-dev/demos/pull/57) **before** the parallel `stage/` viewer and producer quests fan out: expose microsecond timestamps on `@moq-demos/ui/control`'s `ControlPublisher` (so `stage/web` can reuse it directly against `stage/README.md`), expand `stage/fixtures/state-vectors.json` and `verify.test.ts` to cover record-level hostile inputs mandated by `stage/README.md`, replace the 133 KiB binary overflow blobs in git with compact valid-record generator metadata, and typecheck `stage/fixtures/verify.test.ts` in `just check-js`.

## Plan

Decided 2026-12-29 (maintainer, `/quest-plan` audit of 2026-12-28/29 PRs):
- ✅ Gate [`viewer.md`](/quest/m3/stage/viewer.md), [`mujoco.md`](/quest/m3/stage/mujoco.md), and [`godot.md`](/quest/m3/stage/godot.md) on this fast `[XS]` prerequisite quest so all three implementations start from one consistent timestamp helper and one complete positive + hostile binary fixture suite (rejected: running in parallel while three implementations diverge on hostile cases; skipping record-level hostile vectors).

Implementation guidance:
- **Align `@moq-demos/ui/control` with Stage v1 microsecond timestamps ([PR #40](https://github.com/moq-dev/demos/pull/40), [PR #57](https://github.com/moq-dev/demos/pull/57)):**
  - In `shared/ui/src/control.ts`, extend `Stamp` with `sentUs: number` alongside `sentMs: number` (both derived from the same monotonic `@moq/clock` elapsed reading), store the monotonic send timestamp cleanly in `#pending`, and allow `echo(...)` to match either `sentMs` or `sentUs` (or provide a clear options/unit parameter without breaking existing `carla/web`, `world/web`, or `quest/m2/fleet` callers).
  - Add unit tests in `shared/ui/src/control.test.ts` covering `sentUs` monotonicity and RTT echo matching.
- **Add record-level hostile vectors & full decoding checks to `stage/fixtures/` ([PR #57](https://github.com/moq-dev/demos/pull/57)):**
  - Expand `stage/fixtures/state-vectors.json` (`invalid` array) to cover every record- and header-level rejection rule required by `stage/README.md:124-131`:
    - non-zero header `reserved` bits and unknown header/entity/camera flag bits (outside bit 0),
    - `quatI16` containing `-32768`,
    - zero quaternion `[0, 0, 0, 0]`,
    - `uniformScale <= 0` and non-finite (`NaN`/`Inf`) float fields,
    - duplicate `entityId` and duplicate `cameraIndex`,
    - invalid camera projection (`fovDeg <= 0`, `fovDeg >= 180`, `near <= 0`, `near >= far`).
  - Expand `stage/fixtures/verify.test.ts` so its validator checks both headers and decoded entity/camera records against every positive and hostile vector (instead of stopping at `header(b)`).
- **Replace the 133 KiB binary overflow blobs with compact valid-record synthesis:**
  - Delete `stage/fixtures/state-overflow-entities.bin` (131,124 bytes, 4,097 valid entity records) and `stage/fixtures/state-overflow-cameras.bin` (2,360 bytes, 65 valid camera records).
  - Represent those two full-length overflow cases in `stage/fixtures/state-vectors.json` as the 20-byte header `hex` plus one valid record template (identity position, unit quaternion `[0, 0, 0, 32767]`, valid scale/flags or camera projection), record count (`4097` / `65`), and incrementing sequential ID (`entityId` `0..4096` / `cameraIndex` `0..64`). Materializing valid sequential records reproduces the exact byte-for-byte overflow payloads in TS, Python, and Rust tests so they can **only** fail the count limit (never masked by zero-quaternion, zero-scale/FOV, or duplicate-ID validation), without storing 133 KiB of repetitive binary records in git. Update the short note in `stage/README.md` under `Offline conformance` to match.
- **Typecheck `stage/fixtures/verify.test.ts`:**
  - Wire `stage/fixtures/verify.test.ts` into TypeScript checking in `just check-js` (e.g., via a minimal `stage/fixtures/tsconfig.json` or root check command) so edits to `verify.test.ts` are typechecked alongside `bun test`.
- Run `just ci` and verify all existing `shared/ui` and `stage/fixtures` tests pass.

## Related

- [Build core @moq/demo-stage WebGL2 3DGS, glTF, and camera viewer](/quest/m3/stage/viewer.md) - consumes the hardened fixtures
- [Add interactive robot teleop and 3D IK gizmo to @moq/demo-stage](/quest/m3/stage/teleop-ui.md) - reuses `ControlPublisher`'s `sentUs` timestamps
- [Build MuJoCo robotics stage producer with 3DGS bay, teleop, and live camera feed](/quest/m3/stage/mujoco.md) - validates Python decoder/encoder against the hardened fixtures
- [Build stock Godot 4 headless stage exporter on the shared MoQ contract](/quest/m3/stage/godot.md) - validates Rust decoder/encoder against the hardened fixtures
