# [S] Define Stage v1 wire specification and golden binary/JSON test vectors

## Goal

Author the canonical Stage v1 wire specification (`stage/README.md`) and commit language-neutral golden test fixtures (`stage/fixtures/`) covering `manifest`, `status`, `control`, SHA-256 `assets/{sha256}` chunking, and little-endian binary `state` keyframes/deltas—verified by an offline fixture-validation test in `just ci`—so `@moq/demo-stage`, `stage/mujoco`, and `stage/godot` can all implement and validate concurrently against byte-identical test vectors.

## Plan

Establishes the minimal shared interface contract unblocking [`viewer.md`](/quest/m3/stage/viewer.md), [`mujoco.md`](/quest/m3/stage/mujoco.md), and [`godot.md`](/quest/m3/stage/godot.md) to run in parallel immediately afterward.

Implementation guidance:
- **Canonical wire specification (`stage/README.md`):**
  - Document the full Stage v1 wire format from [`quest/m3/stage/README.md`](/quest/m3/stage/README.md): broadcast naming (`stage/{name}`, `viewer/stage/{stageName}/{agentId}/{pilotId}`), right-handed Y-up metres (`Timescale::MICRO`), `manifest` JSON schema (`version: 1`, `revision`, `bounds`, `targetHz`, `cameraPolicy`, `assets`, `environment`, `entities`, `cameras`, `videoTextures`), content-addressed `assets/{sha256}` framing (≤ 64 KiB ordered frames in one finished group, ≤ 4 MiB coarse / ≤ 24 MiB fine, max 256 assets, self-contained `.glb` with zero external URIs), little-endian binary `state` layout (20-byte header + 32-byte entity + 36-byte camera records, `[i16; 4]` quaternion × 32767 encoding and renormalization rules, >0.5 mm / >0.05° delta thresholds against last sent value, world-space semantics, max 4096 entities / 64 cameras), `status` snapshot schema, teleop `control` command/lease/estop/watchdog semantics, and demand-parking rules.
  - Leave explicit placeholders for the live measured bitrate-savings table and demo screenshots populated by [`acceptance.md`](/quest/m3/stage/acceptance.md).
- **Language-neutral golden fixtures (`stage/fixtures/`):**
  - Commit deterministic JSON + hex/binary fixture vectors consumable identically from TypeScript (`stage/web`), Python (`stage/mujoco`), and Rust (`stage/godot/rs`):
    - `manifest.json` (exercising static, dynamic, controllable `ik_target` and `drive` robot entities, `cameras`, `cameraPolicy`, coarse/fine `.glb` + `.spz` asset refs, and `videoTextures`),
    - `status.json` (autonomous, piloted with echoed sequence/timestamps, `estopped`, and `workspaceClamped` states),
    - `control.json` (valid `ik_target`, `drive`, `estop`, `reset_estop`, and `respawn` messages),
    - `state-keyframe.bin` + `state-delta.bin` alongside `state-vectors.json` (expected exact decoded header/entities/cameras, exact byte lengths, quantized quaternion round-trip values, and a table of hostile/malformed binary inputs expected to fail validation: bad version, truncated buffer, trailing bytes, entity/camera count overflow),
    - a tiny deterministic asset payload + its expected SHA-256 digest and ≤ 64 KiB chunk split.
- **Offline validation:**
  - Add a tiny offline fixture self-check test (e.g., `stage/fixtures/verify.test.ts`, invoked via `bun test stage/fixtures/verify.test.ts` in `just check-js` / `just ci`) asserting that the committed JSON fixtures, SHA-256 digest, and binary `state` byte layouts are internally consistent and exact, with zero browser, Three.js, MuJoCo, or Godot dependencies.

## Related

- [Build core @moq/demo-stage WebGL2 3DGS, glTF, and camera viewer](/quest/m3/stage/viewer.md) - builds `@moq/demo-stage` against these wire specs and golden vectors
- [Build MuJoCo robotics stage producer with 3DGS bay, teleop, and live camera feed](/quest/m3/stage/mujoco.md) - builds the Python/MuJoCo producer against these wire specs and golden vectors
- [Build stock Godot 4 headless stage exporter on the shared MoQ contract](/quest/m3/stage/godot.md) - builds the Rust/Godot producer against these wire specs and golden vectors
- [Run end-to-end Stage 3D browser acceptance and publish bitrate benchmarks](/quest/m3/stage/acceptance.md) - populates `stage/README.md`'s measured bitrate table and screenshots
