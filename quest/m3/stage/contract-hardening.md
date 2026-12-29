# [XS] Harden Stage v1 fixtures and align ControlPublisher microsecond timestamps

## Goal

Land the additive cross-contract improvements surfaced after [PR #40](https://github.com/moq-dev/demos/pull/40) and [PR #57](https://github.com/moq-dev/demos/pull/57) without disrupting active Stage implementations: expose microsecond timestamps on `@moq-demos/ui/control`'s `ControlPublisher` (so [`teleop-ui.md`](/quest/m3/stage/teleop-ui.md) reuses it directly against `stage/README.md`), append record-level hostile conformance vectors to `stage/fixtures/state-vectors.json` + full record validation in `verify.test.ts`, and typecheck `stage/fixtures/verify.test.ts` in `just check-js`.

## Plan

Decided 2026-12-29 (agent, `/quest-plan` autonomous long-term direction — refining PR #70 after PRs `#68`, `#69`, and `#71` entered flight):
- ✅ Keep this quest **purely additive** and gate only [`teleop-ui.md`](/quest/m3/stage/teleop-ui.md) (which directly consumes `ControlPublisher.sentUs`) and [`acceptance.md`](/quest/m3/stage/acceptance.md) (which converges all decoders against the expanded hostile vectors), rather than blocking in-flight `viewer.md` (`#69`), `mujoco.md` (`#71`), and `godot.md` (`#68`) or deleting `stage/fixtures/state-overflow-*.bin` (rejected: retroactively gating 3 active PRs; deleting 133 KiB of already-committed overflow blobs and inventing a 3-language record-synthesis schema). Why: keeping the checked-in overflow `.bin` fixtures avoids breaking `#68`/`#71`, keeps TS/Python/Rust fixture loaders dead-simple raw byte reads, and preserves parallel velocity while still compounding `ControlPublisher` and Stage's hostile conformance suite across every current and future consumer (including `moq-dev/studio`).

Implementation guidance:
- **Align `@moq-demos/ui/control` with Stage v1 microsecond timestamps ([PR #40](https://github.com/moq-dev/demos/pull/40), [PR #57](https://github.com/moq-dev/demos/pull/57)):**
  - In `shared/ui/src/control.ts`, extend `Stamp` with `sentUs: number` alongside `sentMs: number` (both derived from the same monotonic `@moq/clock` elapsed reading), store the monotonic send timestamp cleanly in `#pending`, and allow `echo(...)` to match either `sentMs` or `sentUs` (without breaking existing `carla/web`, `world/web`, or `quest/m2/fleet` callers).
  - Add unit tests in `shared/ui/src/control.test.ts` covering `sentUs` monotonicity and RTT echo matching.
- **Append record-level hostile vectors & full decoding checks to `stage/fixtures/` ([PR #57](https://github.com/moq-dev/demos/pull/57)):**
  - Keep existing positive fixtures and `state-overflow-entities.bin` / `state-overflow-cameras.bin` unchanged so every existing TS/Python/Rust loader keeps working.
  - Append compact inline-`hex` rows to `stage/fixtures/state-vectors.json`'s `invalid` array covering every record- and header-level rejection rule mandated by `stage/README.md:124-131`:
    - non-zero header `reserved` bits and unknown header/entity/camera flag bits (outside bit 0),
    - `quatI16` containing `-32768`,
    - zero quaternion `[0, 0, 0, 0]`,
    - `uniformScale <= 0` and non-finite (`NaN`/`Inf`) float fields,
    - duplicate `entityId` and duplicate `cameraIndex`,
    - invalid camera projection (`fovDeg <= 0`, `fovDeg >= 180`, `near <= 0`, `near >= far`).
  - Expand `stage/fixtures/verify.test.ts` so its validator checks both headers and decoded entity/camera records against every positive and hostile vector (instead of stopping at `header(b)`).
- **Typecheck `stage/fixtures/verify.test.ts`:**
  - Wire `stage/fixtures/verify.test.ts` into TypeScript checking in `just check-js` (e.g., via a minimal `stage/fixtures/tsconfig.json` or check command) so edits to `verify.test.ts` are typechecked alongside `bun test`.
- Run `just ci` and verify all existing `shared/ui` and `stage/fixtures` tests pass.

## Related

- [Build core @moq/demo-stage WebGL2 3DGS, glTF, and camera viewer](/quest/m3/stage/viewer.md) - runs in parallel (PR #69); converges on the expanded hostile vectors in `acceptance.md`
- [Add interactive robot teleop and 3D IK gizmo to @moq/demo-stage](/quest/m3/stage/teleop-ui.md) - reuses `ControlPublisher`'s `sentUs` timestamps
- [Build MuJoCo robotics stage producer with 3DGS bay, teleop, and live camera feed](/quest/m3/stage/mujoco.md) - runs in parallel (PR #71); converges on the expanded hostile vectors in `acceptance.md`
- [Build stock Godot 4 headless stage exporter on the shared MoQ contract](/quest/m3/stage/godot.md) - runs in parallel (PR #68); converges on the expanded hostile vectors in `acceptance.md`
- [Run end-to-end Stage 3D browser acceptance and publish bitrate benchmarks](/quest/m3/stage/acceptance.md) - verifies every Stage decoder against the complete hostile vector suite
